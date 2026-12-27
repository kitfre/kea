# Python counter

From `extensions/examples/counter-py/`, with `uv` installed:

```sh
uvx componentize-py==0.26.0 -d ../../wit -w extension componentize counter -o /tmp/counter-py.wasm
../../demo /tmp/counter-py.wasm
```

Build `demo` first with `./extensions/build.sh` from the repository root. The Python bindings are generated from `extensions/wit/kea.wit` during componentization. The counter keeps its little-endian count in the host-provided state, not a Python global.

To check both the counter and the empty WASI environment:

```sh
cd ../../runtime
KEA_PY_COUNTER=/tmp/counter-py.wasm cargo test --release --locked python_ -- --ignored
```
