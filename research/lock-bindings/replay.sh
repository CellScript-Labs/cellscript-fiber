#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide the CellScript clone}")
sdk=$(realpath "${2:?provide the Rust SDK clone}")
: "${CELLC:?provide the absolute path of cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
mkdir -p "$repo/target"
temp=$(mktemp -d "$repo/target/lock-bindings.XXXXXXXX")
trap 'rm -r -- "$temp"' EXIT
git -C "$repo" archive "$(cat "$lab/fixtures.rev")" | tar -x -C "$temp"
cd "$temp"
ln -s "$repo/.deps" .deps
driver=research/mixed-bundle
deps=target/mixed-deps
mkdir -p "$deps"/{cellscript,ckb-sdk-rust}
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -x -C "$deps/cellscript"
git -C "$sdk" archive "$(cat "$driver/sdk.rev")" | tar -x -C "$deps/ckb-sdk-rust"
cp -R research/authoring-v16/source/. research/failure-abi/source/
cp "$lab/binding.rs" "$driver/src/"
git apply --whitespace=error-all --unidiff-zero "$lab/driver.patch"
export SDK_CLI="$CELLC" CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/bound-lock-cargo"}
for id in one two;do
    export TRIAL="$temp/research/typed-signing/$id"
    export ARCHIVE="$lab/$id.json"
    cp "$TRIAL/signed.json" research/failure-abi/
    cargo run --locked --manifest-path "$driver/Cargo.toml"
    mv target/mixed-review "$temp/$id"
    node "$lab/compare.mjs" "$temp/$id/evidence.json" "$ARCHIVE"
done
