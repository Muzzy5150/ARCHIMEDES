#!/bin/sh
set -eu
# The stable alias is usable offline if it points at the recorded compiler.
expected=$(cat "$(dirname "$0")/release-rustc.txt")
actual=$(rustc -V)
if [ "$actual" != "$expected" ]; then
    echo "Release build requires $expected. Found $actual." >&2
    exit 1
fi
export CARGO_INCREMENTAL=0
export MACOSX_DEPLOYMENT_TARGET=12.0
export RUSTFLAGS="--remap-path-prefix=$(pwd)=/archimedes --remap-path-prefix=${CARGO_TARGET_DIR:-$(pwd)/target}=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
cargo build --offline --locked --release --target aarch64-apple-darwin
