#!/usr/bin/env bash
# Builds the WebAssembly module and puts it, with the licence files, into the npm package folder
# wasm/js/. The copied files are git-ignored; a built .wasm is never committed.
# Usage: wasm/build-npm.sh [extra cargo arguments, for example --offline --locked]
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cargo build "$@" --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
cp "$root/target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm" "$root/wasm/js/viewfactor.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$root/wasm/js/$f"
done
echo "build-npm: wasm/js/viewfactor.wasm, LICENSE-MIT, LICENSE-APACHE and NOTICE are in place"
