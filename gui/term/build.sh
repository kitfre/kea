#!/bin/sh
set -eu
cd "$(dirname "$0")"

cargo build --manifest-path rust/Cargo.toml --target-dir rust/target --locked --release

# Blood resolves native library directories inside the importing package.
mkdir -p lib
cp rust/target/release/libkea_term.a lib/
