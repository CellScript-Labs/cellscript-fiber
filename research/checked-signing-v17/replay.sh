#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide a CellScript checkout}")
sdk=$(realpath "${2:?provide a ckb-sdk-rust checkout}")
test "$#" = 2
(cd "$lab" && sha256sum -c receipts.sha256)
cache=$(realpath -m "${CHANNEL_CACHE:-$repo/target/checked-signing-v17}")
mkdir -p "$cache"
work=$(mktemp -d "$cache/replay.XXXXXXXX")
trap 'rm -r -- "$work"' EXIT
cd "$work"
git -C "$repo" archive "$(cat "$lab/driver.rev")" |tar -xf -
mkdir -p .deps/{cellscript,ckb-sdk-rust} node/src/receipts target/artifacts sdk
for folder in fiber ckb; do
  ln -s "$repo/.deps/$folder" ".deps/$folder"
  [[ -z "$(git -C ".deps/$folder" status --porcelain)" ]]
done
[[ "$(git -C .deps/fiber rev-parse HEAD)" == "$(cat upstream.rev)" ]]
[[ "$(git -C .deps/ckb rev-parse HEAD)" == "$(cat node/ckb.rev)" ]]
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" |tar -xf - -C .deps/cellscript
git -C "$sdk" archive "$(cat research/mixed-bundle/sdk.rev)" |tar -xf - -C .deps/ckb-sdk-rust
cp .deps/cellscript/tests/support/{cost_trace,cost_measurement,memory_observer}.rs node/src/
cp research/executed-operations/observe.rs node/src/
cp research/executed-operations/executed.rs "$lab/observed.rs" node/src/receipts/
cp research/lock-bindings/binding.rs research/mixed-bundle/src/
patch --batch --fuzz=0 -p1 <"$lab/replay.patch"
cat research/wallet-coverage/oracle.rs >>node/src/receipts.rs
cp "$repo"/target/{upstream,commitment-reference}.elf target/
export CARGO_TARGET_DIR=${CHANNEL_BUILD_TARGET:-"$cache/build"}
export SDK_CLI="$CARGO_TARGET_DIR/debug/cellc"
cargo build --locked --manifest-path .deps/cellscript/Cargo.toml -p cellscript --bin cellc
cargo build --locked --manifest-path research/mixed-bundle/Cargo.toml
bundle="$CARGO_TARGET_DIR/debug/fiber-mixed-bundle"

for pkg in commitment funding; do
  elf="target/artifacts/$pkg.elf"
  for mode in compiled independent; do
    output="target/artifacts/$pkg-$mode.elf"
    "$SDK_CLI" "./$pkg" --entry-lock unlock --target riscv64-elf --target-profile ckb \
      --artifact-assurance "$mode" -o "$output"
    "$SDK_CLI" verify-artifact "$output" --expect-target-profile ckb --deny-fail-closed \
      --verify-sources --artifact-assurance "$mode"
    "$SDK_CLI" gen-builder --target typescript --metadata "$output.meta.json" -o "$work/sdk/$pkg-$mode"
  done
  cmp "target/artifacts/$pkg-compiled.elf" "target/artifacts/$pkg-independent.elf"
  for ext in '' .meta.json .lowering.json .sourcemap.json; do
    cp "target/artifacts/$pkg-independent.elf$ext" "$elf$ext"
  done
done
sha256sum -c research/checked-v17/programs.sha256
node "$lab/map.mjs"

export CARGO_TARGET_DIR=${CHANNEL_NODE_TARGET:-"$cache/node"}
base="$work/research/wallet-coverage"
for trial in one two; do
  export RUN_DIR="$work/research/typed-signing/$trial"
  export TRIAL="$RUN_DIR" ARCHIVE="$lab/$trial-bindings.json"
  if [[ $trial == one ]]; then
    cp "$lab/signed.json" "$RUN_DIR/"
  else
    cp research/checked-v17/receipts/signed.json "$RUN_DIR/"
  fi
  cargo test --locked --manifest-path node/Cargo.toml receipts::export_wallet_checks \
    -- --ignored --exact |tee "$RUN_DIR/check.log"
  grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/check.log"
  for mode in compiled independent; do
    node "$base/check.mjs" "$RUN_DIR" "$work/sdk" "$mode"
    node research/typed-signing/sites.mjs "$RUN_DIR" "$work/sdk" "$mode" "$base"
  done
  cmp "$RUN_DIR"/{compiled,independent}.json
  cmp "$RUN_DIR"/sites-{compiled,independent}.json
  cp "$RUN_DIR/compiled.json" "$RUN_DIR/coverage.json"
  cp "$RUN_DIR/sites-compiled.json" "$RUN_DIR/sites.json"
  cp "$RUN_DIR/signed.json" docs/
  "$bundle"
  node research/lock-bindings/compare.mjs target/mixed-review/evidence.json "$ARCHIVE"
  cp target/mixed-review/evidence.json "research/lock-bindings/$trial.json"
done
cargo test --locked --manifest-path node/Cargo.toml receipts::executed::executed_operations \
  -- --exact |tee target/check.log
grep -Fq 'test result: ok. 1 passed; 0 failed;' target/check.log
for trial in one two; do cmp "target/$trial.json" "$lab/$trial-execution.json"; done
echo 'Reproduced wallet messages, verifier exits, machine calls and costs for both deployments.'
