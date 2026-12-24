//! Linux installer for trusted, host-compiled recipes. No guest-provided paths or commands.
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File, OpenOptions, Permissions},
    io::{self, BufReader, Read, Seek, Write},
    os::{
        fd::AsRawFd,
        unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    },
    path::{Component, Path, PathBuf},
    process::{ChildStdout, Command, Stdio},
    thread,
    time::Duration,
};

const STORAGE: &str = "Cannot write installation files; check permissions and free space";
const FOREIGN: &str = "Target directory is not a matching Blood Kea install";
const CANCELLED: &str = "Setup cancelled";
const BAD_ARCHIVE: &str = "Invalid download archive";

pub(crate) trait Job {
    fn cancelled(&self) -> bool;
    fn progress(&self, detail: &str, percent: u8);
}

pub(crate) struct Recipe {
    pub local: &'static str,
    pub executable: &'static str,
    pub artifacts: &'static [Artifact],
}

pub(crate) struct Artifact {
    pub name: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    pub prefix: &'static str,
    pub files: &'static [&'static str],
}

impl Recipe {
    fn validate(&self) -> Result<(), String> {
        let safe = |name: &str| !matches!(name, "" | "." | "..") && !name.contains('/');
        if !safe(self.local)
            || !self.names().all(safe)
            || !self.names().any(|n| n == self.executable)
            || self
                .artifacts
                .iter()
                .any(|a| a.bytes == 0 || !a.url.starts_with("https://"))
        {
            return Err("Invalid installer recipe".into());
        }
        Ok(())
    }

    fn marker(&self) -> String {
        format!(".blood-kea-{}", self.local)
    }

    pub(crate) fn root(&self) -> Result<PathBuf, String> {
        self.validate()?;
        let absolute = |key| {
            env::var_os(key)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        let data = absolute("XDG_DATA_HOME")
            .or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
            .ok_or("No absolute user data directory")?;
        Ok(data.join("blood-kea").join(self.local))
    }

    fn names(&self) -> impl Iterator<Item = &'static str> {
        self.artifacts.iter().flat_map(|a| a.files.iter().copied())
    }

    // Bind the receipt to the actual files. A replacement, even of the same size,
    // is no longer ours to delete. No model reads on the status path.
    fn receipt(&self, dir: &Path) -> io::Result<String> {
        let mut text = format!("blood-kea {} v1\n", self.local);
        for name in self.names() {
            let m = fs::symlink_metadata(dir.join(name))?;
            if !m.is_file()
                || m.nlink() != 1
                || m.len() == 0
                || (name == self.executable && m.mode() & 0o100 == 0)
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            text.push_str(&format!(
                "{name} {} {} {} {}\n",
                m.ino(),
                m.len(),
                m.ctime(),
                m.ctime_nsec()
            ));
        }
        Ok(text)
    }

    fn owned(&self, dir: &File) -> io::Result<bool> {
        let path = fd_path(dir);
        let expected = self.receipt(&path)?;
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path.join(self.marker()))?;
        if !file.metadata()?.is_file() {
            return Ok(false);
        }
        let mut text = String::new();
        file.take(expected.len() as u64 + 1)
            .read_to_string(&mut text)?;
        Ok(text == expected)
    }

    pub(crate) fn installed(&self, dir: &Path) -> bool {
        self.validate().is_ok()
            && directory(dir, false)
                .and_then(|d| self.owned(&d))
                .unwrap_or(false)
    }

    pub(crate) fn remove(&self, dir: &Path) -> Result<(), String> {
        self.validate()?;
        let parent = locked_parent(dir, false)?;
        let target = fd_path(&parent.0).join(dir.file_name().ok_or(FOREIGN)?);
        let d = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY)
            .open(&target)
            .map_err(|_| FOREIGN)?;
        if !self.owned(&d).unwrap_or(false) {
            return Err(FOREIGN.into());
        }
        let path = fd_path(&d);
        for name in self.names() {
            fs::remove_file(path.join(name)).map_err(|_| STORAGE)?;
        }
        fs::remove_file(path.join(self.marker())).map_err(|_| STORAGE)?;
        // Never recursively remove a user's directory, even with a valid receipt.
        match fs::remove_dir(target) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::DirectoryNotEmpty => Ok(()),
            Err(_) => Err(STORAGE.into()),
        }
    }

    fn stage(
        &self,
        dir: &Path,
        job: &dyn Job,
        fill: impl FnOnce(&Path) -> Result<(), String>,
    ) -> Result<(), String> {
        if job.cancelled() {
            return Err(CANCELLED.into());
        }
        self.validate()?;
        let parent = locked_parent(dir, true)?;
        let base = fd_path(&parent.0);
        let target = base.join(dir.file_name().ok_or(STORAGE)?);
        if !matches!(fs::symlink_metadata(&target), Err(e) if e.kind() == io::ErrorKind::NotFound) {
            return Err("Target directory already exists; not replacing it".into());
        }
        let tmp = tempfile::Builder::new()
            .prefix(".setup-")
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in(base)
            .map_err(|_| STORAGE)?;
        fill(tmp.path())?;
        let text = self.receipt(tmp.path()).map_err(|_| BAD_ARCHIVE)?;
        File::create_new(tmp.path().join(self.marker()))
            .and_then(|mut f| f.write_all(text.as_bytes()))
            .map_err(|_| STORAGE)?;
        if job.cancelled() {
            return Err(CANCELLED.into());
        }
        let c_path = |p: &Path| {
            std::ffi::CString::new(p.as_os_str().as_encoded_bytes()).map_err(|_| STORAGE)
        };
        let from = c_path(tmp.path())?;
        let to = c_path(&target)?;
        // SAFETY: both C strings and the pinned parent FD live across the syscall.
        if unsafe {
            libc::renameat2(
                libc::AT_FDCWD,
                from.as_ptr(),
                libc::AT_FDCWD,
                to.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        } != 0
        {
            return Err("Cannot publish installation".into());
        }
        let _ = tmp.keep();
        Ok(())
    }

    pub(crate) fn install(&self, dir: &Path, job: &dyn Job) -> Result<(), String> {
        self.stage(dir, job, |tmp| {
            let position = |step| (100 * step / (2 * self.artifacts.len())) as u8;
            for (i, artifact) in self.artifacts.iter().enumerate() {
                let phase = |s| position(s)..position(s + 1);
                artifact.fetch(tmp, job, self.executable, phase(2 * i), phase(2 * i + 1))?;
            }
            Ok(())
        })?;
        job.progress("Installed", 100);
        Ok(())
    }
}

// Anchor every lookup to an already-open directory, including the user's XDG path.
fn fd_path(dir: &File) -> PathBuf {
    format!("/proc/self/fd/{}", dir.as_raw_fd()).into()
}

fn directory(path: &Path, create: bool) -> io::Result<File> {
    let mut dir = File::open("/")?;
    let mut parts = path.components();
    if parts.next() != Some(Component::RootDir) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for part in parts {
        let Component::Normal(name) = part else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        let next = fd_path(&dir).join(name);
        if create
            && let Err(e) = fs::DirBuilder::new().mode(0o700).create(&next)
            && e.kind() != io::ErrorKind::AlreadyExists
        {
            return Err(e);
        }
        dir = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY)
            .open(next)?;
    }
    Ok(dir)
}

// A concurrent fork can retain the file description until exec. Release the
// lock explicitly so a retry after cancellation needn't wait for that child.
struct LockedParent(File);

impl Drop for LockedParent {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn locked_parent(dir: &Path, create: bool) -> Result<LockedParent, String> {
    let parent = directory(dir.parent().ok_or(STORAGE)?, create).map_err(|_| STORAGE)?;
    parent.try_lock().map_err(|_| "Setup already in progress")?;
    Ok(LockedParent(parent))
}

// The child owns the pipe writer. Killing it wakes even a stalled reader. The
// shared archive offset tracks both the download and the decompressor's input.
fn stream(
    job: &dyn Job,
    cmd: &mut Command,
    mut archive: &File,
    artifact: &Artifact,
    step: (&str, std::ops::Range<u8>),
    consume: impl FnOnce(ChildStdout) -> Result<(), String> + Send,
) -> Result<(), String> {
    if job.cancelled() {
        return Err(CANCELLED.into());
    }
    let (action, range) = step;
    let detail = format!("{action} {}", artifact.name);
    let mut child = cmd
        .env_clear()
        .current_dir("/")
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "Setup needs /usr/bin/curl and /usr/bin/bzip2")?;
    let output = child.stdout.take().unwrap();
    let result = thread::scope(|scope| {
        let reader = thread::Builder::new()
            .spawn_scoped(scope, move || consume(output))
            .map_err(|_| "Cannot start setup reader")?;
        while !reader.is_finished() && !job.cancelled() {
            let offset = archive.stream_position().unwrap_or(0).min(artifact.bytes);
            let progress = (offset * u64::from(range.end - range.start) / artifact.bytes) as u8;
            job.progress(&detail, (range.start + progress).min(99));
            thread::sleep(Duration::from_millis(100));
        }
        if job.cancelled() {
            let _ = child.kill();
        }
        reader
            .join()
            .unwrap_or_else(|_| Err("Setup interrupted".into()))
    });
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait();
    if job.cancelled() {
        return Err(CANCELLED.into());
    }
    result?;
    if !status.is_ok_and(|s| s.success()) {
        return Err("Download or extraction failed".into());
    }
    Ok(())
}

impl Artifact {
    fn download(&self, mut input: impl Read, mut file: &File) -> Result<(), String> {
        let mut digest = Sha256::new();
        let mut buf = [0; 64 * 1024];
        let mut received = 0;
        loop {
            let n = input.read(&mut buf).map_err(|_| "Download interrupted")?;
            if n == 0 {
                break;
            }
            received += n as u64;
            if received > self.bytes {
                return Err("Download exceeded expected size".into());
            }
            file.write_all(&buf[..n]).map_err(|_| STORAGE)?;
            digest.update(&buf[..n]);
        }
        if received != self.bytes {
            return Err("Incomplete download; check connection".into());
        }
        if format!("{:x}", digest.finalize()) != self.sha256 {
            return Err("Download SHA-256 mismatch".into());
        }
        Ok(())
    }

    fn unpack(&self, input: impl Read, dir: &Path, executable: &str) -> Result<(), String> {
        let mut tar = tar::Archive::new(BufReader::new(input));
        let mut found = 0;
        for entry in tar.entries().map_err(|_| BAD_ARCHIVE)? {
            let mut entry = entry.map_err(|_| BAD_ARCHIVE)?;
            let path = entry.path().map_err(|_| BAD_ARCHIVE)?;
            let Ok(member) = path.strip_prefix(self.prefix) else {
                continue;
            };
            let Some(&name) = self.files.iter().find(|&&n| member == Path::new(n)) else {
                continue;
            };
            if !entry.header().entry_type().is_file() || !(1..=700_000_000).contains(&entry.size())
            {
                return Err(BAD_ARCHIVE.into());
            }
            // Destination and permissions are ours, never taken from the archive.
            let mut out = File::create_new(dir.join(name)).map_err(|_| STORAGE)?;
            if io::copy(&mut entry, &mut out).map_err(|_| STORAGE)? != entry.size() {
                return Err(BAD_ARCHIVE.into());
            }
            if name == executable {
                out.set_permissions(Permissions::from_mode(0o700))
                    .map_err(|_| STORAGE)?;
            }
            found += 1;
        }
        // Drain tar padding so bzip2 checks its trailer and exits normally.
        io::copy(&mut tar.into_inner(), &mut io::sink()).map_err(|_| BAD_ARCHIVE)?;
        if found != self.files.len() {
            return Err(BAD_ARCHIVE.into());
        }
        Ok(())
    }

    fn fetch(
        &self,
        dir: &Path,
        job: &dyn Job,
        executable: &str,
        download: std::ops::Range<u8>,
        extract: std::ops::Range<u8>,
    ) -> Result<(), String> {
        let mut temp = tempfile::tempfile_in(dir).map_err(|_| STORAGE)?;
        let mut curl = Command::new("/usr/bin/curl");
        curl.stdin(Stdio::null()).args([
            "-q",
            "--fail",
            "--silent",
            "--location",
            "--max-redirs",
            "5",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "15",
            "--max-time",
            "1800",
            "--speed-limit",
            "1024",
            "--speed-time",
            "60",
            "--max-filesize",
            &self.bytes.to_string(),
            self.url,
        ]);
        stream(
            job,
            &mut curl,
            &temp,
            self,
            ("Downloading", download),
            |input| self.download(input, &temp),
        )?;
        temp.rewind().map_err(|_| STORAGE)?;
        let mut bzip = Command::new("/usr/bin/bzip2");
        bzip.arg("-dc")
            .stdin(temp.try_clone().map_err(|_| STORAGE)?);
        stream(
            job,
            &mut bzip,
            &temp,
            self,
            ("Extracting", extract),
            |input| self.unpack(input, dir, executable),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::unix::fs::symlink,
        sync::atomic::{AtomicBool, Ordering},
    };

    #[derive(Default)]
    struct TestJob(AtomicBool);
    impl TestJob {
        fn cancel(&self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    impl Job for TestJob {
        fn cancelled(&self) -> bool {
            self.0.load(Ordering::Relaxed)
        }
        fn progress(&self, _: &str, _: u8) {}
    }

    const TOOL: &str = "test-tool";
    const PACKAGE: Artifact = Artifact {
        name: "fixture",
        url: "https://fixture.invalid/test.tar.bz2",
        bytes: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        prefix: "test-v1/bin",
        files: &[TOOL],
    };
    const SAMPLE: Recipe = Recipe {
        local: "sample",
        executable: TOOL,
        artifacts: &[
            PACKAGE,
            Artifact {
                prefix: "test-data",
                files: &["data.txt"],
                ..PACKAGE
            },
        ],
    };

    #[test]
    fn recipe_must_keep_its_destination_and_members_local() {
        let bad_dir = Recipe {
            local: "../other",
            ..SAMPLE
        };
        assert!(bad_dir.root().is_err());
        let bad_file = Recipe {
            artifacts: &[Artifact {
                files: &[TOOL, "../foreign"],
                ..PACKAGE
            }],
            ..SAMPLE
        };
        assert!(bad_file.validate().is_err());
    }

    // One byte per file and an unrequested tool.
    fn fixture(dir: &Path) -> Result<(), String> {
        for a in SAMPLE.artifacts {
            let mut tar = tar::Builder::new(Vec::new());
            for name in a.files.iter().copied().chain(["ignore-me"]) {
                let mut header = tar::Header::new_gnu();
                header.set_size(1);
                header.set_mode(0o777);
                tar.append_data(&mut header, Path::new(a.prefix).join(name), &b"x"[..])
                    .unwrap();
            }
            a.unpack(tar.into_inner().unwrap().as_slice(), dir, TOOL)?;
        }
        Ok(())
    }

    #[test]
    fn verifies_exact_size_and_digest_before_unpacking() {
        let a = &SAMPLE.artifacts[0];
        let temp = tempfile::tempfile().unwrap();
        a.download(&b"abc"[..], &temp).unwrap();
        assert!(
            a.download(&b"abd"[..], &temp)
                .unwrap_err()
                .contains("SHA-256")
        );
        assert!(a.download(&b"ab"[..], &temp).is_err());
        assert!(a.download(&b"abcd"[..], &temp).is_err());
    }

    #[test]
    fn publishes_only_selected_files_and_removes_nothing_else() {
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("data/blood-kea/sample");
        let job = TestJob::default();
        SAMPLE
            .stage(&dir, &job, |tmp| {
                assert!(!dir.exists());
                assert!(locked_parent(&dir, false).is_err());
                fixture(tmp)
            })
            .unwrap();
        assert!(SAMPLE.installed(&dir));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        assert!(
            SAMPLE
                .stage(&dir, &job, |_| panic!("must not overwrite"))
                .is_err()
        );
        fs::write(dir.join("keep"), b"user").unwrap();
        SAMPLE.remove(&dir).unwrap();
        assert!(!SAMPLE.installed(&dir));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        assert_eq!(fs::read(dir.join("keep")).unwrap(), b"user");
    }

    #[test]
    fn refusing_unowned_or_changed_files_is_non_destructive() {
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("sample");
        SAMPLE.stage(&dir, &TestJob::default(), fixture).unwrap();
        let backup = dir.join("old");
        fs::rename(dir.join("data.txt"), &backup).unwrap();
        fs::write(dir.join("data.txt"), b"y").unwrap();
        assert!(!SAMPLE.installed(&dir));
        assert!(SAMPLE.remove(&dir).is_err());
        assert!(dir.join(TOOL).is_file());
        fs::remove_file(dir.join(SAMPLE.marker())).unwrap();
        assert!(SAMPLE.remove(&dir).is_err());
        assert_eq!(fs::read(dir.join("data.txt")).unwrap(), b"y");
    }

    #[test]
    fn never_follows_symlinked_directories_or_archive_members() {
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("sample");
        symlink(base.path(), &dir).unwrap();
        assert!(
            SAMPLE
                .stage(&dir.join("sample"), &TestJob::default(), fixture)
                .is_err()
        );
        assert!(SAMPLE.remove(&dir).is_err());
        let a = &SAMPLE.artifacts[0];
        let mut tar = tar::Builder::new(Vec::new());
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(tar::EntryType::Symlink);
        link.set_size(0);
        tar.append_link(&mut link, Path::new(a.prefix).join(TOOL), "target")
            .unwrap();
        assert!(
            a.unpack(tar.into_inner().unwrap().as_slice(), base.path(), TOOL)
                .is_err()
        );
        assert!(fs::symlink_metadata(base.path().join(TOOL)).is_err());
    }

    #[test]
    fn cancellation_unblocks_the_reader_and_reaps_the_child() {
        let job = TestJob::default();
        let temp = tempfile::tempfile().unwrap();
        // No input: bzip2 waits on stdin and our reader waits on its output.
        let mut bzip = Command::new("/usr/bin/bzip2");
        bzip.arg("-dc").stdin(Stdio::piped());
        let result = stream(
            &job,
            &mut bzip,
            &temp,
            &SAMPLE.artifacts[0],
            ("Extracting", 50..100),
            |mut input| {
                job.cancel();
                io::copy(&mut input, &mut io::sink()).unwrap();
                Ok(())
            },
        );
        assert_eq!(result.unwrap_err(), CANCELLED);
    }

    #[test]
    fn cancellation_before_publish_cleans_stage_and_releases_lock() {
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("sample");
        let job = TestJob::default();
        let result = SAMPLE.stage(&dir, &job, |tmp| {
            fixture(tmp)?;
            job.cancel();
            Ok(())
        });
        assert_eq!(result.unwrap_err(), CANCELLED);
        assert_eq!(fs::read_dir(base.path()).unwrap().count(), 0);
        SAMPLE.stage(&dir, &TestJob::default(), fixture).unwrap();
        SAMPLE.remove(&dir).unwrap();
        assert!(!dir.exists());
    }
}
