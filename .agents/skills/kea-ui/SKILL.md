---
name: kea-ui
description: Inspect and drive the user's active Kea terminal or desktop UI using ui/state, ui/peek, ui/view, and ui/configure when the user asks or invites UI changes.
---

# Kea UI Control (`ui/*`)

Kea exposes four local adapter tools to agents in the **currently active room**. Calls from sessions in unfocused rooms are rejected, and mutating calls are refused while Kea has an active modal (quit confirmation, approval, reset) or voice recording.

## Etiquette

- **Only drive the user's Kea UI when the user asks or clearly invites it** (for example: "open the spec beside chat", "switch to the board", "try the latte theme"). Do not move panels, open files, or change themes unprompted.
- **Keep the user's keyboard focus intact:** `ui/peek` defaults to `mode: "split"` and `focus: false`. Keep those defaults unless the user explicitly asks to focus the file or pop it out, so you never interrupt typing in the composer.
- Every mutating call posts a visible `@handle` attribution notice in Kea's status line and never clears drafts, submits messages, approves prompts, or executes commands.

## Tools

### `ui/state`
Read-only snapshot of the active Kea UI.
- **Params:** `{}` (empty object)
- **Returns:** `{ surface: "tui"|"gui", room_id, room_name, mode, cols, rows, theme, split_ratio, peek?, extension?, gui? }`
  - `peek` (when open): `{ open, split, floating, focused, path, line, diff_mode, raw }`
  - `extension` (when an external Wasm extension is open): extension name
  - `gui` (when `surface == "gui"`): `{ font_size, density, motion, terminal_open, popout_peek, popout_diff, pinned_rooms }`

### `ui/peek`
Open, update, or close File Peek. Paths are strictly confined to the active room's attached workspaces (`..` traversal and symlinks escaping workspace roots are rejected).
- **Params:**
  - `path?: string` — relative to an attached workspace (or `<workspace>/<rel>` when multiple workspaces are attached) or an absolute path inside an attached workspace.
  - `close?: boolean` — close File Peek (including a GUI pop-out peek window).
  - `mode?: "split" | "overlay" | "popout"` — default `"split"` when opening. TUI splits require width `>= 100` cols (otherwise falls back to `"overlay"` and reports `actual_mode` + `note`). `"popout"` opens a native window in GUI and degrades to `"split"`/`"overlay"` in TUI.
  - `line?: integer` — 1-indexed line anchor.
  - `diff?: boolean` — toggle diff view.
  - `raw?: boolean` — toggle raw vs rendered Markdown.
  - `focus?: boolean` — default `false` when opening.

### `ui/view`
Navigate panels, launch an external extension, show the GUI terminal, or switch/pop-out an existing open room (never creates, deletes, or archives rooms). Pass either `target` or `room` (not both in one call).
- **Params:**
  - `target?: "chat" | "board" | "notes" | "ledger" | "slots" | "projects" | "usage" | "repl" | "book" | "channels" | "agents" | "extensions" | "terminal" | "extension"`
  - `name?: string` — required when `target == "extension"` (matches an installed external extension name).
  - `room?: string` — open room ID or `#name` (case-insensitive).
  - `popout?: boolean` — with `room` in GUI, opens a pinned pop-out room window; in TUI switches with a note.
  - `"terminal"` opens/shows the embedded PTY pane in GUI and returns a note in TUI.

### `ui/configure`
Update appearance and layout live and persist it.
- **Params:**
  - `theme?: string` — theme ID, display name, or unambiguous preset suffix (e.g. `"catppuccin-latte"` or `"latte"`).
  - `split_ratio?: number` — File Peek pane share, clamped to `0.25..=0.70` (shared by TUI and GUI; persists in GUI `gui.json` and applies live for the session in TUI).
  - `font_size?: number` — GUI only, clamped to `10.0..=24.0`.
  - `density?: "compact" | "comfortable" | "airy" | "spacious"` — GUI only (`"spacious"` aliases `"airy"`).
  - `motion?: "full" | "reduced" | "instant" | "off"` — GUI only (`"off"` aliases `"instant"`).
- In TUI, GUI-only fields are reported in `skipped`.
