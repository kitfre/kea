#!/bin/sh
set -eu
cd "$(dirname "$0")"

blood build usage --release --target wasm32-unknown-unknown --emit cdylib -o usage.wasm
blood build voice --release --target wasm32-unknown-unknown --emit cdylib -o voice.wasm
blood build compaction --release --target wasm32-unknown-unknown --emit cdylib -o compaction.wasm
cargo build --manifest-path runtime/Cargo.toml --target-dir runtime/target --locked --release --features bundled-guests

# Blood resolves native library directories inside the importing package.
mkdir -p bridge/lib
cp runtime/target/release/libkea_wasm.a bridge/lib/

blood build counter --release --target wasm32-unknown-unknown --emit cdylib -o counter.wasm
blood build kea_demo.main --release -o demo
