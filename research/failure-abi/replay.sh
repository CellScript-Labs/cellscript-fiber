#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/failure-abi"
compiler=$(realpath "${1:?supply a local CellScript compiler checkout}")
test -f "$compiler/crates/cellscript-artifact-checker/Cargo.toml"
(cd "$lab" && sha256sum --check SHA256SUMS)
if [[ "${2:-}" != --control && "${2:-}" != --candidate && -n "${2:-}" ]]; then
    echo 'Choose --control or --candidate' >&2
    exit 2
fi
base=$(cat "$lab/baseline.rev")
git cat-file -e "$base^{commit}"
if [[ ! -f target/upstream.elf || ! -f target/commitment-reference.elf ]]; then
    ./scripts/reference.sh
fi
test "$(git -C .deps/fiber rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C .deps/fiber status --porcelain)"
printf 'Compiler %s, baseline %s\n' "$(git -C "$compiler" rev-parse HEAD)" "$base"
mkdir -p target
trial=$(mktemp -d "$root/target/failure-abi.XXXXXXXX")
printf 'Trial %s\n' "$trial"
git archive "$base" | tar -x -C "$trial"
cd "$trial"
# Archive timestamps can make Cargo reuse a binary from a different trial.
export CARGO_TARGET_DIR="$trial/target"
git init --quiet
if [[ "${2:-}" == --control ]]; then
    patch="$lab/control.patch"
else
    patch="$lab/harness.patch"
fi
git apply --unidiff-zero --check "$patch"
git apply --unidiff-zero "$patch"
mkdir -p .deps target docs/failure-abi
ln -s "$compiler" .deps/cellscript
ln -s "$root/.deps/fiber" .deps/fiber
cp "$root/target/upstream.elf" "$root/target/commitment-reference.elf" target/
if [[ "${2:-}" == --control ]]; then
    cp "$lab"/control/*.json docs/
    cargo run --locked
    cargo test --locked --test replay -- --test-threads=1 --skip selected_predicate_in_ckb_vm
    for report in funding commitments; do
        cmp "target/$report.json" "$lab/control/$report.json"
    done
    exit 0
fi
cp -R "$lab/source/." .
cp "$lab"/candidate/*.json "$lab/report.json" docs/failure-abi/
cargo run --locked
cargo test --locked --test replay -- --test-threads=1 --skip selected_predicate_in_ckb_vm
for report in funding commitments; do
    cmp "target/$report.json" "$lab/candidate/$report.json"
done
./scripts/upstream.sh native

cd "$root"
"$lab/signed.sh" "$trial"
