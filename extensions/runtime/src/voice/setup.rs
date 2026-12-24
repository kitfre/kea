use super::Job;
use std::path::{Path, PathBuf};

#[path = "../../../voice/catalog.rs"]
mod catalog;
use catalog::VOICE;

impl crate::setup::Job for Job {
    fn cancelled(&self) -> bool {
        self.cancelled()
    }
    fn progress(&self, detail: &str, percent: u8) {
        self.progress(detail, percent);
    }
}

pub(super) fn root() -> Result<PathBuf, String> {
    VOICE.root()
}
pub(super) fn installed(dir: &Path) -> bool {
    VOICE.installed(dir)
}
pub(super) fn remove(dir: &Path) -> Result<(), String> {
    VOICE.remove(dir)
}
pub(super) fn install(dir: &Path, job: &Job) -> Result<(), String> {
    VOICE.install(dir, job)
}
