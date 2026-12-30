use std::time::{Duration, Instant};

use crate::wire::{
    FLAG_BOLD, FLAG_DIM, FLAG_INVERSE, FLAG_ITALIC, FLAG_STRIKE, FLAG_UNDERLINE, MAGIC,
};
use crate::{
    kea_term_close, kea_term_open, kea_term_resize, kea_term_scroll, kea_term_scroll_bottom,
    kea_term_snapshot, kea_term_wait, kea_term_write,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum DecodedColor {
    Default,
    Named(u8),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DecodedRun {
    text: String,
    fg: DecodedColor,
    bg: DecodedColor,
    flags: u16,
}

#[derive(Debug, Clone)]
struct DecodedSnapshot {
    generation: u64,
    cols: u16,
    rows: u16,
    cursor_col: u16,
    cursor_row: u16,
    cursor_visible: bool,
    exited: bool,
    exit_code: Option<i32>,
    display_offset: u32,
    history_size: u32,
    title: String,
    lines: Vec<Vec<DecodedRun>>,
}

impl DecodedSnapshot {
    fn row_text(&self, row: usize) -> String {
        self.lines
            .get(row)
            .map(|runs| runs.iter().map(|r| r.text.as_str()).collect::<String>())
            .unwrap_or_default()
    }

    fn all_text(&self) -> String {
        (0..self.lines.len())
            .map(|r| self.row_text(r))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn decode_snapshot(bytes: &[u8]) -> DecodedSnapshot {
    let mut pos = 0usize;
    let read_u8 = |p: &mut usize| -> u8 {
        let v = bytes[*p];
        *p += 1;
        v
    };
    let read_u16 = |p: &mut usize| -> u16 {
        let v = u16::from_le_bytes(bytes[*p..*p + 2].try_into().unwrap());
        *p += 2;
        v
    };
    let read_u32 = |p: &mut usize| -> u32 {
        let v = u32::from_le_bytes(bytes[*p..*p + 4].try_into().unwrap());
        *p += 4;
        v
    };
    let read_i32 = |p: &mut usize| -> i32 {
        let v = i32::from_le_bytes(bytes[*p..*p + 4].try_into().unwrap());
        *p += 4;
        v
    };
    let read_u64 = |p: &mut usize| -> u64 {
        let v = u64::from_le_bytes(bytes[*p..*p + 8].try_into().unwrap());
        *p += 8;
        v
    };
    let read_str = |p: &mut usize| -> String {
        let len = read_u32(p) as usize;
        let s = std::str::from_utf8(&bytes[*p..*p + len])
            .unwrap()
            .to_string();
        *p += len;
        s
    };
    let read_color = |p: &mut usize| -> DecodedColor {
        match read_u8(p) {
            0 => DecodedColor::Default,
            1 => DecodedColor::Named(read_u8(p)),
            2 => DecodedColor::Indexed(read_u8(p)),
            3 => DecodedColor::Rgb(read_u8(p), read_u8(p), read_u8(p)),
            other => panic!("unexpected color tag {other}"),
        }
    };

    assert_eq!(read_u32(&mut pos), MAGIC);
    let generation = read_u64(&mut pos);
    let cols = read_u16(&mut pos);
    let rows = read_u16(&mut pos);
    let cursor_col = read_u16(&mut pos);
    let cursor_row = read_u16(&mut pos);
    let state_bits = read_u8(&mut pos);
    let exit_code_raw = read_i32(&mut pos);
    let display_offset = read_u32(&mut pos);
    let history_size = read_u32(&mut pos);
    let title = read_str(&mut pos);
    let line_count = read_u16(&mut pos) as usize;
    let mut lines = Vec::with_capacity(line_count);
    for _ in 0..line_count {
        let run_count = read_u16(&mut pos) as usize;
        let mut runs = Vec::with_capacity(run_count);
        for _ in 0..run_count {
            let fg = read_color(&mut pos);
            let bg = read_color(&mut pos);
            let flags = read_u16(&mut pos);
            let text = read_str(&mut pos);
            runs.push(DecodedRun {
                text,
                fg,
                bg,
                flags,
            });
        }
        lines.push(runs);
    }
    assert_eq!(pos, bytes.len(), "trailing unconsumed snapshot bytes");

    DecodedSnapshot {
        generation,
        cols,
        rows,
        cursor_col,
        cursor_row,
        cursor_visible: (state_bits & 1) != 0,
        exited: (state_bits & 2) != 0,
        exit_code: if (state_bits & 4) != 0 {
            Some(exit_code_raw)
        } else {
            None
        },
        display_offset,
        history_size,
        title,
        lines,
    }
}

fn open_json(req: &serde_json::Value) -> i64 {
    let bytes = serde_json::to_vec(req).unwrap();
    let h = unsafe { kea_term_open(bytes.as_ptr(), bytes.len()) };
    assert!(h > 0, "kea_term_open failed with {h}");
    h
}

fn snapshot_now(handle: i64, since_gen: u64) -> Option<DecodedSnapshot> {
    let mut buf = vec![0u8; 65_536];
    let n = unsafe { kea_term_snapshot(handle, since_gen, buf.as_mut_ptr(), buf.len()) };
    assert!(n >= 0, "kea_term_snapshot failed with {n}");
    if n == 0 {
        None
    } else {
        Some(decode_snapshot(&buf[..n as usize]))
    }
}

fn wait_until<F>(handle: i64, timeout: Duration, mut pred: F) -> DecodedSnapshot
where
    F: FnMut(&DecodedSnapshot) -> bool,
{
    let deadline = Instant::now() + timeout;
    let mut generation = 0u64;
    let mut last: Option<DecodedSnapshot> = None;
    while Instant::now() < deadline {
        if let Some(snap) = snapshot_now(handle, generation) {
            generation = snap.generation;
            if pred(&snap) {
                return snap;
            }
            last = Some(snap);
        }
        let rem = deadline.saturating_duration_since(Instant::now());
        let ms = rem.as_millis().min(200) as u32;
        if ms > 0 {
            let _ = kea_term_wait(handle, generation, ms);
        }
    }
    panic!(
        "timed out waiting for predicate; last snapshot: {:?}",
        last.as_ref().map(|s| (s.generation, s.exited, s.all_text()))
    );
}

#[test]
fn pty_echo_ansi_colors_flags_and_title() {
    let script = "printf '\\033]0;kea-demo\\007\\033[1;32mhello\\033[0m \\033[3;4;7;9;38;5;208;48;2;10;20;30mstyled\\033[0m \\033[2mdim\\033[0m\\n'";
    let h = open_json(&serde_json::json!({
        "shell": "/bin/sh",
        "args": ["-c", script],
        "cols": 80,
        "rows": 24,
        "scrollback": 100
    }));

    let snap = wait_until(h, Duration::from_secs(5), |s| {
        s.exited && s.all_text().contains("styled") && s.all_text().contains("dim")
    });

    assert_eq!(snap.cols, 80);
    assert_eq!(snap.rows, 24);
    assert_eq!(snap.title, "kea-demo");
    assert!(snap.exited);
    assert_eq!(snap.exit_code, Some(0));
    assert!(snap.cursor_visible);
    assert_eq!(snap.cursor_row, 1);
    assert_eq!(snap.cursor_col, 0);

    let runs = &snap.lines[0];
    let hello = runs.iter().find(|r| r.text == "hello").expect("hello run");
    assert_eq!(hello.fg, DecodedColor::Named(2));
    assert_eq!(hello.bg, DecodedColor::Default);
    assert_ne!(hello.flags & FLAG_BOLD, 0);

    let styled = runs
        .iter()
        .find(|r| r.text == "styled")
        .expect("styled run");
    assert_eq!(styled.fg, DecodedColor::Indexed(208));
    assert_eq!(styled.bg, DecodedColor::Rgb(10, 20, 30));
    assert_ne!(styled.flags & FLAG_ITALIC, 0);
    assert_ne!(styled.flags & FLAG_UNDERLINE, 0);
    assert_ne!(styled.flags & FLAG_INVERSE, 0);
    assert_ne!(styled.flags & FLAG_STRIKE, 0);

    let dim = runs.iter().find(|r| r.text == "dim").expect("dim run");
    assert_ne!(dim.flags & FLAG_DIM, 0);

    // Unchanged since_gen returns 0 bytes immediately.
    assert!(snapshot_now(h, snap.generation).is_none());

    // Buffer too small returns -2.
    let mut tiny = [0u8; 4];
    let small_rc = unsafe { kea_term_snapshot(h, 0, tiny.as_mut_ptr(), tiny.len()) };
    assert_eq!(small_rc, -2);

    kea_term_close(h);
}

#[test]
fn interactive_write_and_resize() {
    let h = open_json(&serde_json::json!({
        "shell": "/bin/sh",
        "args": ["-c", "stty -echo; read line; printf 'GOT:%s\\n' \"$line\"; stty size"],
        "cols": 60,
        "rows": 18
    }));

    // Resize before sending input so `stty size` observes the new dimensions.
    assert_eq!(kea_term_resize(h, 72, 22), 0);

    let input = b"ping-kea\n";
    assert_eq!(
        unsafe { kea_term_write(h, input.as_ptr(), input.len()) },
        0
    );

    let snap = wait_until(h, Duration::from_secs(5), |s| {
        s.exited && s.all_text().contains("GOT:ping-kea")
    });
    assert_eq!(snap.cols, 72);
    assert_eq!(snap.rows, 22);
    assert!(
        snap.all_text().contains("22 72"),
        "expected stty size '22 72' in:\n{}",
        snap.all_text()
    );

    kea_term_close(h);
}

#[test]
fn scrollback_and_scroll_bottom() {
    let h = open_json(&serde_json::json!({
        "shell": "/bin/sh",
        "args": ["-c", "i=1; while [ $i -le 40 ]; do printf 'LINE-%02d\\n' $i; i=$((i+1)); done"],
        "cols": 40,
        "rows": 10,
        "scrollback": 200
    }));

    let snap = wait_until(h, Duration::from_secs(5), |s| {
        s.exited && s.all_text().contains("LINE-40")
    });
    assert_eq!(snap.display_offset, 0);
    assert!(
        snap.history_size >= 30,
        "expected scrollback history >= 30, got {}",
        snap.history_size
    );
    assert!(!snap.all_text().contains("LINE-01"));

    // Scroll up into history.
    assert_eq!(kea_term_scroll(h, 25), 0);
    let scrolled = snapshot_now(h, snap.generation).expect("scroll must bump generation");
    assert!(scrolled.display_offset >= 20);
    assert!(!scrolled.all_text().contains("LINE-40"));

    // Scroll all the way to top.
    assert_eq!(kea_term_scroll(h, i32::MAX), 0);
    let top = snapshot_now(h, scrolled.generation).expect("scroll top must bump generation");
    assert!(
        top.all_text().contains("LINE-01"),
        "expected LINE-01 at top:\n{}",
        top.all_text()
    );

    // Scroll back to bottom.
    assert_eq!(kea_term_scroll_bottom(h), 0);
    let bottom = snapshot_now(h, top.generation).expect("scroll bottom must bump generation");
    assert_eq!(bottom.display_offset, 0);
    assert!(bottom.all_text().contains("LINE-40"));

    // Scrolling bottom again when already at bottom is a no-op (no generation bump).
    assert_eq!(kea_term_scroll_bottom(h), 0);
    assert!(snapshot_now(h, bottom.generation).is_none());

    kea_term_close(h);
}

#[test]
fn close_long_running_child_without_hanging() {
    let h = open_json(&serde_json::json!({
        "shell": "/bin/sh",
        "args": ["-c", "printf 'ready\\n'; exec /bin/sleep 30"],
        "cols": 40,
        "rows": 10
    }));

    let _ = wait_until(h, Duration::from_secs(5), |s| s.all_text().contains("ready"));

    let started = Instant::now();
    kea_term_close(h);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "kea_term_close took too long: {:?}",
        started.elapsed()
    );

    // Subsequent calls on closed handle fail cleanly with invalid handle.
    let mut buf = [0u8; 64];
    assert_eq!(
        unsafe { kea_term_snapshot(h, 0, buf.as_mut_ptr(), buf.len()) },
        -6
    );
    assert_eq!(kea_term_resize(h, 80, 24), -6);
    assert_eq!(unsafe { kea_term_write(h, b"x".as_ptr(), 1) }, -6);
    // Double close is a safe no-op.
    kea_term_close(h);
}

#[test]
fn cursor_positioning_visibility_and_alt_screen() {
    let script = r#"printf 'main-screen\033[?1049h\033[2;5HALT\033[?25l'; read _dummy"#;
    let h = open_json(&serde_json::json!({
        "shell": "/bin/sh",
        "args": ["-c", script],
        "cols": 40,
        "rows": 10
    }));

    let snap = wait_until(h, Duration::from_secs(5), |s| s.all_text().contains("ALT"));
    assert!(!snap.all_text().contains("main-screen"));
    assert_eq!(snap.row_text(1), "    ALT");
    assert!(!snap.cursor_visible);
    assert_eq!(snap.cursor_row, 1);
    assert_eq!(snap.cursor_col, 7);

    // Waiting with matching generation times out cleanly (0) when idle.
    assert_eq!(kea_term_wait(h, snap.generation, 25), 0);

    kea_term_close(h);
}
