use alacritty_terminal::Term;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::vte::ansi::{Color, CursorShape, NamedColor, Rgb};

pub const MAGIC: u32 = 0x3154_4B00; // "\0KT1"

pub const FLAG_BOLD: u16 = 1 << 0;
pub const FLAG_DIM: u16 = 1 << 1;
pub const FLAG_ITALIC: u16 = 1 << 2;
pub const FLAG_UNDERLINE: u16 = 1 << 3;
pub const FLAG_INVERSE: u16 = 1 << 4;
pub const FLAG_STRIKE: u16 = 1 << 5;
pub const FLAG_HIDDEN: u16 = 1 << 6;

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid = -1,
    Limit = -2,
    Io = -3,
    Closed = -4,
    Runtime = -5,
    InvalidHandle = -6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireColor {
    Default,
    Named(u8),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

struct Run {
    text: String,
    fg: WireColor,
    bg: WireColor,
    flags: u16,
}

impl Run {
    fn is_default_style(&self) -> bool {
        self.fg == WireColor::Default && self.bg == WireColor::Default && self.flags == 0
    }
}

fn map_color(color: Color, is_fg: bool, extra_flags: &mut u16) -> WireColor {
    match color {
        Color::Named(named) => match named {
            NamedColor::Black => WireColor::Named(0),
            NamedColor::Red => WireColor::Named(1),
            NamedColor::Green => WireColor::Named(2),
            NamedColor::Yellow => WireColor::Named(3),
            NamedColor::Blue => WireColor::Named(4),
            NamedColor::Magenta => WireColor::Named(5),
            NamedColor::Cyan => WireColor::Named(6),
            NamedColor::White => WireColor::Named(7),
            NamedColor::BrightBlack => WireColor::Named(8),
            NamedColor::BrightRed => WireColor::Named(9),
            NamedColor::BrightGreen => WireColor::Named(10),
            NamedColor::BrightYellow => WireColor::Named(11),
            NamedColor::BrightBlue => WireColor::Named(12),
            NamedColor::BrightMagenta => WireColor::Named(13),
            NamedColor::BrightCyan => WireColor::Named(14),
            NamedColor::BrightWhite => WireColor::Named(15),
            NamedColor::DimBlack => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(0)
            }
            NamedColor::DimRed => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(1)
            }
            NamedColor::DimGreen => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(2)
            }
            NamedColor::DimYellow => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(3)
            }
            NamedColor::DimBlue => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(4)
            }
            NamedColor::DimMagenta => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(5)
            }
            NamedColor::DimCyan => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(6)
            }
            NamedColor::DimWhite => {
                *extra_flags |= FLAG_DIM;
                WireColor::Named(7)
            }
            NamedColor::DimForeground => {
                *extra_flags |= FLAG_DIM;
                WireColor::Default
            }
            NamedColor::Foreground | NamedColor::BrightForeground => {
                if is_fg {
                    WireColor::Default
                } else {
                    WireColor::Named(7)
                }
            }
            NamedColor::Background | NamedColor::Cursor => {
                if is_fg {
                    WireColor::Named(0)
                } else {
                    WireColor::Default
                }
            }
        },
        Color::Indexed(idx) => WireColor::Indexed(idx),
        Color::Spec(Rgb { r, g, b }) => WireColor::Rgb(r, g, b),
    }
}

fn map_flags(cell_flags: Flags) -> u16 {
    let mut out = 0u16;
    if cell_flags.contains(Flags::BOLD) {
        out |= FLAG_BOLD;
    }
    if cell_flags.contains(Flags::DIM) {
        out |= FLAG_DIM;
    }
    if cell_flags.contains(Flags::ITALIC) {
        out |= FLAG_ITALIC;
    }
    if cell_flags.intersects(Flags::ALL_UNDERLINES) {
        out |= FLAG_UNDERLINE;
    }
    if cell_flags.contains(Flags::INVERSE) {
        out |= FLAG_INVERSE;
    }
    if cell_flags.contains(Flags::STRIKEOUT) {
        out |= FLAG_STRIKE;
    }
    if cell_flags.contains(Flags::HIDDEN) {
        out |= FLAG_HIDDEN;
    }
    out
}

fn push_bytes(out: &mut Vec<u8>, cap: usize, bytes: &[u8]) -> Result<(), Error> {
    if out.len().saturating_add(bytes.len()) > cap {
        return Err(Error::Limit);
    }
    out.extend_from_slice(bytes);
    Ok(())
}

fn push_u8(out: &mut Vec<u8>, cap: usize, v: u8) -> Result<(), Error> {
    push_bytes(out, cap, &[v])
}

fn push_u16(out: &mut Vec<u8>, cap: usize, v: u16) -> Result<(), Error> {
    push_bytes(out, cap, &v.to_le_bytes())
}

fn push_u32(out: &mut Vec<u8>, cap: usize, v: u32) -> Result<(), Error> {
    push_bytes(out, cap, &v.to_le_bytes())
}

fn push_i32(out: &mut Vec<u8>, cap: usize, v: i32) -> Result<(), Error> {
    push_bytes(out, cap, &v.to_le_bytes())
}

fn push_u64(out: &mut Vec<u8>, cap: usize, v: u64) -> Result<(), Error> {
    push_bytes(out, cap, &v.to_le_bytes())
}

fn push_str(out: &mut Vec<u8>, cap: usize, s: &str) -> Result<(), Error> {
    let len = u32::try_from(s.len()).map_err(|_| Error::Limit)?;
    push_u32(out, cap, len)?;
    push_bytes(out, cap, s.as_bytes())
}

fn push_color(out: &mut Vec<u8>, cap: usize, color: WireColor) -> Result<(), Error> {
    match color {
        WireColor::Default => push_u8(out, cap, 0),
        WireColor::Named(idx) => {
            push_u8(out, cap, 1)?;
            push_u8(out, cap, idx)
        }
        WireColor::Indexed(idx) => {
            push_u8(out, cap, 2)?;
            push_u8(out, cap, idx)
        }
        WireColor::Rgb(r, g, b) => {
            push_u8(out, cap, 3)?;
            push_bytes(out, cap, &[r, g, b])
        }
    }
}

/// Extract the visible terminal screen and encode it into the compact binary format.
pub fn extract_snapshot<T: alacritty_terminal::event::EventListener>(
    term: &Term<T>,
    generation: u64,
    title: &str,
    exited: bool,
    exit_code: Option<i32>,
    cap: usize,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let grid = term.grid();
    let cols = grid.columns().min(u16::MAX as usize) as u16;
    let rows = grid.screen_lines().min(u16::MAX as usize) as u16;
    let display_offset = grid.display_offset();
    let history_size = grid.history_size();

    let content = term.renderable_content();
    let cursor_col = content.cursor.point.column.0.min(cols.saturating_sub(1) as usize) as u16;
    let raw_cursor_row = content.cursor.point.line.0 + display_offset as i32;
    let cursor_on_screen = raw_cursor_row >= 0 && raw_cursor_row < rows as i32;
    let cursor_row = if cursor_on_screen {
        raw_cursor_row as u16
    } else {
        0
    };
    let cursor_visible = cursor_on_screen && content.cursor.shape != CursorShape::Hidden;

    let mut state_bits = 0u8;
    if cursor_visible {
        state_bits |= 1 << 0;
    }
    if exited {
        state_bits |= 1 << 1;
    }
    if exit_code.is_some() {
        state_bits |= 1 << 2;
    }

    push_u32(out, cap, MAGIC)?;
    push_u64(out, cap, generation)?;
    push_u16(out, cap, cols)?;
    push_u16(out, cap, rows)?;
    push_u16(out, cap, cursor_col)?;
    push_u16(out, cap, cursor_row)?;
    push_u8(out, cap, state_bits)?;
    push_i32(out, cap, exit_code.unwrap_or(0))?;
    push_u32(out, cap, display_offset.min(u32::MAX as usize) as u32)?;
    push_u32(out, cap, history_size.min(u32::MAX as usize) as u32)?;
    push_str(out, cap, title)?;
    push_u16(out, cap, rows)?;

    let mut runs: Vec<Run> = Vec::with_capacity(8);
    for screen_row in 0..(rows as i32) {
        runs.clear();
        let line = Line(screen_row - display_offset as i32);
        let row_cells = &grid[line];

        for col in 0..(cols as usize) {
            let cell = &row_cells[Column(col)];
            if cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }
            let mut flags = map_flags(cell.flags);
            let fg = map_color(cell.fg, true, &mut flags);
            let bg = map_color(cell.bg, false, &mut flags);

            let push_into_prev = runs
                .last()
                .is_some_and(|r| r.fg == fg && r.bg == bg && r.flags == flags);

            if !push_into_prev {
                runs.push(Run {
                    text: String::new(),
                    fg,
                    bg,
                    flags,
                });
            }
            let run = runs.last_mut().expect("just pushed");
            run.text.push(cell.c);
            if let Some(zerowidth) = cell.zerowidth() {
                for &zw in zerowidth {
                    run.text.push(zw);
                }
            }
        }

        // Trim trailing default-styled blank spaces to keep snapshots compact.
        while let Some(last) = runs.last_mut() {
            if last.is_default_style() {
                let trimmed = last.text.trim_end_matches(' ').len();
                last.text.truncate(trimmed);
                if last.text.is_empty() {
                    runs.pop();
                    continue;
                }
            }
            break;
        }

        let run_count = u16::try_from(runs.len()).map_err(|_| Error::Limit)?;
        push_u16(out, cap, run_count)?;
        for run in &runs {
            push_color(out, cap, run.fg)?;
            push_color(out, cap, run.bg)?;
            push_u16(out, cap, run.flags)?;
            push_str(out, cap, &run.text)?;
        }
    }

    Ok(())
}
