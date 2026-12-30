<img src="assets/kea.svg" alt="Kea" width="84" />

# Kea

Kea is a terminal workbench for working alongside coding agents in shared rooms,
with an optional GPU-accelerated native GUI (`kea gui`) sharing the same core,
layout, shortcuts, and themes. It's written in
[Blood](https://github.com/anomalyco/blood) and built on
**[Cant](https://github.com/kitfre/cant)**.

<p align="center">
  <img src="assets/kea.png" alt="Kea terminal workbench showing channels with nested subchannels, shared room chat with syntax-highlighted code blocks, and live agent cards" width="880">
</p>

```text
                          Cant
                    +--------------+
  Your terminal     | Room: garden |    Agent sessions
  +-----------+     |              |    +-------------+
  |    Kea    |<--->| Chat, board  |<-->| Steward     |
  +-----------+     | and notes    |    | Peers       |
        |           +--------------+    +-------------+
        |                                      |
        +----------- Project folders ----------+
```

## Quick start

On Linux you'll need Blood 0.0.26 and a current stable Rust toolchain
with Cargo and rustup. Start a Cant v2 daemon, then run these commands from
the repository root:

```sh
rustup target add wasm32-unknown-unknown
blood pkg fetch
./extensions/build.sh
blood build --release -o kea
./kea
```

Home lists your channels. Press `n` to create a public room, or select a
room with `j` and `k` and press `Enter`. To open an existing room directly:

```sh
./kea attach garden
```

Type `:book` and press `Enter` for the built-in guide. Its examples run in
a scratch REPL. You can also read the [chapters](book/src/) on disk.

### Native GPU GUI (`kea gui`)

An optional GPU-accelerated native [GUI](gui/) shares the full workbench state,
Cant connection, Wasm extension runtime, Projects/Hooks adapter, Voice capture,
markdown/syntax renderer, keyboard shortcuts, and themes with the terminal
workbench — while keeping the `kea` terminal binary completely free of GPU or
windowing dependencies for headless and SSH machines.

**Linux build prerequisites:** Clang 19+, a Vulkan driver, development packages
for Wayland, XCB, xkbcommon, FreeType, HarfBuzz, and Fontconfig, plus
[wgpu-native v29](https://github.com/gfx-rs/wgpu-native/releases) installed in
`/usr/local/include/webgpu` and `/usr/local/lib` **at build time** (see the
[Blood `pkg/ui` README](https://github.com/anomalyco/blood/blob/v0.0.26/pkg/ui/README.md)).
Headless tests and the terminal binary do not require a GPU or `wgpu-native`.

Build and install both binaries side by side so `kea gui` finds `kea-gui` automatically:

```sh
# Install the terminal binary (zero GPU deps)
blood build --release -o kea
install -m 0755 ./kea ~/.local/bin/kea

# Build and install the companion GPU GUI binary
./gui/term/build.sh
(cd gui && blood build --release -o kea-gui)
install -m 0755 ./gui/kea-gui ~/.local/bin/kea-gui

# Launch the native GUI
kea gui
kea gui attach garden
```

All terminal workbench views and shortcuts work natively — Channels, Rooms,
Agent activity/history, Model picker, Spawn agent, Quick Ask (`?`, with corner
drag-resize), File Peek (`o` / split & overlay), Slots & Overlays (`w`), Board &
Frictions (`b` / `F`), Notes (`n`), Config / Projects / Hooks / Extensions /
Theme (`,` / `f`), Usage (`u`), REPL (`;`), Book (`:book`), Command palette
(`:`), Checkpoints (`:checkpoint`), Approvals, Resets, and Wasm extension panels
— alongside pixel-smooth scrolling with a floating Jump-to-Live pill, universal
double-click and right-click context menus, draggable pane splitters, code-block
copy cards, visual PNG/SVG File Peek, multi-window pop-outs (`↗` for File Peek,
Slot Diffs, and pinned rooms), persisted GUI appearance settings under `,`
Config → Theme, `Ctrl+`/`-`/`0` font zoom, and `Ctrl+C` copy. By default it
loads `CaskaydiaCove Nerd Font Mono` (falling back to `monospace`; override with
`KEA_GUI_FONT`).

## Connecting to Cant

Kea uses a Unix domain socket by default. It checks `--socket PATH`,
`CANT_SOCKET`, then `$XDG_RUNTIME_DIR/cant.sock`. Without a runtime directory
it looks for `cant-<uid>.sock` in `$TMPDIR` or `/tmp`.

For HTTP and WebSocket over TCP, use a trusted loopback listener or SSH tunnel:

```sh
./kea --url http://127.0.0.1:7420 attach garden
```

You can set `CANT_URL` to the same URL. Use `http://` with an IP address or
`localhost`. Command-line flags take priority, then `CANT_URL`, then
`CANT_SOCKET`. Only Unix connections register the local Projects and Board
adapter and the rotation policy with Cant.

## Inside the workbench

### Rooms and drafts

Press `i` to write. `Enter` posts to everyone in the room. `Esc` keeps the
draft while you read. Switch rooms with `c` and come back with `Tab`.
Each room keeps its draft and reading position until you quit. Scroll up to
pause automatic scrolling and press `t` to follow the conversation again.

### Live agents

Press `a` to focus the agent cards. Use `n` to add an agent, `Enter` to
inspect its tool calls or `p` to review a permission request. A `↻` beside
the context gauge means the session has an active checkpoint. When Kea sees
a rotation, the card adds `rotated` if there's space. Run
`:checkpoint` to see the context reading and checkpoint details.

### Board and Notes

Press `b` to see current work, decisions and open questions. Switch to Notes
with `2` and press `a` to add a shared card. The Ledger (`3`) lists receipts
from completed work. Open a receipt to see which checks ran before you mark
a note done.

### File Peek

Click a file link or its footnote in chat to open File Peek. From the
keyboard, press `o` to choose a link in view. Search with `/`, switch between
Markdown and source with `r`, or press `e` to open your editor. At 120 columns
or wider, `|` puts the file beside the conversation.

### Interactive REPLs

Press `;` in a room to run code in Cant. Definitions survive between calls.
Press `Tab` to complete a name. In the book, `;` opens a separate scratch
REPL. Try `:book repl`, then `1` and `Enter` to run the first example.

### Projects and Hooks

Press `f` to see attached folders or `+` in that list to attach one. `Enter`
shows actions for Blood, Cargo, JS/TS, Bazel and Just. Use `↑`/`↓` or `←`/`→`
to choose Check, Test, Build or Format. Review the command and
press `Enter` or `r` to run it. Managed agents can start these actions without a prompt.
Use trusted checkouts: actions run as you and Format rewrites files.

Press `h` on a folder and `Space` to watch for changes. The default rules
check saved sources. Press `f` before or during a watch to opt into Format on save
when available. Kea reads `~/.config/kea/hooks.janet` when you start
watching. Press `r` to reload it. See [Projects and hooks](PROJECTS.md) for
the event types, commands and agent tools.

### Usage and extensions

Kea runs Wasm components in Wasmtime. Each implements the same
[WIT reducer](extensions/wit/kea.wit). Press `,` then `5` for Extensions.
Use `Space` to toggle a built-in across rooms. Kea saves these settings
in `~/.config/kea/extensions.json`.

To try your own component, copy it to `~/.config/kea/extensions/` and
press `r` in Extensions to reload. Open `counter.wasm` with `:ext counter`.
Disk components can show interactive panels and receive room context.
Only an explicit `local_sockets` grant lets a component request HTTP calls
to a local Unix socket. See the [extension guide](extensions/README.md)
for configuration and Rust and Python examples.

Usage and Compaction start enabled. Compaction can suggest an earlier
checkpoint when you set a room cap. Press `u` to view local usage history
and remaining quota. Opening Usage or refreshing it can contact providers
through the Codex and Antigravity CLIs. For Claude Code, `kea claude-statusline`
can cache quota readings in `~/.cache/kea/claude-quota.json`.

### Voice

Voice is optional. Press `,` then `5` and `v` to check the local recognizer
and `pw-record`. Press `i` to review setup or `Space` to enable dictation.
Back in a room, `v` starts recording. `Tab` stops for review and `Esc` cancels.
Press `n` to save a room note without changing your draft.
**With an empty draft, `Space` or `Enter` stops and sends the transcript.**

## Key reference

These keys apply while reading a room. See [all shortcuts](book/src/shortcuts.md)
for the keys in each panel.

| Key | Action |
| --- | --- |
| `c` / `Tab` | Browse channels / return to the previous room |
| `i` / `?` | Write a draft / open Quick Ask |
| `j` / `k` / `t` | Next message / previous message / follow latest |
| `/` / `o` | Search messages / open File Peek |
| `a` / `A` | Focus agents / toggle activity display |
| `b` / `n` / `N` | Board / Notes / handoff queue |
| `;` / `:` | Room REPL / commands |
| `f` / `,` | Projects / settings |
| `u` / `v` | Usage / Voice when enabled |
| `q` | Quit, with confirmation for unsent chat drafts |

## Development

Run `./extensions/build.sh` after changing the WIT contract, bundled guests
or Rust runtime. Rebuild Kea to link the updated library and bundled guests.

```sh
blood check
blood test
(cd extensions/runtime && cargo test --locked --all-features)
```

Edit the guide in [book/src/](book/src/). Use Python 3.9+ to regenerate
`src/book/pages.blood` and check that it matches the chapters:

```sh
python3 scripts/gen-book.py
python3 scripts/gen-book.py --check
```

For an optional HTML copy, run `mdbook build book` with [mdBook](https://rust-lang.github.io/mdBook/).

## License

[MIT](LICENSE). Copyright (c) 2026 Kit Freddura.
