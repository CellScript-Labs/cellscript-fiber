#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide the CellScript Git checkout}")
: "${CELLC:?set CELLC to the absolute path built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
mkdir -p "$repo/target"
dir=$(mktemp -d "$repo/target/executed.XXXXXXXX")
trap 'rm -r -- "$dir"' EXIT
git -C "$repo" archive "$(cat "$lab/fixtures.rev")" node docs/signed.json compiler.rev \
    research/typed-signing research/lock-bindings research/authoring-v16 | tar -x -C "$dir"
cd "$dir"
ln -s "$repo/.deps" .deps
test "$(git -C .deps/cellscript rev-parse HEAD)" = "$(cat compiler.rev)"
cmp "$lab/compiler.rev" research/lock-bindings/compiler.rev
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" tests/support/{cost_trace,cost_measurement,memory_observer}.rs |
    tar -x --strip-components=2 -C node/src
git apply --whitespace=error-all --unidiff-zero "$lab/observer.patch"
mkdir -p node/src/receipts target/artifacts
cp "$lab/executed.rs" node/src/receipts/
cp "$lab/observe.rs" node/src/
cp "${REFERENCE_DIR:-$repo/target}"/{upstream,commitment-reference}.elf target/
for pkg in funding commitment; do
    elf="$dir/target/artifacts/$pkg.elf"
    (cd research/authoring-v16/source && "$CELLC" "$pkg" --entry-lock unlock \
        --target riscv64-elf --target-profile ckb --artifact-assurance independent -o "$elf")
    "$CELLC" verify-artifact "$elf"
done
sha256sum -c research/authoring-v16/signed/programs.sha256
node "$lab/map.mjs"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/executed-cargo"}
cargo test --locked --manifest-path node/Cargo.toml receipts::executed::executed_operations -- --exact | tee target/check.log
grep -Fq 'test result: ok. 1 passed; 0 failed;' target/check.log
for trial in one two; do
    cmp "target/$trial.json" "$lab/$trial.json"
done
