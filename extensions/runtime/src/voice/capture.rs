//! Local dictation. Both transports run on the voice worker, with nonblocking
//! pipes and sockets so Stop and Cancel do not depend on incoming speech.
use super::Job;
use serde::Deserialize;
use std::{
    env,
    fs::File,
    io::{ErrorKind, Read, Write},
    net::TcpStream,
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::{fs::PermissionsExt, process::CommandExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};
use tungstenite::{
    Error, HandshakeError, Message, WebSocket, client::client_with_config,
    protocol::WebSocketConfig,
};

const MAX_TEXT: usize = 16 * 1024;
const MAX_TIME: Duration = Duration::from_secs(300);
const TICK: Duration = Duration::from_millis(10);
const SERVER_ERROR: &str = "Local speech service unavailable";
const TOO_LONG: &str = "Dictation too long";
type Result<T> = std::result::Result<T, String>;

fn recorder() -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("pw-record"))
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
}

pub(super) fn check() -> (bool, bool) {
    (recorder().is_some(), connect(|| false).is_ok())
}

fn connect(stop: impl Fn() -> bool) -> Result<WebSocket<TcpStream>> {
    let stream =
        TcpStream::connect_timeout(&([127, 0, 0, 1], 6006).into(), Duration::from_millis(150))
            .map_err(|_| SERVER_ERROR)?;
    stream.set_nonblocking(true).map_err(|_| SERVER_ERROR)?;
    handshake(stream, stop)
}

fn handshake<S: Read + Write>(stream: S, stop: impl Fn() -> bool) -> Result<WebSocket<S>> {
    let config = WebSocketConfig::default()
        .max_frame_size(Some(64 * 1024))
        .max_message_size(Some(64 * 1024))
        .write_buffer_size(0)
        .max_write_buffer_size(64 * 1024);
    let start = Instant::now();
    let mut opening = client_with_config("ws://127.0.0.1:6006/", stream, Some(config));
    while let Err(HandshakeError::Interrupted(handshake)) = opening {
        if stop() || start.elapsed() >= Duration::from_millis(600) {
            return Err(SERVER_ERROR.into());
        }
        sleep(TICK);
        opening = handshake.handshake();
    }
    opening
        .map(|(socket, _)| socket)
        .map_err(|_| SERVER_ERROR.into())
}

pub(super) fn record(job: &Job, managed: Option<&Path>) -> Result<String> {
    let stopped = || job.cancelled() || job.stopping();
    if stopped() {
        return Ok(String::new());
    }
    let text = if let Some(dir) = managed {
        let mut cmd = Command::new(dir.join("sherpa-onnx-microphone"));
        cmd.current_dir(dir).args([
            "--tokens=tokens.txt",
            "--encoder=encoder.int8.onnx",
            "--decoder=decoder.int8.onnx",
            "--joiner=joiner.int8.onnx",
            "--provider=cpu",
            "--num-threads=2",
            "--decoding-method=greedy_search",
        ]);
        dictate(job, Mic::spawn(&mut cmd, true)?)?
    } else {
        let path = recorder().ok_or("pw-record unavailable")?;
        let socket = connect(stopped)?;
        if stopped() {
            return Ok(String::new());
        }
        let cmd = &mut Command::new(path);
        cmd.args(["--raw", "--format=s16", "--rate=16000", "--channels=1", "-"]);
        stream(job, Mic::spawn(cmd, false)?, socket)?
    };
    if job.cancelled() {
        return Err("Cancelled".into());
    }
    if text.is_empty() {
        return Err("No speech detected".into());
    }
    Ok(text)
}

// Retain the unreaped process-group leader until cleanup, including on errors.
struct Mic {
    child: Child,
    pipe: File,
}

impl Mic {
    fn spawn(cmd: &mut Command, stderr: bool) -> Result<Self> {
        // A host crash bypasses Drop. Linux ties each direct recorder to the
        // spawning worker; also cover parent death between fork and prctl.
        #[cfg(target_os = "linux")]
        {
            let parent = std::process::id() as libc::pid_t;
            // SAFETY: the post-fork child only uses syscalls and raw OS errors.
            unsafe {
                cmd.pre_exec(move || {
                    if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    if libc::getppid() != parent {
                        return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
                    }
                    Ok(())
                });
            }
        }
        let mut child = cmd
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(if stderr {
                Stdio::null()
            } else {
                Stdio::piped()
            })
            .stderr(if stderr {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .spawn()
            .map_err(|_| "Cannot start microphone")?;
        let fd = if stderr {
            OwnedFd::from(child.stderr.take().unwrap())
        } else {
            OwnedFd::from(child.stdout.take().unwrap())
        };
        let mic = Self {
            child,
            pipe: File::from(fd),
        };
        // SAFETY: this is the owned read end of a freshly created pipe.
        if unsafe { libc::fcntl(mic.pipe.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
            return Err("Cannot configure microphone pipe".into());
        }
        Ok(mic)
    }

    fn signal(&self, signal: i32) {
        // SAFETY: process_group(0) created this group; its leader has not been reaped.
        unsafe {
            libc::kill(-(self.child.id() as i32), signal);
        }
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        match self.pipe.read(buf) {
            Ok(n) => Ok(Some(n)),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                Ok(None)
            }
            Err(_) => Err("Microphone read failed".into()),
        }
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        self.signal(libc::SIGKILL);
        let _ = self.child.wait();
    }
}

fn active(job: &Job, start: Instant) -> Result<()> {
    if job.cancelled() {
        return Err("Cancelled".into());
    }
    if start.elapsed() >= MAX_TIME {
        return Err("Recording time limit reached".into());
    }
    Ok(())
}

// v2.0.4 Display::Print writes to stderr alongside device diagnostics. Only
// CR + a numbered segment starts text. Repaints replace that segment; wraps
// insert LF CR space. SIGINT exits without a separate final hypothesis.
#[derive(Default)]
enum Line {
    #[default]
    Ignore,
    Prefix(Option<u32>),
    Speech,
}

#[derive(Default)]
struct Display {
    line: Line,
    segment: u32,
    start: usize,
    text: Vec<u8>,
}

impl Display {
    fn feed(&mut self, bytes: &[u8]) -> Result<()> {
        for &b in bytes {
            match b {
                b'\r' => self.line = Line::Prefix(None),
                0..=31 | 127 => self.line = Line::Ignore,
                _ => match &mut self.line {
                    Line::Ignore => (),
                    Line::Speech => self.text.push(b),
                    Line::Prefix(id) if b.is_ascii_digit() => {
                        *id = Some(
                            id.unwrap_or(0)
                                .saturating_mul(10)
                                .saturating_add((b - b'0') as u32),
                        );
                    }
                    Line::Prefix(Some(id)) if b == b':' && *id == self.segment => {
                        self.text.truncate(self.start);
                        self.line = Line::Speech;
                    }
                    Line::Prefix(Some(id)) if b == b':' && *id == self.segment + 1 => {
                        self.segment = *id;
                        self.text.push(b' ');
                        self.start = self.text.len();
                        self.line = Line::Speech;
                    }
                    Line::Prefix(None) if b == b' ' && !self.text.is_empty() => {
                        self.line = Line::Speech
                    }
                    _ => self.line = Line::Ignore,
                },
            }
            if self.text.len() > MAX_TEXT {
                return Err(TOO_LONG.into());
            }
        }
        Ok(())
    }

    fn text(&self) -> Result<String> {
        let text = std::str::from_utf8(&self.text).map_err(|_| "Invalid speech text")?;
        if text.contains(char::is_control) {
            return Err("Invalid speech text".into());
        }
        Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

fn dictate(job: &Job, mut mic: Mic) -> Result<String> {
    let start = Instant::now();
    let mut stopping = None;
    let mut display = Display::default();
    let mut buf = [0; 4096];
    loop {
        active(job, start)?;
        if job.stopping() && stopping.is_none() {
            mic.signal(libc::SIGINT);
            stopping = Some(Instant::now());
        }
        if stopping.is_some_and(|t| t.elapsed() >= Duration::from_secs(1)) {
            return Err("Microphone stop timed out".into());
        }
        match mic.read(&mut buf)? {
            None => sleep(TICK),
            Some(0) if stopping.is_some() => return display.text(),
            Some(0) => return Err("Speech recognizer exited early".into()),
            Some(n) => {
                display.feed(&buf[..n])?;
                // A pipe read can split UTF-8. The CLI exposes no audio meter.
                if let Ok(text) = display.text() {
                    job.preview(&text, None);
                }
            }
        }
    }
}

// Sherpa's online WS accepts little-endian float32 samples, not PCM16.
fn samples(pcm: &[u8]) -> (Message, u8) {
    let (pairs, _) = pcm.as_chunks::<2>();
    let mut audio = Vec::with_capacity(4 * pairs.len());
    let mut energy = 0.0;
    for pair in pairs {
        let sample = i16::from_ne_bytes(*pair) as f32 / 32768.;
        energy += sample * sample;
        audio.extend_from_slice(&sample.to_le_bytes());
    }
    let rms = (energy / pairs.len().max(1) as f32).sqrt();
    let level = (100. + 12.5 * rms.log2()).clamp(0., 100.) as u8;
    (Message::Binary(audio.into()), level)
}

#[derive(Deserialize)]
struct Frame {
    #[serde(default)]
    text: String,
    #[serde(default)]
    is_final: bool,
    #[serde(default)]
    is_eof: bool,
}

#[derive(Default)]
struct Transcript {
    text: String,
    committed: usize,
}

impl Transcript {
    fn update(&mut self, data: &str) -> Result<bool> {
        let mut done = data.trim() == "Done!";
        if !done {
            let frame: Frame = serde_json::from_str(data).map_err(|_| "Invalid speech response")?;
            done = frame.is_eof;
            if !done || frame.is_final || !frame.text.is_empty() {
                self.text.truncate(self.committed);
                for word in frame.text.split_whitespace() {
                    if word.contains(char::is_control) {
                        return Err("Invalid speech text".into());
                    }
                    if !self.text.is_empty() {
                        self.text.push(' ');
                    }
                    self.text.push_str(word);
                }
                if self.text.len() > MAX_TEXT {
                    return Err(TOO_LONG.into());
                }
                if frame.is_final {
                    self.committed = self.text.len();
                }
            }
        }
        if done && self.committed != self.text.len() {
            return Err("Speech not finalized".into());
        }
        Ok(done)
    }
}

fn send(job: &Job, ws: &mut WebSocket<impl Read + Write>, msg: Message) -> Result<()> {
    let start = Instant::now();
    let mut result = ws.send(msg);
    // Tungstenite retains the frame on WouldBlock. Never enqueue it twice.
    while let Err(Error::Io(ref e)) = result {
        if e.kind() != ErrorKind::WouldBlock
            || start.elapsed() >= Duration::from_millis(250)
            || job.cancelled()
        {
            break;
        }
        sleep(TICK);
        result = ws.flush();
    }
    result.map_err(|_| SERVER_ERROR.into())
}

fn stream(job: &Job, mic: Mic, mut ws: WebSocket<impl Read + Write>) -> Result<String> {
    let start = Instant::now();
    let mut transcript = Transcript::default();
    let mut pcm = [0; 3200]; // 100 ms of raw mono s16 at 16 kHz
    let mut used = 0;
    let mut level = 0;
    let mut mic = Some(mic);
    let mut stopping = None;
    loop {
        active(job, start)?;
        let mut idle = true;
        if let Some(recorder) = &mut mic {
            if job.stopping() && stopping.is_none() {
                recorder.signal(libc::SIGINT);
                stopping = Some(Instant::now());
            }
            let n = recorder.read(&mut pcm[used..])?;
            if n == Some(0) && stopping.is_none() {
                return Err("Microphone ended early".into());
            }
            used += n.unwrap_or(0);
            idle = n.is_none();
            let drained =
                n == Some(0) || stopping.is_some_and(|t| t.elapsed() >= Duration::from_millis(200));
            if used == pcm.len() || (drained && used >= 2) {
                let (chunk, meter) = samples(&pcm[..used]);
                used = 0;
                level = meter;
                job.preview(&transcript.text, Some(level));
                send(job, &mut ws, chunk)?;
            }
            if drained {
                mic = None; // kill and reap before waiting for transcription
                send(job, &mut ws, Message::Text("Done".into()))?;
            }
        }
        if stopping.is_some_and(|t| t.elapsed() >= Duration::from_secs(2)) {
            return Err("Speech finalization timed out".into());
        }
        match ws.read() {
            Ok(Message::Text(data)) => {
                if transcript.update(&data)? {
                    if mic.is_some() {
                        return Err("Speech service ended early".into());
                    }
                    return Ok(transcript.text);
                }
                job.preview(&transcript.text, Some(level));
            }
            Ok(Message::Ping(_) | Message::Pong(_)) => (),
            Err(Error::Io(e)) if e.kind() == ErrorKind::WouldBlock => {
                if idle {
                    sleep(TICK);
                }
            }
            _ => return Err(SERVER_ERROR.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::net::UnixStream, thread};

    #[test]
    fn display_repaints_wrapped_segments_and_ignores_diagnostics() {
        let mut display = Display::default();
        let output = "device: 2\n\r0:part\n\r  two\x1b[2K\r\x1b[1A\r\x1b[2K\r\r0:whole\n\r  segment\n\r\r1:字\nCaught Ctrl + C. Exiting...\n";
        for b in output.as_bytes() {
            display.feed(&[*b]).unwrap();
        }
        assert_eq!(display.text().unwrap(), "whole segment 字");
        assert!(display.feed(b"\r1:").is_ok());
        assert!(display.feed(&[b'x'; MAX_TEXT]).is_err());
    }

    #[test]
    fn managed_stop_reads_stderr_and_returns_last_display() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("sherpa-onnx-microphone");
        fs::write(
            &path,
            r#"#!/bin/sh
[ "$1" = --tokens=tokens.txt ] || exit 1
trap 'exit 0' INT
echo unrelated
printf 'diagnostic\n\r0:dictated' >&2
: > ready
while :; do /bin/sleep 2; done
"#,
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        let job = Job::default();
        thread::scope(|scope| {
            let worker = scope.spawn(|| record(&job, Some(tmp.path())));
            for _ in 0..100 {
                if tmp.path().join("ready").exists() {
                    break;
                }
                sleep(TICK);
            }
            job.stop();
            assert_eq!(worker.join().unwrap().unwrap(), "dictated");
        });
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn recorder_dies_with_worker_even_without_drop() {
        // Retain the guard outside the thread so only the kernel can close the pipe.
        let mut mic =
            thread::spawn(|| Mic::spawn(Command::new("/bin/sleep").arg("5"), true).unwrap())
                .join()
                .unwrap();
        for _ in 0..100 {
            if mic.read(&mut [0]).unwrap() == Some(0) {
                return;
            }
            sleep(TICK);
        }
        panic!("recorder outlived worker");
    }

    #[test]
    fn cancel_reaps_silent_recorder() {
        let job = Job::default();
        let mic = Mic::spawn(Command::new("/bin/sleep").arg("5"), true).unwrap();
        let pid = mic.child.id() as i32;
        thread::scope(|scope| {
            let worker = scope.spawn(|| dictate(&job, mic));
            sleep(TICK * 2);
            job.cancel();
            assert_eq!(worker.join().unwrap().unwrap_err(), "Cancelled");
        });
        // SAFETY: null status is permitted; WNOHANG never waits for this pid.
        assert_eq!(
            unsafe { libc::waitpid(pid, std::ptr::null_mut(), libc::WNOHANG) },
            -1
        );
        assert_eq!(
            std::io::Error::last_os_error().raw_os_error(),
            Some(libc::ECHILD)
        );
    }

    #[test]
    fn ws_stop_drains_short_tail_then_waits_for_final() {
        // No listener, port or real capture: a private socket pair and dummy bytes.
        let (client, server) = UnixStream::pair().unwrap();
        client.set_nonblocking(true).unwrap();
        server
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let job = Job::default();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let ws = handshake(client, || false)?;
                let mut cmd = Command::new("/bin/sh");
                cmd.args([
                    "-c",
                    "printf '\\000\\200'; /usr/bin/head -c 3200 /dev/zero; exec /bin/sleep 5",
                ]);
                stream(&job, Mic::spawn(&mut cmd, false)?, ws)
            });
            let mut server = tungstenite::accept(server).unwrap();
            let first = server.read().unwrap().into_data();
            assert_eq!(first.len(), 6400);
            assert_eq!(&first[..4], &(-1f32).to_le_bytes());
            server
                .send(Message::Text(r#"{"text":"begin","is_final":true}"#.into()))
                .unwrap();
            server
                .send(Message::Text(r#"{"text":"par"}"#.into()))
                .unwrap();
            job.stop();
            assert_eq!(server.read().unwrap().into_data().len(), 4);
            assert_eq!(server.read().unwrap(), Message::Text("Done".into()));
            server
                .send(Message::Text(
                    r#"{"text":"part","is_final":true,"is_eof":true}"#.into(),
                ))
                .unwrap();
            assert_eq!(worker.join().unwrap().unwrap(), "begin part");
        });
    }

    #[test]
    fn incomplete_or_oversized_transcripts_are_not_committed() {
        let mut t = Transcript::default();
        t.update(r#"{"text":"interim"}"#).unwrap();
        assert!(t.update("Done!").is_err());
        assert!(
            t.update(&format!(r#"{{"text":"{}"}}"#, "x".repeat(MAX_TEXT + 1)))
                .is_err()
        );
    }
}
