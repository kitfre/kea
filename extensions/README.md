# Kea extensions

A Kea extension is a WebAssembly component. The [WIT contract](wit/kea.wit) defines the `reducer` interface in package `kea:extension@0.1.0`. The `extension` world exports that interface and declares no imports. The [Rust counter](guests/counter/src/lib.rs) and [Python counter](examples/counter-py/counter.py) implement the same `handle` function.

## Run the counter

From this directory on Linux, with Blood 0.0.30 (Clang 18+ on arm64) and a current stable Rust toolchain with Cargo:

```sh
rustup target add wasm32-unknown-unknown
./build.sh
./demo counter.wasm
```

The build script compiles the Rust guests, wraps each core module in a component and checks that it has no imports. It embeds Usage, Compaction and Voice in the native library and builds the standalone demo. Rebuild Kea from the repository root after changing a built-in. The counter runs from disk.

The demo opens at `Count: 0`. `Next` gives `Count: 1`. A resize to eight columns shows `1`. `Reset` gives `Count: 0` and the notice `Counter reset`. Try the same sequence with Python and [uv](https://docs.astral.sh/uv/):

```sh
cd examples/counter-py
uvx componentize-py==0.26.0 -d ../../wit -w extension \
  componentize counter -o counter-py.wasm
../../demo counter-py.wasm
cd ../..
```

## Open it in Kea

Copy the finished component, not the intermediate module under `guests/target/`:

```sh
mkdir -p ~/.config/kea/extensions
cp -i counter.wasm ~/.config/kea/extensions/
```

If `XDG_CONFIG_HOME` is an absolute path, use `$XDG_CONFIG_HOME/kea/extensions/` instead. Kea lists regular `*.wasm` files directly in this directory. Use ASCII letters, digits, `-` or `_` in the name. Symlinks are skipped.

In a room press `,` then `5` for Extensions. Press `r` to rescan, select `counter` with `j` or `k` and press `Enter`. Or run `:ext counter` in Read mode. Use `n` for Next, `r` for Reset and `Esc` to close. To run the Python version, copy `examples/counter-py/counter-py.wasm` to the same directory, rescan and run `:ext counter-py`.

### One-key shortcuts

To open `demo-panel.wasm` with `B` from a room or Home, add `shortcuts` to `extensions.json` beside the `extensions/` directory. Keep your existing settings. For example:

```json
{
  "usage": true,
  "shortcuts": { "demo-panel": "B" }
}
```

Press `r` in Extensions to reload. Look for `[key: B]` beside the installed component. Use one distinct ASCII letter per extension. Case matters. Kea rejects the settings file if a key is duplicated or already used in a room or at Home (`abcdfghijklnopqrtuvwxy` and `AFGNP`). The file limit is 4096 bytes, including the final newline.

## Write a reducer

Generate bindings from `wit/kea.wit` for the `extension` world. Rust uses `wit-bindgen` and Python uses `componentize-py`. Other languages with Component Model tooling, including JavaScript, TypeScript, Go and C, can target the same interface.

```wit
record request { state: option<list<u8>>, hook: hook, viewport: viewport }
record reply { state: list<u8>, view: view, effect: effect }
handle: func(req: request) -> result<reply, string>;
```

- **State** starts absent. Both counters return eight little-endian bytes. Keep the state you need between calls in the reply rather than a guest global.
- **Update** receives an event. The compact runner uses `n` for `next` and `r` for `reset`. Return the new state, a view and one effect (`none` if there's nothing to request).
- **Render** receives the current state and viewport. Return the view with effect `none`. Kea ignores any returned state and refuses effects on render.

The [Blood bridge](bridge/host.blood) checks the complete reply against the hook and the host's `Grants` before saving the next state. Disk extensions can display `view.text` or `view.panel` and request notices by default. Leave `dashboard` and `setup` absent. If Kea denies the effect, it also discards the state change and the runner shows an error.

## Interactive panels

Rebuild disk components against the current WIT. Kea sends `opened`, then `context` with the active channel ID, optional channel name and attached workspace paths in order (no ID, name or paths at Home). A disk component receives this context even without a socket grant. The standalone demo only exercises the compact text view.

Return `view.panel` with a title, subtitle, up to 256 lines, a footer, `can-back` and `full-page`. Each `panel-line` has `text` (up to 512 UTF-8 bytes, no control characters) and a `tone`: `normal`, `dim`, `accent`, `ok`, `warn`, `err` or `selected`. Kea applies the current theme and highlights the entire selected row. A notice temporarily replaces the footer.

Set `full-page` to true for a page instead of a centered panel. Return no panel for the compact text view. `opened` initially offers the full terminal width and reserves three rows for the title, subtitle and footer. Return your chosen layout on `opened` so `context` receives its body dimensions. Kea clips to the viewport; keep your scroll offset in state.

Panel updates receive `key` with a printable ASCII character or `enter`, `tab`, `backspace`, `up`, `down`, `left`, `right`, `home`, `end`, `pageup` or `pagedown`. The `shift` flag is also true for uppercase letters. `Esc` sends `escape` only when `can-back` is true; otherwise it closes the panel. `Ctrl+C` always closes it.

## Local HTTP (opt-in)

To grant `demo-panel.wasm` access to one socket, add `local_sockets` to `extensions.json` beside the `extensions/` directory. Keep your existing preferences. For example:

```json
{
  "usage": true,
  "local_sockets": { "demo-panel": "/run/demo/demo.sock" }
}
```

Use an absolute path with no `..` segments. Kea rejects symlinks at the socket and marks the extension `[local-rpc]` in Config. Press `r` there after editing. Remove the entry and reload to revoke access. Only grant trusted components and sockets in trusted directories: the grant follows the file stem across replacements and allows **any GET or POST path** on that socket, including on open. Requests already sent can still take effect after closing the panel.

On update, return `local-rpc` with one to four calls. Each has an integer `id`, a method, a path starting with `/` (1–256 visible ASCII bytes), an optional JSON body (up to 64 KiB, default `{}` for POST) and an optional POST idempotency key (1–128 visible ASCII bytes). Kea allows eight outstanding calls. Replies can arrive out of order; match them by `id`. Each `local-rpc` event reports `ok` (2xx), HTTP status and a UTF-8 body clipped to 128 KiB. Status zero means no usable response; `offline` indicates an unavailable socket. Use HTTP/1.1 with `Content-Length`. The response timeout is five seconds.

## Guest policy (opt-in)

In Extensions, select a trusted disk component and press `g`. The `[guest policy]` marker moves to that component. Press `g` on it again to switch off. The selection defaults to off and is saved by file stem in `extensions.json` across rooms and restarts. Replacing the file under that name also replaces the policy on reload. Rebuild older components against the current WIT before loading them.

The local Projects adapter negotiates `guest_policy_v1` on attach. When a new session has no explicit guest and the driver supports multiple available guests, Cant can ask the owning Kea window for a vote. This applies even outside the displayed room. Cant skips private rooms for this adapter. If the policy is off, loading or unavailable, Kea replies `{"guest":null}` without waiting for a load. An abstention, fault, timeout or disconnect leaves the choice to Cant.

The `guest-policy` update contains only a fresh random seed, a peer flag and at most 16 offered guest IDs (1–48 ASCII letters, digits, `-` or `_`). The component receives no channel ID, driver or session contents. Reply with a `guest-policy` vote naming one ID exactly, or `none` in the vote's `guest` field to abstain. A vote on render or any other event, an unavailable ID or a missing grant invalidates the entire update.

The disk Rust counter shows a minimal handler: it counts calls and votes for the first offered guest. The armed component stays loaded, so `:ext counter` shows the same state. Reloading, switching policy, disarming or quitting drops that state. No policy is bundled.

## Sandbox

The [Wasmtime host](runtime/src/lib.rs) keeps an instance warm between calls. After a trap it starts a new instance on the next call. Closing the handle releases the instance and its saved state.

- Component file: up to 64 MiB. Instantiation and each call get separate budgets of 100 million units of fuel.
- One linear memory: up to 8 MiB for import-free components, including all three built-ins. Runtimes such as Python and JavaScript can import WASI Preview 2 and get up to 128 MiB. Kea provides an empty WASI context with no host files, network access or inherited environment variables. Other imports fail to link.
- [Bridge messages](runtime/src/wire.rs): 256 KiB per direction after encoding, including state and JSON escaping. State: up to 64 KiB before encoding. Text, panel labels and notices: at most 256 UTF-8 bytes each. Panel rows: at most 512 bytes each. C0/C1 controls and DEL are rejected in display strings.

Only run components you trust. Wasmtime runs in Kea's process. Fuel limits Wasm execution, not compilation time, blocking host calls or total host resources.

## Built-ins

Usage and Compaction start enabled. Voice is opt-in. In Extensions, `Space` toggles a built-in across rooms. The native settings panel remains available if a component fails.

[Usage](guests/usage/src/lib.rs) owns page selection, time window, metric, grouping and panel layout. It returns a bounded [dashboard](sdk/dashboard.blood) with symbolic panel requests. The host resolves those requests locally; no quota readings, logs, model names, room IDs or history aggregates cross into Wasm. Refresh is permitted only on open or explicit refresh, and navigation only on activation of the selected session. A resize cannot issue an effect. The native host runs fixed [quota checks](../README.md#usage-and-extensions) in parallel with the history scan and drops late results after disable or reload. The guest cannot select an executable, provider, command argument or network address.

In Usage Overview, `g` cycles Harness, Model, Language and Channel. `m` cycles tokens, turns and cost; `t` changes the window. Harness and Model use harness logs plus Cant's `llm-usage` only. Language and Channel use attributed records from `session-usage` and `llm-usage` only, so a session and its Pi log never contribute to the same total. Cant roots resolve under `$CANT_DATA_DIR`, `$XDG_DATA_HOME/cant` or `~/.local/share/cant`, in that order. Monthly JSONL files must be private (`0600`).

[Compaction](guests/compaction/src/lib.rs) receives only a typed numeric `CompactionSample` and an exact/estimated flag, never a session ID or transcript. Its `CompactionPlan` classifies pressure and can vote for earlier rotation. The bridge accepts that effect only from the bundled guest for a matching update, never from a render. It checks the proposed limit, exact reading and threshold crossing. Cards cache plans; painting never sends a rotation request.

The Projects adapter negotiates `rotation_policy_v1` on attach. Cant can then ask once at an eligible turn boundary, not through an agent-callable tool. The host checks the room opt-in, roster and driver, dispatches the fresh measurement, and replies on the same call ID. No vote, late reply or disconnect means native policy. The guest cannot replace the session or choose checkpoint contents.

## Setup and dictation

[Voice](guests/voice/src/lib.rs) uses the [lifecycle protocol](sdk/lifecycle.blood). Its view names catalog dependencies, not executable instructions. The adapter grants this exact recipe only to the bundled Voice guest. The reducer manages review, work, listening and stopping. The native UI gates confirmation on a displayed review and a fresh key press. The host also checks the previous stage so a removal cannot replace a confirmed installation.

The [trusted catalog](runtime/src/voice/catalog.rs) pins release URLs, byte lengths, SHA-256 digests and the files to keep. The shared [installer](runtime/src/setup.rs) checks each archive before unpacking, stages selected files under a private directory and publishes without replacement. A new recipe needs host review and a rebuild. Wasm cannot supply a URL, command, path or service unit. The [Voice worker](runtime/src/voice.rs) uses one replaceable progress snapshot, not a queue of audio frames. Drafts, audio and transcript text never go into Wasm. See [Voice setup and controls](../README.md#voice).

The Blood app requests the typed `Voice` service. [Production](../src/main.blood) provides `Voice.Live`, the only [layer](../src/voice.blood) that calls the native worker. [Tests](../src/voice_tests.blood) provide `Voice.Scripted` instead, so they can drive the same keys, Wasm reducer and draft editor with a late transcript or a failed poll, without opening the microphone.

## Check changes

From `extensions/`, rebuild first so tests see current components. The benchmark reports load time without file I/O, then the mean of 10,000 warm `Next` calls.

```sh
./build.sh
./demo counter.wasm --bench
blood check && blood lint && BLOOD_NO_VERDICT_CACHE=1 blood test
(cd runtime && cargo test --locked --all-features)
```

See the [Python example](examples/counter-py/README.md) for the optional counter and WASI isolation tests.
