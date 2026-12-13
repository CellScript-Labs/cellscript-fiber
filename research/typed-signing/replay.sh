#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
: "${CELLC:?set the absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
case "${1:-}" in
    '') ;;
    --fresh) : "${CKB_BIN:?set the absolute path of CKB built at node/ckb.rev}" ;;
    *) echo 'usage: replay.sh [--fresh]' >&2; exit 2 ;;
esac
mkdir -p "$repo/target"
work=$(mktemp -d "$repo/target/typed.XXXXXXXX")
trap 'rm -r -- "$work"' EXIT
git -C "$repo" archive "$(cat "$here/fixtures.rev")" node docs/signed.json compiler.rev research/authoring-v16 research/wallet-coverage | tar -xf - -C "$work"
cd "$work"
ln -s "$repo/.deps" .deps
test "$(git -C .deps/cellscript rev-parse HEAD)" = "$(cat compiler.rev)"
test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/wallet-cargo"}
base="$work/research/wallet-coverage"
cat "$base/oracle.rs" >>node/src/receipts.rs
mkdir -p target/artifacts
cp "${REFERENCE_DIR:-$repo/target}"/{upstream,commitment-reference}.elf target/
for pkg in funding commitment; do
    for mode in compiled independent; do
        elf="$work/target/artifacts/$pkg-$mode.elf"
        (cd research/authoring-v16/source && "$CELLC" "$pkg" --entry-lock unlock \
            --target riscv64-elf --target-profile ckb --artifact-assurance "$mode" -o "$elf")
        if [[ "$mode" == independent ]]; then
            cmp "target/artifacts/$pkg-compiled.elf" "$elf"
            "$CELLC" verify-artifact "$elf"
            cp "$elf" "target/artifacts/$pkg.elf"
        fi
        "$CELLC" gen-builder --target typescript --metadata "$elf.meta.json" -o "$work/sdk/$pkg-$mode"
    done
done
sha256sum -c research/authoring-v16/signed/programs.sha256
for trial in one two; do
    if [[ ${1:-} == --fresh ]]; then
        RUN_DIR=$(mktemp -d "$repo/target/channel-$trial.XXXXXXXX")
        export RUN_DIR
        echo "Local chain evidence in $RUN_DIR"
        cargo run --locked --manifest-path node/Cargo.toml
    else
        export RUN_DIR="$work/$trial"
        mkdir "$RUN_DIR"
        cp "$here/$trial/signed.json" "$RUN_DIR/"
    fi
    cargo test --locked --manifest-path node/Cargo.toml receipts::export_wallet_checks -- --ignored --exact | tee "$work/result.log"
    grep -Fq 'test result: ok. 1 passed; 0 failed;' "$work/result.log"
    for mode in compiled independent; do
        node --experimental-strip-types "$base/check.mjs" "$RUN_DIR" "$work/sdk" "$mode"
        node --experimental-strip-types "$here/sites.mjs" "$RUN_DIR" "$work/sdk" "$mode" "$base"
    done
    cmp "$RUN_DIR"/{compiled,independent}.json
    cmp "$RUN_DIR"/sites-{compiled,independent}.json
    if [[ ${1:-} != --fresh ]]; then
        cmp "$RUN_DIR/sites-compiled.json" "$here/$trial/sites.json"
        cmp "$RUN_DIR/oracle.json" "$here/$trial/oracle.json"
        cmp "$RUN_DIR/compiled.json" "$here/$trial/coverage.json"
    fi
done
