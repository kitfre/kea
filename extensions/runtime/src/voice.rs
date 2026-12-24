//! Native-only capabilities. One foreground job and one replaceable snapshot:
//! a slow renderer never queues audio or a history of interim transcripts.
mod capture;
mod setup;

use serde::Serialize;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

#[derive(Default, Serialize)]
struct Report {
    done: bool,
    error: String,
    detail: String,
    progress: u8,
    recorder: bool,
    server: bool,
    managed: bool,
    text: String,
    level: Option<u8>,
}

#[derive(Default)]
struct Job {
    cancelled: AtomicBool,
    stopping: AtomicBool,
    report: Mutex<Option<Report>>,
}

impl Job {
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
    fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
    }
    fn stopping(&self) -> bool {
        self.stopping.load(Ordering::Acquire)
    }

    fn publish(&self, report: Report) {
        *self.report.lock().unwrap_or_else(|e| e.into_inner()) = Some(report);
    }

    fn progress(&self, detail: &str, percent: u8) {
        self.publish(Report {
            detail: detail.into(),
            progress: percent,
            ..Report::default()
        });
    }

    fn preview(&self, text: &str, level: Option<u8>) {
        self.publish(Report {
            text: text.into(),
            level,
            ..Report::default()
        });
    }

    fn run(&self, op: Operation, out: &mut Report) -> Result<(), String> {
        let dir = setup::root();
        match op {
            Operation::Check => {
                (out.recorder, out.server) = capture::check();
                out.managed = dir.is_ok_and(|p| setup::installed(&p));
                out.detail = if out.recorder && out.server {
                    "Local service ready"
                } else if out.managed {
                    "Ready on demand"
                } else {
                    "Start your local service or install Voice"
                }
                .into();
            }
            Operation::Install => {
                if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
                    return Err("Managed voice requires Linux x86-64".into());
                }
                setup::install(&dir?, self)?;
                out.detail = "Installed · ready on demand".into();
                out.managed = true;
            }
            Operation::Remove => {
                setup::remove(&dir?)?;
                out.detail = "Managed files removed".into();
            }
            Operation::Record => {
                let managed = dir.as_deref().ok().filter(|p| setup::installed(p));
                // No silent switch to another recorder after starting capture.
                let local = if managed.is_some() {
                    capture::check() != (true, true)
                } else {
                    false
                };
                if self.cancelled() || self.stopping() {
                    return Ok(());
                }
                out.text = capture::record(self, if local { managed } else { None })?;
            }
        }
        Ok(())
    }
}

enum Operation {
    Check,
    Install,
    Remove,
    Record,
}

struct Active {
    job: Arc<Job>,
    worker: JoinHandle<()>,
}
static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

// These functions are linked into the Blood host, never imported by Wasm.
#[unsafe(no_mangle)]
pub extern "C" fn kea_voice_start(op: i32) -> i32 {
    let op = match op {
        1 => Operation::Check,
        2 => Operation::Install,
        3 => Operation::Remove,
        4 => Operation::Record,
        _ => return -1,
    };
    let Ok(mut slot) = ACTIVE.lock() else {
        return -1;
    };
    if slot.is_some() {
        return -1;
    }
    let job = Arc::new(Job::default());
    let task = Arc::clone(&job);
    let worker = thread::Builder::new()
        .name("kea-voice".into())
        .spawn(move || {
            let mut report = Report {
                done: true,
                ..Report::default()
            };
            let result = catch_unwind(AssertUnwindSafe(|| task.run(op, &mut report)))
                .unwrap_or_else(|_| Err("Voice worker failed".into()));
            if let Err(reason) = result {
                report.error = reason;
            }
            task.publish(report);
        });
    let Ok(worker) = worker else { return -1 };
    *slot = Some(Active { job, worker });
    0
}

/// # Safety
/// The host supplies a writable, non-aliased buffer of cap bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kea_voice_poll(out: *mut u8, cap: usize) -> i32 {
    let Ok(mut slot) = ACTIVE.lock() else {
        return -1;
    };
    let Some(active) = slot.as_ref() else {
        return -1;
    };
    let report = active
        .job
        .report
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
    let Some(report) = report else { return 0 };
    if report.done
        && let Some(active) = slot.take()
    {
        let _ = active.worker.join();
    }
    let Ok(bytes) = serde_json::to_vec(&report) else {
        return -1;
    };
    if out.is_null() || bytes.len() > cap || bytes.len() > i32::MAX as usize {
        return -1;
    }
    // SAFETY: length checked above, output borrowed exclusively by this call.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
    }
    bytes.len() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn kea_voice_signal(signal: i32) {
    let Ok(mut slot) = ACTIVE.lock() else { return };
    let Some(active) = slot.as_ref() else { return };
    if signal == 1 {
        active.job.stop();
        return;
    }
    active.job.cancel();
    // Esc never waits for the worker. Only shutdown or an ABI failure joins.
    if signal == 3
        && let Some(active) = slot.take()
    {
        let _ = active.worker.join();
    }
}
