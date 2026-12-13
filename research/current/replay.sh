#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab=$root/research/current
case ${FIBER_COMPILER:-current} in
    current) pin=$(cat "$lab/compiler.rev") ;;
    control) pin=$(cat "$lab/control-compiler.rev") ;;
    *) echo 'FIBER_COMPILER must be current or control' >&2; exit 2 ;;
esac
base=$(cat "$lab/translation.rev")
git cat-file -e "$base^{commit}" || { echo 'Use a full Git clone.' >&2; exit 1; }
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4
./scripts/reference.sh
work=$(mktemp -d "$root/target/current.XXXXXXXX")
echo "Working directory $work"
export CARGO_TARGET_DIR="$work/host"
export SDK_CLI="$CARGO_TARGET_DIR/debug/examples/cellc"

extract() {
    local name=$1 dest=$2 remote=$3 rev=$4 checkout=$5
    if [[ -z $checkout ]]; then
        checkout="$work/$name.git"
        git init -q --bare "$checkout"
        git -C "$checkout" fetch --depth=1 --no-tags "$remote" "$rev"
    fi
    mkdir -p "$dest"
    git -C "$checkout" archive "$rev" | tar -xf - -C "$dest"
}
dir="$work/mapped"
extract compiler "$dir/.deps/cellscript" https://github.com/CellScript-Labs/CellScript.git "$pin" "${CELLSCRIPT_REPO:-}"
extract sdk "$dir/target/mixed-deps/ckb-sdk-rust" https://github.com/nervosnetwork/ckb-sdk-rust.git \
    "$(cat research/mixed-bundle/sdk.rev)" "${CKB_SDK_REPO:-}"
ln -s ../../.deps/cellscript "$dir/target/mixed-deps/cellscript"
ln -s "$root/.deps/fiber" "$dir/.deps/fiber"
mkdir -p "$work/control"
ln -s "$dir/.deps" "$work/control/.deps"
for path in "$work/control" "$dir"; do
    git archive "$base" | tar -xf - -C "$path"
    mkdir -p "$path/target"
    cp target/{upstream,commitment-reference}.elf "$path/target/"
    printf '%s\n' "$pin" >"$path/compiler.rev"
done
pairs() {
    cargo run --locked
    cargo test --locked --test replay compare_ -- --test-threads=1 | tee target/paired.log
    grep -Fq 'test result: ok. 2 passed;' target/paired.log
}
(
    cd "$work/control"
    patch --batch --fuzz=0 -p1 <research/failure-abi/control.patch
    patch --batch --fuzz=0 -p1 <research/function-frames/trace.patch
    cp research/function-frames/candidate/{funding,commitments}.json docs/
    pairs
    cargo clean --locked -p cellscript-fiber
)
cd "$dir"
for file in research/failure-abi/{harness,node}.patch research/function-frames/trace.patch "$lab/node.patch"; do
    patch --batch --fuzz=0 -p1 <"$file"
done
mkdir -p docs/failure-abi node/src/receipts
cp "$lab/trace.rs" node/src/receipts/
cp -R research/failure-abi/source/. .
cp research/failure-abi/report.json docs/failure-abi/
cp "$lab"/{funding,commitments}.json docs/failure-abi/
pairs
./scripts/upstream.sh native
sdk=research/mixed-bundle
cargo build --locked --manifest-path "$sdk/Cargo.toml" --bins --examples
review() {
    cp "$1/signed.json" docs/
    cp "$1/signed.json" research/failure-abi/
    cargo test --locked --manifest-path node/Cargo.toml -- --test-threads=1 | tee target/receipts.log
    grep -Fq 'test result: ok. 3 passed;' target/receipts.log
    "$CARGO_TARGET_DIR/debug/fiber-mixed-bundle"
    cp target/mixed-review/evidence.json "$sdk/"
    node "$sdk/check.mjs"
    node "$lab/compare.mjs"
}
review "$lab"
cmp "$lab/evidence.json" target/mixed-review/evidence.json
cmp "$lab/signed-groups.json" target/signed-groups.json
if [[ ${1:-} == --fresh ]]; then
    (cd "$root" && ./scripts/prepare.sh --node)
    ln -s "$root/.deps/ckb" .deps/ckb
    export CKB_BIN="${CKB_BIN:?supply a local executable matching node/ckb.rev}"
    RUN_DIR=$(mktemp -d "$dir/target/devnet.XXXXXXXX")
    export RUN_DIR
    cargo run --manifest-path node/Cargo.toml --locked
    review "$RUN_DIR"
    cp target/{signed-groups,mixed-review/evidence}.json "$RUN_DIR/"
    echo "Fresh signed execution and SDK evidence in $RUN_DIR"
fi
