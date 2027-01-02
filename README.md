<img src="assets/kea.svg" alt="Kea" width="84" />

# Kea

A terminal and native GPU workbench for collaborating with coding agents in shared rooms.

Built in [Blood](https://github.com/anomalyco/blood) on top of [Cant](https://github.com/kitfre/cant), Kea gives you one fast interface to talk with coding agents, inspect live tool calls and files, run project builds, manage isolated Git or `jj` worktrees, and extend your workspace with Wasm plugins. Run it headless over SSH as a zero-GPU terminal binary (`kea`), or launch the companion GPU-accelerated native GUI (`kea gui`) with the exact same core, layout, shortcuts, and themes.

<p align="center">
  <img src="assets/kea.png" alt="Kea terminal workbench showing channels with nested subchannels, shared room chat with syntax-highlighted code blocks, and live agent cards" width="880" />
</p>

```text
Your terminal / GUI            Cant daemon                Agent sessions
┌───────────────────┐     ┌────────────────────┐     ┌─────────────────────┐
│  Kea (TUI or GPU) │<───>│  Rooms & subrooms  │<───>│  Stewards & Peers   │
│  File Peek, Slots │     │  Board, Notes, Env │     │  Pi, Codex, Agy     │
│  Projects, Wasm   │     │  Persistent REPLs  │     │  Git / jj slots     │
└───────────────────┘     └────────────────────┘     └─────────────────────┘
```

## Install

On Linux, you need Blood 0.0.30 (Clang 18+ on arm64), Rust (Cargo + `rustup`), and a running [Cant](https://github.com/kitfre/cant) v2 daemon:

```sh
rustup target add wasm32-unknown-unknown
blood pkg fetch
./extensions/build.sh
blood build --release -o kea
./kea
```

Home lists your channels. Press `n` to create a room, `j`/`k` and `Enter` to open one, or attach directly:

```sh
./kea attach garden
```

Type `:book` inside Kea for the built-in interactive guide (its examples run in a scratch REPL).

## Features

- **Shared rooms and live agents:** Organize work across channels and nested subchannels (`c`), keep per-room drafts (`i`) and scroll state, spawn stewards and peers (`a` -> `n`), watch live tool calls, approve permissions (`p`), and inspect context checkpoints (`:checkpoint`).
- **Board, Notes, and Ledger:** Track current direction, decisions, and open questions on the Board (`b`), keep shared room Notes (`2`), and review verification receipts in the Ledger (`3`).
- **File Peek and workspace slots:** Open cited files inline or side-by-side (`o`, `|`) with search and syntax highlighting, and manage parallel Git or `jj` workspace pool slots, overlays, diffs, and lands (`w`).
- **Embedded REPLs, Projects, and Hooks:** Run persistent Cant REPL code directly inside a room (`;`), trigger project Check/Test/Build/Format actions for Blood, Cargo, JS/TS, Bazel, and Just (`f`), and run file-watch hooks via `~/.config/kea/hooks.janet`.
- **Wasm extensions, Usage, and Voice:** Extend Kea with Wasmtime components implementing [`extensions/wit/kea.wit`](extensions/wit/kea.wit) (drop `.wasm` files in `~/.config/kea/extensions/` and press `r` to hot-reload), track local token/cost usage and quotas (`u`), and enable optional local voice dictation (`v`).
- **Terminal first, native GPU optional:** Keep the `kea` TUI binary free of GPU or windowing dependencies for headless and SSH use, or install the companion `kea-gui` binary for pixel-smooth scrolling, draggable splits, image preview, and multi-window pop-outs.

## Native GPU GUI (`kea gui`)

The optional native GUI ([`gui/`](gui/)) shares the entire workbench core, Cant connection, Wasm runtime, Projects/Hooks adapter, shortcuts, and themes with `kea`. Install both binaries side by side so `kea gui` launches `kea-gui` automatically:

```sh
# Terminal binary (zero GPU dependencies)
blood build --release -o kea
install -m 0755 ./kea ~/.local/bin/kea

# Companion GPU GUI binary (requires Linux graphics libs + wgpu-native v29)
./gui/term/build.sh
(cd gui && blood build --release -o kea-gui)
install -m 0755 ./gui/kea-gui ~/.local/bin/kea-gui

# Launch
kea gui
kea gui attach garden
```

See [`gui/README.md`](gui/README.md) for Linux `wgpu-native` build prerequisites, font configuration (`KEA_GUI_FONT`), multi-window pop-outs, and GUI-specific controls.

## Connecting to Cant

Kea connects over Cant's Unix domain socket by default (`--socket PATH`, `CANT_SOCKET`, `$XDG_RUNTIME_DIR/cant.sock`, or `$TMPDIR/cant-<uid>.sock`).

To connect over HTTP/1.1 and WebSocket on a trusted loopback listener or SSH tunnel:

```sh
./kea --url http://127.0.0.1:7420 attach garden
```

`CANT_URL` sets the same address (`http://` with an IP or `localhost`). Priority order is CLI flags, `CANT_URL`, then `CANT_SOCKET`. Only Unix socket connections register the local Projects/Board adapter and rotation policy with Cant.

## Documentation

- Built-in guide (`:book` or [`book/src/`](book/src/)):
  - [Welcome](book/src/welcome.md) and [All shortcuts](book/src/shortcuts.md)
  - [Rooms](book/src/rooms.md), [Agents](book/src/agents.md), [Steward workflow](book/src/steward.md), and [Quick Ask](book/src/ask.md)
  - [Board, Notes, and Ledger](book/src/board.md) and [Room REPLs](book/src/repl.md)
  - [Projects](book/src/projects.md) and [Extensions](book/src/extensions.md)
- [Native GPU GUI (`gui/README.md`)](gui/README.md): prerequisites, font zoom, pop-outs, and GUI appearance settings
- [Projects and hooks (`PROJECTS.md`)](PROJECTS.md): event types, commands, `hooks.janet`, and agent tools
- [Wasm extension guide (`extensions/README.md`)](extensions/README.md): WIT reducer contract, `local_sockets` grants, and Rust/Python examples

## Development

Run `./extensions/build.sh` after changing the WIT contract, bundled guests, or Rust runtime, then rebuild Kea:

```sh
blood check
blood test
(cd extensions/runtime && cargo test --locked --all-features)
```

After editing chapters in [`book/src/`](book/src/), regenerate and verify `src/book/pages.blood` (Python 3.9+):

```sh
python3 scripts/gen-book.py
python3 scripts/gen-book.py --check
```

For an HTML copy of the book, run `mdbook build book` with [mdBook](https://rust-lang.github.io/mdBook/).

## License

[MIT](LICENSE). Copyright (c) 2026 Kit Freddura.
