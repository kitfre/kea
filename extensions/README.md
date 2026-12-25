# Blood Kea extensions

Three Wasm guests ship with the client. [Usage](usage/usage.blood) and [Compaction](compaction/compaction.blood) are on by default; [Voice](voice/voice.blood) is opt-in. The native Config → 5 Extensions tab remains usable even if the guest fails. The app and this workspace share `sdk/` and `bridge/`. The build script compiles the guests first, then embeds `usage.wasm`, `compaction.wasm` and `voice.wasm` in the Rust static library and builds an independent counter demo. Rebuild the client from the repository root after running the script.

Usage owns page selection, time window, metric, grouping and panel layout. It returns a bounded [dashboard](sdk/dashboard.blood) with symbolic panel requests. The host resolves those requests locally; no quota readings, logs, model names, room IDs or history aggregates cross into Wasm. Refresh is permitted only on open or explicit refresh, and navigation only on activation of the selected session. A resize cannot issue an effect. The native host runs fixed [quota checks](../README.md#usage-and-extensions) in parallel with the history scan and drops late results after disable or reload. The guest cannot select an executable, provider, command argument or network address.

[Compaction](compaction/compaction.blood) receives only a typed numeric `CompactionSample` and an exact/estimated flag, never a session ID or transcript. Its `CompactionPlan` classifies pressure and can vote for earlier rotation. The bridge accepts that effect only from the bundled guest for a matching update, never from a render. It checks the proposed limit, exact reading and threshold crossing. Cards cache plans; painting never sends a rotation request.

The Projects adapter negotiates `rotation_policy_v1` on attach. Cant can then ask once at an eligible turn boundary, not through an agent-callable tool. The host checks the room opt-in, roster and driver, dispatches the fresh measurement, and replies on the same call ID. No vote, late reply or disconnect means native policy. The guest cannot replace the session or choose checkpoint contents.

## Run it

From this directory, on Linux with Blood 0.0.19, `wasm-ld` and a current stable Rust toolchain:

```sh
./build.sh
./demo counter.wasm --bench
blood check && blood lint && BLOOD_NO_VERDICT_CACHE=1 blood test
(cd runtime && cargo test --locked --all-features)
```

The benchmark times module load without file I/O, then averages 10,000 `Next` dispatches including instantiation, state, update, view and validation. The integration tests read `counter.wasm` at runtime, so rebuild it and bypass cached verdicts after guest changes. Iterating on just the guest doesn't need Cargo:

```sh
blood build counter --release --target wasm32-unknown-unknown --emit cdylib -o counter.wasm
```

## Write a guest

[The counter](examples/counter/counter.blood) is the whole example. Define a `@derive(bind.Pack)` state, an `update` that returns the next state and optionally one effect, and a `view` that describes one line of text. Pass the initial state and the two functions to `kea_ext.serve` in one exported adapter. No JSON, pointers or allocator calls in the reducer. The sample declares no Blood capabilities.

The host sends `Opened`, `Next` or `Reset`. A resize calls **only** `view`; the host neither adopts returned state nor allows effects on a render call. At 80 columns the demo prints `Count: 1`; resizing to 8 prints `1`, not `2`. `Reset` requests a notice. [The host](bridge/host.blood) denies notices by default; the demo explicitly grants them. Denying a notice rejects the entire transition, including its state change.

## Setup and dictation

[Voice](voice/voice.blood) uses the [lifecycle protocol](sdk/lifecycle.blood). Its [view](voice/setup.blood) names catalog dependencies, not executable instructions. The adapter grants this exact recipe only to the bundled Voice guest. The reducer manages review, work, listening and stopping. The native UI gates confirmation on a displayed review and a fresh key press. The host also checks the previous stage so a removal cannot replace a confirmed installation.

The [trusted catalog](voice/catalog.rs) pins release URLs, byte lengths, SHA-256 digests and the files to keep. The shared [installer](runtime/src/setup.rs) checks each archive before unpacking, stages selected files under a private directory and publishes without replacement. A new recipe needs host review and a rebuild. Wasm cannot supply a URL, command, path or service unit. The [Voice worker](runtime/src/voice.rs) uses one replaceable progress snapshot, not a queue of audio frames. Drafts, audio and transcript text never go into Wasm. See [Voice setup and controls](../README.md#voice).

The Blood app requests the typed `Voice` service. [Production](../main.blood) provides `Voice.Live`, the only [layer](../voice.blood) that calls the native worker. [Tests](../voice_tests.blood) provide `Voice.Scripted` instead, so they can drive the same keys, Wasm reducer and draft editor with a late transcript or a failed poll, without opening the microphone.

## Boundary

- [Protocol](sdk/protocol.blood): `kea_v3` names the positional `bind.Pack` schema. One `Request` in, one `Reply` out; no trailing bytes. Change the export for incompatible wire changes. The state is opaque to the host and lives only for the plugin handle's lifetime.
- [Runtime](runtime/src/lib.rs): Wasmi validates the module and export signatures once. No imports, including WASI. Each call starts a fresh store with fuel enabled before instantiation. The bridge runs optional `__wasm_call_ctors`, allocates scratch with `blood_alloc`, then calls `kea_v3(request_ptr, len, output_ptr, capacity) -> i32`. All arguments are wasm32 integers. The guest returns the reply length; a negative or oversized length fails the call. Closing the linear Blood handle releases the compiled module.
- Limits: 1 MiB module, 8 MiB guest linear memory, one table of up to 4,096 entries, 1,000,000 fuel per call, 4 KiB per direction, 2 KiB state, 256 UTF-8 bytes per label with C0/C1 controls and DEL rejected. Initial memory/table limits apply at instantiation, not load.

This is an in-process prototype, not a guarantee that arbitrary third-party code is safe. Fuel doesn't bound compilation or total host resource use. Only try modules you control. There is no third-party discovery or installation. The browser reloads the embedded modules, not Wasm from disk. Preferences and explicitly installed artifacts persist; guest state does not.
