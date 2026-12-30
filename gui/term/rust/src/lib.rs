mod wire;

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::panic::catch_unwind;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::term::Config as TermConfig;
use alacritty_terminal::vte::ansi::Processor;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::Deserialize;

use crate::wire::{Error, extract_snapshot};

const MAX_REQ_BYTES: usize = 65_536;
const MAX_WRITE_BYTES: usize = 1_048_576;
const MAX_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
const MIN_DIM: u16 = 1;
const MAX_DIM: u16 = 500;
const DEFAULT_COLS: u16 = 80;
const DEFAULT_ROWS: u16 = 24;
const DEFAULT_SCROLLBACK: u32 = 10_000;
const MAX_SCROLLBACK: u32 = 100_000;

#[derive(Debug, Deserialize)]
struct OpenRequest {
    #[serde(default)]
    cwd: String,
    #[serde(default)]
    shell: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    cols: u16,
    #[serde(default)]
    rows: u16,
    #[serde(default = "default_scrollback")]
    scrollback: u32,
}

fn default_scrollback() -> u32 {
    DEFAULT_SCROLLBACK
}

#[derive(Clone, Copy, Debug)]
struct TermSize {
    columns: usize,
    screen_lines: usize,
}

impl TermSize {
    fn new(cols: u16, rows: u16) -> Self {
        Self {
            columns: cols as usize,
            screen_lines: rows as usize,
        }
    }
}

impl Dimensions for TermSize {
    fn total_lines(&self) -> usize {
        self.screen_lines
    }

    fn screen_lines(&self) -> usize {
        self.screen_lines
    }

    fn columns(&self) -> usize {
        self.columns
    }
}

#[derive(Default)]
struct EventInbox {
    title_update: Option<Option<String>>,
    pty_writes: Vec<String>,
    dirty: bool,
}

#[derive(Clone)]
struct EventProxy {
    inbox: Arc<Mutex<EventInbox>>,
}

impl EventProxy {
    fn new() -> Self {
        Self {
            inbox: Arc::new(Mutex::new(EventInbox::default())),
        }
    }

    fn drain(&self) -> EventInbox {
        match self.inbox.lock() {
            Ok(mut guard) => std::mem::take(&mut *guard),
            Err(_) => EventInbox::default(),
        }
    }
}

impl EventListener for EventProxy {
    fn send_event(&self, event: Event) {
        let Ok(mut inbox) = self.inbox.lock() else {
            return;
        };
        match event {
            Event::Title(title) => {
                inbox.title_update = Some(Some(title));
                inbox.dirty = true;
            }
            Event::ResetTitle => {
                inbox.title_update = Some(None);
                inbox.dirty = true;
            }
            Event::PtyWrite(text) => {
                inbox.pty_writes.push(text);
            }
            Event::Wakeup | Event::CursorBlinkingChange => {
                inbox.dirty = true;
            }
            _ => {}
        }
    }
}

struct TermState {
    term: Term<EventProxy>,
    title: String,
    exited: bool,
    exit_code: Option<i32>,
    generation: u64,
}

impl TermState {
    fn bump(&mut self, atomic_gen: &AtomicU64) {
        self.generation = self.generation.saturating_add(1);
        atomic_gen.store(self.generation, Ordering::Release);
    }
}

struct Session {
    state: Mutex<TermState>,
    changed: Condvar,
    generation: AtomicU64,
    closed: AtomicBool,
    events: EventProxy,
    writer: Mutex<Option<Box<dyn Write + Send>>>,
    master: Mutex<Option<Box<dyn MasterPty + Send>>>,
    child: Mutex<Option<Box<dyn Child + Send + Sync>>>,
    reader_thread: Mutex<Option<JoinHandle<()>>>,
}

impl Session {
    fn open(req: OpenRequest) -> Result<Arc<Self>, Error> {
        let cols = if req.cols == 0 {
            DEFAULT_COLS
        } else {
            req.cols.clamp(MIN_DIM, MAX_DIM)
        };
        let rows = if req.rows == 0 {
            DEFAULT_ROWS
        } else {
            req.rows.clamp(MIN_DIM, MAX_DIM)
        };
        let scrollback = req.scrollback.min(MAX_SCROLLBACK) as usize;

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|_| Error::Io)?;

        let shell = if !req.shell.is_empty() {
            req.shell
        } else {
            std::env::var("SHELL")
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "/bin/sh".to_string())
        };

        let mut cmd = CommandBuilder::new(shell);
        for arg in &req.args {
            cmd.arg(arg);
        }
        if !req.cwd.is_empty() {
            cmd.cwd(&req.cwd);
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");

        let child = pair.slave.spawn_command(cmd).map_err(|_| Error::Io)?;
        drop(pair.slave);

        let reader = pair.master.try_clone_reader().map_err(|_| Error::Io)?;
        let writer = pair.master.take_writer().map_err(|_| Error::Io)?;

        let events = EventProxy::new();
        let config = TermConfig {
            scrolling_history: scrollback,
            ..TermConfig::default()
        };
        let term = Term::new(config, &TermSize::new(cols, rows), events.clone());

        let session = Arc::new(Session {
            state: Mutex::new(TermState {
                term,
                title: String::new(),
                exited: false,
                exit_code: None,
                generation: 1,
            }),
            changed: Condvar::new(),
            generation: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            events,
            writer: Mutex::new(Some(writer)),
            master: Mutex::new(Some(pair.master)),
            child: Mutex::new(Some(child)),
            reader_thread: Mutex::new(None),
        });

        let weak = Arc::downgrade(&session);
        let handle = thread::Builder::new()
            .name("kea-term-reader".into())
            .spawn(move || reader_loop(weak, reader))
            .map_err(|_| Error::Io)?;

        if let Ok(mut guard) = session.reader_thread.lock() {
            *guard = Some(handle);
        }

        Ok(session)
    }

    fn write_bytes(&self, bytes: &[u8]) -> Result<(), Error> {
        if self.closed.load(Ordering::Acquire) {
            return Err(Error::Closed);
        }
        if bytes.is_empty() {
            return Ok(());
        }
        let mut guard = self.writer.lock().map_err(|_| Error::Runtime)?;
        let Some(writer) = guard.as_mut() else {
            return Err(Error::Closed);
        };
        match writer.write_all(bytes) {
            Ok(()) => {
                let _ = writer.flush();
                Ok(())
            }
            Err(err) => match err.kind() {
                std::io::ErrorKind::BrokenPipe
                | std::io::ErrorKind::ConnectionReset
                | std::io::ErrorKind::NotConnected => Err(Error::Closed),
                _ => {
                    if self.closed.load(Ordering::Acquire) {
                        Err(Error::Closed)
                    } else {
                        Err(Error::Io)
                    }
                }
            },
        }
    }

    fn resize(&self, cols: u32, rows: u32) -> Result<(), Error> {
        if self.closed.load(Ordering::Acquire) {
            return Err(Error::Closed);
        }
        if cols < MIN_DIM as u32
            || cols > MAX_DIM as u32
            || rows < MIN_DIM as u32
            || rows > MAX_DIM as u32
        {
            return Err(Error::Invalid);
        }
        let cols_u16 = cols as u16;
        let rows_u16 = rows as u16;

        // Resize PTY master before updating terminal grid (consistent lock order: master -> state).
        if let Ok(guard) = self.master.lock() {
            if let Some(master) = guard.as_ref() {
                let _ = master.resize(PtySize {
                    rows: rows_u16,
                    cols: cols_u16,
                    pixel_width: 0,
                    pixel_height: 0,
                });
            }
        }

        let mut state = self.state.lock().map_err(|_| Error::Runtime)?;
        state.term.resize(TermSize::new(cols_u16, rows_u16));
        state.bump(&self.generation);
        self.changed.notify_all();
        Ok(())
    }

    fn scroll(&self, delta: i32) -> Result<(), Error> {
        let scroll = if delta == i32::MIN {
            Scroll::Bottom
        } else if delta == i32::MAX {
            Scroll::Top
        } else {
            Scroll::Delta(delta)
        };
        let mut state = self.state.lock().map_err(|_| Error::Runtime)?;
        let before = state.term.grid().display_offset();
        state.term.scroll_display(scroll);
        let after = state.term.grid().display_offset();
        if before != after {
            state.bump(&self.generation);
            self.changed.notify_all();
        }
        Ok(())
    }

    fn scroll_bottom(&self) -> Result<(), Error> {
        self.scroll(i32::MIN)
    }

    fn wait_change(&self, since_gen: u64, timeout_ms: u32) -> Result<bool, Error> {
        if self.closed.load(Ordering::Acquire) {
            return Ok(true);
        }
        if since_gen == 0 || self.generation.load(Ordering::Acquire) != since_gen {
            return Ok(true);
        }
        let state = self.state.lock().map_err(|_| Error::Runtime)?;
        if state.generation != since_gen || self.closed.load(Ordering::Acquire) {
            return Ok(true);
        }
        if timeout_ms == 0 {
            return Ok(false);
        }
        let timeout = Duration::from_millis(timeout_ms.min(60_000) as u64);
        let (state, _) = self
            .changed
            .wait_timeout_while(state, timeout, |s| {
                s.generation == since_gen && !self.closed.load(Ordering::Acquire)
            })
            .map_err(|_| Error::Runtime)?;
        Ok(state.generation != since_gen || self.closed.load(Ordering::Acquire))
    }

    fn snapshot(&self, since_gen: u64, cap: usize) -> Result<Option<Vec<u8>>, Error> {
        // Fast path: skip locking when nothing changed since caller's last snapshot.
        if since_gen != 0 && self.generation.load(Ordering::Acquire) == since_gen {
            return Ok(None);
        }
        let state = self.state.lock().map_err(|_| Error::Runtime)?;
        if since_gen != 0 && state.generation == since_gen {
            return Ok(None);
        }
        let mut buf = Vec::with_capacity(cap.min(8192));
        extract_snapshot(
            &state.term,
            state.generation,
            &state.title,
            state.exited,
            state.exit_code,
            cap,
            &mut buf,
        )?;
        Ok(Some(buf))
    }

    fn close(&self) {
        if self.closed.swap(true, Ordering::AcqRel) {
            return;
        }
        self.changed.notify_all();
        // Drop PTY writer first to send EOF on stdin.
        if let Ok(mut guard) = self.writer.lock() {
            guard.take();
        }
        // Terminate and reap the child so the slave side closes and unblocks the reader.
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let deadline = Instant::now() + Duration::from_millis(500);
                loop {
                    match child.try_wait() {
                        Ok(Some(_)) | Err(_) => break,
                        Ok(None) => {
                            if Instant::now() >= deadline {
                                break;
                            }
                            thread::sleep(Duration::from_millis(5));
                        }
                    }
                }
            }
        }
        // Drop master PTY handle.
        if let Ok(mut guard) = self.master.lock() {
            guard.take();
        }
        // Wait briefly for reader thread to finish; detach if a stray grandchild holds the slave fd.
        if let Ok(mut guard) = self.reader_thread.lock() {
            if let Some(handle) = guard.take() {
                let deadline = Instant::now() + Duration::from_millis(300);
                while !handle.is_finished() && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(5));
                }
                if handle.is_finished() {
                    let _ = handle.join();
                }
            }
        }
    }
}

fn reader_loop(weak: std::sync::Weak<Session>, mut reader: Box<dyn Read + Send>) {
    let mut processor: Processor = Processor::new();
    let mut chunk = [0u8; 8192];

    loop {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                let Some(session) = weak.upgrade() else {
                    break;
                };
                if session.closed.load(Ordering::Acquire) {
                    break;
                }
                let pty_writes = {
                    let Ok(mut state) = session.state.lock() else {
                        break;
                    };
                    processor.advance(&mut state.term, &chunk[..n]);
                    let inbox = session.events.drain();
                    if let Some(update) = inbox.title_update {
                        state.title = update.unwrap_or_default();
                    }
                    state.bump(&session.generation);
                    session.changed.notify_all();
                    inbox.pty_writes
                };
                // Flush DSR/DA replies outside the Term lock to avoid any lock inversion.
                for reply in pty_writes {
                    let _ = session.write_bytes(reply.as_bytes());
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    // Record child exit status once the PTY stream ends.
    let Some(session) = weak.upgrade() else {
        return;
    };
    if session.closed.load(Ordering::Acquire) {
        return;
    }

    let exit_code = reap_exit_code(&session);
    if let Ok(mut state) = session.state.lock() {
        state.exited = true;
        state.exit_code = exit_code;
        state.bump(&session.generation);
        session.changed.notify_all();
    }
}

fn reap_exit_code(session: &Session) -> Option<i32> {
    let Ok(mut guard) = session.child.lock() else {
        return None;
    };
    let child = guard.as_mut()?;
    let deadline = Instant::now() + Duration::from_millis(250);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.exit_code() as i32),
            Ok(None) => {
                if Instant::now() >= deadline || session.closed.load(Ordering::Acquire) {
                    return None;
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(_) => return None,
        }
    }
}

struct Registry {
    last: i64,
    sessions: BTreeMap<i64, Arc<Session>>,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry {
    last: 0,
    sessions: BTreeMap::new(),
});

fn get_session(handle: i64) -> Result<Arc<Session>, Error> {
    if handle <= 0 {
        return Err(Error::InvalidHandle);
    }
    REGISTRY
        .lock()
        .map_err(|_| Error::Runtime)?
        .sessions
        .get(&handle)
        .cloned()
        .ok_or(Error::InvalidHandle)
}

fn guard<T: From<i32>>(f: impl FnOnce() -> Result<T, Error> + std::panic::UnwindSafe) -> T {
    catch_unwind(f)
        .unwrap_or(Err(Error::Runtime))
        .unwrap_or_else(|e| T::from(e as i32))
}

/// Open a PTY + Alacritty terminal session from a JSON `OpenRequest`.
/// Returns a positive handle on success, or a negative error code.
///
/// # Safety
/// `req` must be readable for `len` bytes (may be null if `len == 0`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kea_term_open(req: *const u8, len: usize) -> i64 {
    guard(|| {
        if len > MAX_REQ_BYTES {
            return Err(Error::Limit);
        }
        if req.is_null() && len != 0 {
            return Err(Error::Invalid);
        }
        let open_req = if len == 0 {
            OpenRequest {
                cwd: String::new(),
                shell: String::new(),
                args: Vec::new(),
                cols: DEFAULT_COLS,
                rows: DEFAULT_ROWS,
                scrollback: DEFAULT_SCROLLBACK,
            }
        } else {
            let slice = unsafe { std::slice::from_raw_parts(req, len) };
            serde_json::from_slice::<OpenRequest>(slice).map_err(|_| Error::Invalid)?
        };

        let session = Session::open(open_req)?;
        let mut reg = REGISTRY.lock().map_err(|_| Error::Runtime)?;
        let id = reg.last.checked_add(1).ok_or(Error::Runtime)?;
        reg.last = id;
        reg.sessions.insert(id, session);
        Ok(id)
    })
}

/// Write raw input bytes (keyboard / paste) to the PTY.
/// Returns `0` on success or a negative error code.
///
/// # Safety
/// `bytes` must be readable for `len` bytes (may be null if `len == 0`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kea_term_write(handle: i64, bytes: *const u8, len: usize) -> i32 {
    guard(|| {
        if len > MAX_WRITE_BYTES {
            return Err(Error::Limit);
        }
        if bytes.is_null() && len != 0 {
            return Err(Error::Invalid);
        }
        let data = if len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(bytes, len) }
        };
        let session = get_session(handle)?;
        session.write_bytes(data)?;
        Ok(0)
    })
}

/// Resize both PTY and terminal grid atomically.
/// Returns `0` on success or a negative error code.
#[unsafe(no_mangle)]
pub extern "C" fn kea_term_resize(handle: i64, cols: u32, rows: u32) -> i32 {
    guard(|| {
        let session = get_session(handle)?;
        session.resize(cols, rows)?;
        Ok(0)
    })
}

/// Scroll the terminal viewport by `delta` lines (positive = up into history,
/// negative = down toward live bottom; `i32::MIN` = bottom, `i32::MAX` = top).
/// Returns `0` on success or a negative error code.
#[unsafe(no_mangle)]
pub extern "C" fn kea_term_scroll(handle: i64, delta: i32) -> i32 {
    guard(|| {
        let session = get_session(handle)?;
        session.scroll(delta)?;
        Ok(0)
    })
}

/// Scroll the terminal viewport back to the live bottom (`display_offset = 0`).
/// Returns `0` on success or a negative error code.
#[unsafe(no_mangle)]
pub extern "C" fn kea_term_scroll_bottom(handle: i64) -> i32 {
    guard(|| {
        let session = get_session(handle)?;
        session.scroll_bottom()?;
        Ok(0)
    })
}

/// Snapshot the visible terminal screen into `out[..cap]`.
/// Returns `0` when unchanged (`generation == since_gen`), positive byte length when written,
/// or a negative error code (`-2` if `cap` is too small).
///
/// # Safety
/// `out` must be writable for `cap` bytes (may be null if `cap == 0`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kea_term_snapshot(
    handle: i64,
    since_gen: u64,
    out: *mut u8,
    cap: usize,
) -> i32 {
    guard(|| {
        if cap > MAX_SNAPSHOT_BYTES {
            return Err(Error::Limit);
        }
        if out.is_null() && cap != 0 {
            return Err(Error::Invalid);
        }
        let session = get_session(handle)?;
        let Some(encoded) = session.snapshot(since_gen, cap)? else {
            return Ok(0);
        };
        if encoded.len() > cap || encoded.len() > i32::MAX as usize {
            return Err(Error::Limit);
        }
        if !encoded.is_empty() {
            unsafe { std::ptr::copy_nonoverlapping(encoded.as_ptr(), out, encoded.len()) };
        }
        Ok(encoded.len() as i32)
    })
}

/// Wait up to `timeout_ms` milliseconds for the terminal generation to change
/// from `since_gen`. Returns `1` if changed, `0` if timed out, or a negative error code.
#[unsafe(no_mangle)]
pub extern "C" fn kea_term_wait(handle: i64, since_gen: u64, timeout_ms: u32) -> i32 {
    guard(|| {
        let session = get_session(handle)?;
        let changed = session.wait_change(since_gen, timeout_ms)?;
        Ok(if changed { 1 } else { 0 })
    })
}

/// Close the PTY, terminate the child cleanly, and free the session handle.
#[unsafe(no_mangle)]
pub extern "C" fn kea_term_close(handle: i64) {
    let _ = catch_unwind(|| {
        let session = {
            let Ok(mut reg) = REGISTRY.lock() else {
                return;
            };
            reg.sessions.remove(&handle)
        };
        if let Some(session) = session {
            session.close();
        }
    });
}

#[cfg(test)]
mod tests;
