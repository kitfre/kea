# Blood Kea extensions

[Usage](usage/usage.blood) is built into the client and enabled by default. The native Config → 5 Extensions tab remains usable even if the guest fails. The app and this workspace share `sdk/` and `bridge/`. The build script compiles the guest first, then embeds `usage.wasm` in the Rust static library and builds an independent counter demo. Rebuild the client from the repository root after running the script.

Usage owns page selection, time window, metric, grouping and panel layout. It returns a bounded [dashboard](sdk/dashboard.blood) with symbolic panel requests. The host resolves those requests locally; no quota readings, logs, model names, room IDs or history aggregates cross into Wasm. Refresh is permitted only on open or explicit refresh, and navigation only on activation of the selected session. A resize cannot issue an effect. The native host runs fixed [quota checks](../README.md#usage-and-extensions) in parallel with the history scan and drops late results after disable or reload. The guest cannot select an executable, provider, command argument or network address.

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

## Boundary

- [Protocol](sdk/protocol.blood): `kea_v2` names the positional `bind.Pack` schema. One `Request` in, one `Reply` out; no trailing bytes. Change the export for incompatible wire changes. The state is opaque to the host and lives only for the plugin handle's lifetime.
- [Runtime](runtime/src/lib.rs): Wasmi validates the module and export signatures once. No imports, including WASI. Each call starts a fresh store with fuel enabled before instantiation. The bridge runs optional `__wasm_call_ctors`, allocates scratch with `blood_alloc`, then calls `kea_v2(request_ptr, len, output_ptr, capacity) -> i32`. All arguments are wasm32 integers. The guest returns the reply length; a negative or oversized length fails the call. Closing the linear Blood handle releases the compiled module.
- Limits: 1 MiB module, 8 MiB guest linear memory, one table of up to 4,096 entries, 1,000,000 fuel per call, 4 KiB per direction, 2 KiB state, 256 UTF-8 bytes per label with C0/C1 controls and DEL rejected. Initial memory/table limits apply at instantiation, not load.

This is an in-process prototype, not an installer or a guarantee that arbitrary third-party code is safe. Fuel doesn't bound compilation or total host resource use. Only try modules you control. There is no third-party discovery or installation. The browser reloads the embedded module, not code from disk. Only enablement is persisted; runtime state is not.
