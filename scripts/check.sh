#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/reference.sh
cargo run --locked
cargo test --locked --tests -- --test-threads=1

# Run the unmodified upstream two-party MuSig2 success case with the replacement Lock.
root=$PWD
(
  cd .deps/fiber
  unset CARGO_TARGET_DIR
  mkdir -p build/debug
  cp "$root/target/artifacts/funding.elf" build/debug/funding-lock
  TOP="$PWD" MODE=debug cargo +1.85.1 test --locked -p tests --lib tests::test_funding_lock -- --exact | tee "$root/target/musig.log"
  grep -Fq 'test result: ok. 1 passed;' "$root/target/musig.log"
)
