#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/reference.sh
cargo run --locked
cargo test --locked --tests -- --test-threads=1 | tee target/comparison.log
grep -Fq 'test result: ok. 3 passed; 0 failed;' target/comparison.log

# Numeric compatibility probe only. The native suite has documented exit mismatches.
./scripts/upstream.sh diagnostic
cargo test --manifest-path node/Cargo.toml --locked -- --test-threads=1 | tee target/receipt-tests.log
grep -Fq 'test result: ok. 2 passed; 0 failed; 1 ignored;' target/receipt-tests.log
