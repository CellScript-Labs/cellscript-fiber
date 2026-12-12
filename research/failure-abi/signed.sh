#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/failure-abi"
trial=$(realpath "${1:?supply the trial directory printed by replay.sh}")
if [[ "$trial" != "$root"/target/failure-abi.* ]]; then
    echo 'Expected an isolated candidate trial from this checkout' >&2
    exit 2
fi
if [[ -n "${2:-}" && "$2" != --live ]]; then exit 2; fi
if [[ "${2:-}" == --live ]]; then
    ./scripts/prepare.sh --node
    : "${CKB_BIN:?set CKB_BIN to a local executable at node/ckb.rev}"
    export CKB_BIN=$(realpath "$CKB_BIN")
else
    ./scripts/prepare.sh
fi
# Node tooling has its own original Cargo.lock and compiler tooling pin.
dir=$(mktemp -d "$trial/target/receipts.XXXXXXXX")
git archive "$(cat "$lab/baseline.rev")" | tar -x -C "$dir"
cd "$dir"
export CARGO_TARGET_DIR="$dir/target"
git init --quiet
git apply --unidiff-zero --check "$lab/node.patch"
git apply --unidiff-zero "$lab/node.patch"
ln -s "$root/.deps" .deps
mkdir -p target/artifacts
cp "$trial/target/upstream.elf" "$trial/target/commitment-reference.elf" target/
cp "$trial/target/artifacts/funding.elf" "$trial/target/artifacts/commitment.elf" target/artifacts/
if [[ "${2:-}" == --live ]]; then
    export RUN_DIR="$dir/target"
    cargo run --locked --manifest-path node/Cargo.toml
    cp "$RUN_DIR/signed.json" docs/signed.json
    printf 'Fresh public receipts %s\n' "$RUN_DIR/signed.json"
else
    cp "$lab/signed.json" docs/signed.json
fi
cargo test --locked --manifest-path node/Cargo.toml -- --test-threads=1 | tee target/replay.log
grep -Fq 'test result: ok. 2 passed; 0 failed;' target/replay.log
