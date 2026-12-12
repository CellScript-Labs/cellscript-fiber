#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
cd .deps/fiber
unset CARGO_TARGET_DIR
export RUSTUP_TOOLCHAIN=1.85.1
(cd deps && sha256sum -c checksums.txt)
mkdir -p build/release "$root/target"
make -C contracts/funding-lock TOP="$PWD" MODE=release BUILD_DIR=build/release CARGO_ARGS=--locked \
  CUSTOM_RUSTFLAGS="-C debug-assertions --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" build
cp build/release/funding-lock "$root/target/upstream.elf"
sha256sum "$root/target/upstream.elf"
TOP="$PWD" MODE=release cargo test --locked -p tests --lib test_funding_lock
