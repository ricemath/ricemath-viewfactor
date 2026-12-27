#!/usr/bin/env bash
# Installs the tools and Rust targets the gate requires. Downloads stay here.
set -euo pipefail
_src=${BASH_SOURCE[0]}
cd "${_src%/*}/../.."
export DEBIAN_FRONTEND=noninteractive

sudo apt-get update
sudo apt-get install -y \
  build-essential \
  clang-tidy \
  cppcheck \
  dotnet-sdk-10.0 \
  gcc-mingw-w64-x86-64 \
  libffi-platypus-perl \
  octave-dev \
  openjdk-22-jdk-headless \
  libperl-critic-perl \
  libtest2-suite-perl \
  octave \
  perltidy \
  wine \
  wine64

rustup target add \
  thumbv7em-none-eabihf \
  wasm32-unknown-unknown \
  x86_64-pc-windows-gnu

sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 \
  pytest==9.2.0 \
  miss_hit==0.9.44 \
  maturin==1.16.0 \
  pyright==1.1.414
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
