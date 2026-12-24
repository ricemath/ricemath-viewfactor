#!/usr/bin/env bash
# Debug helper: run the Fortran fpm tests like tools/gate.sh does, with a backtrace.
set -eu
cd "$(dirname "$0")/.."
cargo build --offline --locked --release --manifest-path capi/Cargo.toml 2>&1 | tail -2
tmp=$(mktemp -d)
cp -r fortran/fpm.toml fortran/src fortran/test fortran/example "$tmp/"
lib="$PWD/target/release"
export LD_LIBRARY_PATH="$lib"
export RICEMATH_FIXTURES="$PWD/tests/fixtures"
export RICEMATH_UNCERTAIN_REFERENCE="$PWD/tests/data/uncertain_reference.tsv"
timeout 280 fpm test -C "$tmp" --flag "-g -fbacktrace -Wall -Wextra -Wno-compare-reals -Wno-unused-dummy-argument" \
  --c-flag "-I$PWD/capi/include" --link-flag "-L$lib" 2>&1 | grep -v '^\[' | head -60
