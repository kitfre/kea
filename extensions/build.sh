#!/bin/sh
set -eu
cd "$(dirname "$0")"

cargo build --manifest-path guests/Cargo.toml --target-dir guests/target --locked --release --target wasm32-unknown-unknown
cargo run --manifest-path guests/Cargo.toml --target-dir guests/target --locked -p componentize -- usage voice compaction counter
cargo build --manifest-path runtime/Cargo.toml --target-dir runtime/target --locked --release --features bundled-guests

# Blood resolves native library directories inside the importing package.
mkdir -p bridge/lib
cp runtime/target/release/libkea_wasm.a bridge/lib/

blood build kea_demo.main --release -o demo
