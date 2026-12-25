#!/bin/sh
# Builds the live examples into <directory>/demo, for `incular-registry build`
# and `serve --extras`: demo/build.sh <directory>
set -eu

out=${1:?"usage: demo/build.sh <directory>"}
mkdir -p "$out"
out=$(cd "$out" && pwd)
cd "$(dirname "$0")/.."

# The tool has to have the version of the crate.
version=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
tools=target/tools
if [ "$("$tools/bin/wasm-bindgen" --version 2>/dev/null)" != "wasm-bindgen $version" ]; then
    # Not for the browser, whatever the flags of this build are.
    RUSTFLAGS='' cargo install wasm-bindgen-cli --version "$version" --locked --root "$tools"
fi

cargo build --package incular-registry-demo --profile web --target wasm32-unknown-unknown --locked
"$tools/bin/wasm-bindgen" --target web --no-typescript \
    --remove-name-section --remove-producers-section \
    --out-name demo --out-dir "$out/demo" \
    target/wasm32-unknown-unknown/web/incular_registry_demo.wasm
