#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
./scripts/zig.sh
cd .deps/fiber
unset CARGO_TARGET_DIR
export RUSTUP_TOOLCHAIN=1.85.1
(cd deps && sha256sum -c checksums.txt)
mkdir -p build/release "$root/target"
llvm="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin"
for program in funding-lock commitment-lock; do
  make -C "contracts/$program" TOP="$PWD" MODE=release BUILD_DIR=build/release CLANG="$root/scripts/riscv-clang" AR="$llvm/llvm-ar" OBJCOPY="$llvm/llvm-objcopy" CARGO_ARGS=--locked \
  CUSTOM_RUSTFLAGS="-C debug-assertions --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" build
done
cp build/release/funding-lock "$root/target/upstream.elf"
cp build/release/commitment-lock "$root/target/commitment-reference.elf"
sha256sum "$root/target/upstream.elf" "$root/target/commitment-reference.elf"
TOP="$PWD" MODE=release cargo test --locked -p tests --lib -- --test-threads=1 | tee "$root/target/original.log"
grep -Fq 'test result: ok. 19 passed; 0 failed;' "$root/target/original.log"
