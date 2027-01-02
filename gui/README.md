# Kea Native GPU GUI (`kea gui`)

An optional GPU-accelerated native GUI sharing Kea's full workbench core, Cant connection, Wasm extension runtime, Projects/Hooks adapter, Voice capture, markdown/syntax renderer, keyboard shortcuts, and themes — while keeping the `kea` terminal binary completely free of GPU or windowing dependencies for headless and SSH machines.

## Linux build prerequisites

- **Clang 19+** and a **Vulkan driver**
- Development packages for **Wayland**, **XCB**, **xkbcommon**, **FreeType**, **HarfBuzz**, and **Fontconfig**
- **[wgpu-native v29](https://github.com/gfx-rs/wgpu-native/releases)** installed in `/usr/local/include/webgpu` and `/usr/local/lib` **at build time** (see the [Blood `pkg/ui` README](https://github.com/anomalyco/blood/blob/v0.0.30/pkg/ui/README.md))
- Rust toolchain (Cargo) for the embedded PTY terminal helper (`gui/term/`)

Headless tests and the `kea` terminal binary do not require a GPU or `wgpu-native`.

## Build, install, and launch

Install both binaries side by side so `kea gui` finds `kea-gui` automatically:

```sh
# From the repository root:

# 1. Terminal binary (zero GPU dependencies)
./extensions/build.sh
blood build --release -o kea
install -m 0755 ./kea ~/.local/bin/kea

# 2. Companion GPU GUI binary
./gui/term/build.sh
(cd gui && blood build --release -o kea-gui)
install -m 0755 ./gui/kea-gui ~/.local/bin/kea-gui

# Launch
kea gui
kea gui attach garden
```

## Features and controls

All terminal workbench views and shortcuts work natively — Channels (`c`), Rooms, Agent activity/history (`a`), Model picker, Spawn agent, Quick Ask (`?`, with corner drag-resize), File Peek (`o`, overlay or `|` side-by-side split), Slots & Overlays (`w`), Board & Frictions (`b` / `F`), Notes (`n` / `2`), Ledger (`3`), Config / Projects / Hooks / Extensions / Theme (`,` / `f`), Usage (`u`), Room REPL (`;`), Book (`:book`), Command palette (`:`), Checkpoints (`:checkpoint`), Approvals (`p`), Resets, and Wasm extension panels — plus GUI-native capabilities:

- **Smooth scrolling & Jump-to-Live:** Velocity-preserving eased wheel scrolling with a floating Jump-to-Live pill when scrolled up.
- **Direct pointer interaction:** Universal double-click selection, right-click context menus, draggable pane splitters, and code-block copy cards.
- **Rich File Peek & pop-outs:** Visual PNG/SVG image preview in File Peek, plus multi-window pop-outs (`↗`) for File Peek, Slot Diffs, and pinned rooms.
- **Embedded terminal:** Press `` Ctrl+` `` to toggle a live PTY terminal pane inside the GUI.
- **Clipboard:** `Ctrl+C` copies selected text or the active code block.

## Fonts and appearance

By default, `kea-gui` loads `CaskaydiaCove Nerd Font Mono` (falling back to `monospace`). Override the font family with `KEA_GUI_FONT`:

```sh
KEA_GUI_FONT="JetBrains Mono" kea gui
```

- **Font zoom:** `Ctrl++` / `Ctrl+-` / `Ctrl+0` (10pt–24pt).
- **Theme, density, and motion:** Persisted under `,` Config → Theme.

## Testing

GUI logic and layout tests run headlessly without a display or GPU:

```sh
cd gui
blood check
blood test
blood lint
```
