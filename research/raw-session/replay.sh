#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
FB=$(cd "$lab/../.." && pwd)
ROOT=$(realpath "${1:?provide the CellScript checkout}")
SDK=$(realpath "${2:?provide the Rust SDK checkout}")
: "${CELLC:?provide the absolute path of cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
case "${3:-}" in
    '') [[ $# == 2 ]]; (cd "$lab" && sha256sum -c receipts.sha256) ;;
    --fresh) [[ $# == 3 ]]; : "${CKB_BIN:?provide the pinned CKB binary}" ;;
    *) exit 2 ;;
esac
export SDK_CLI="$CELLC"
target=$(realpath -m "${FIBER_CACHE:-$FB/target}")
mkdir -p "$target"
REFERENCE_DIR=$(realpath "${REFERENCE_DIR:-$target}")
FROOT=$(mktemp -d "$target/raw-session.XXXXXXXX")
trap 'rm -r -- "$FROOT"' EXIT
git -C "$FB" archive "$(cat "$lab/driver.rev")" research/execution-review | tar -x -C "$FROOT"
FL="$FROOT/research/execution-review"
git -C "$FB" archive "$(cat "$FL/controller.rev")" research/signer-preflight | tar -x -C "$FROOT"
previous="$FROOT/research/signer-preflight"
git -C "$FB" archive "$(cat "$previous/fixtures.rev")" node compiler.rev docs/signed.json \
    research/{executed-operations,typed-signing,wallet-coverage,authoring-v16} | tar -x -C "$FROOT"
cd "$FROOT"
ln -s "$FB/.deps" .deps
test "$(git -C .deps/cellscript rev-parse HEAD)" = "$(cat compiler.rev)"
test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
git -C "$ROOT" archive "$(cat "$lab/compiler.rev")" tests/support/{cost_trace,cost_measurement,memory_observer}.rs |tar -x --strip-components=2 -C node/src
kit=research/executed-operations
git apply --whitespace=error-all --unidiff-zero "$kit/observer.patch"
cp "$kit/observe.rs" node/src/
mkdir -p node/src/receipts target/artifacts
cp "$kit/executed.rs" node/src/receipts/
cat research/wallet-coverage/oracle.rs >>node/src/receipts.rs
cp "$REFERENCE_DIR"/{upstream,commitment-reference}.elf target/
for pkg in funding commitment; do
  for mode in compiled independent; do
    elf="$PWD/target/artifacts/$pkg-$mode.elf"
    (cd research/authoring-v16/source && "$CELLC" "$pkg" --entry-lock unlock --target riscv64-elf --target-profile ckb --artifact-assurance "$mode" -o "$elf")
    if [[ "$mode" == independent ]];then
      cmp "target/artifacts/$pkg-compiled.elf" "$elf"
      "$CELLC" verify-artifact "$elf"
      for ext in '' .meta.json .lowering.json;do cp "$elf$ext" "target/artifacts/$pkg.elf$ext";done
    fi
    "$CELLC" gen-builder --target typescript --metadata "$elf.meta.json" -o "$PWD/sdk/$pkg-$mode"
  done
done
sha256sum -c research/authoring-v16/signed/programs.sha256
node "$kit/map.mjs"
cp "$previous/preflight.rs" node/src/receipts/
git apply --whitespace=error-all --unidiff-zero "$previous/driver.patch"
mkdir sdktools
git -C "$ROOT" archive "$(cat "$lab/compiler.rev")" | tar -x -C sdktools
git apply --whitespace=error-all "$FL/observer.patch"
cp "$FL/checked.rs" node/src/receipts/
mkdir ckb-sdk-rust
git -C "$SDK" archive "$(cat "$lab/sdk.rev")" | tar -x -C ckb-sdk-rust
git apply --whitespace=error-all --unidiff-zero "$lab/session.patch"
cp "$lab"/{bundle,session}.rs node/src/receipts/
cp "$lab/node.lock" node/Cargo.lock
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$target/probe-cargo"}
run_case() {
    cargo test --locked --manifest-path node/Cargo.toml "$1" -- --exact --ignored | tee "$FROOT/check.log"
    grep -Fq 'test result: ok. 1 passed;' "$FROOT/check.log"
}
for id in one two; do
    if [[ ${3:-} == --fresh ]]; then
        RUN_DIR=$(mktemp -d "$target/raw-signer-$id.XXXXXXXX")
        export RUN_DIR
        echo "Local trial in $RUN_DIR"
        run_case receipts::preflight::fresh
    else
        export RUN_DIR="$FROOT/$id"
        mkdir "$RUN_DIR"
        cp "$lab/$id"/{signed,before}.json "$RUN_DIR/"
    fi
    run_case receipts::preflight::replay_probes
    run_case receipts::export_wallet_checks
    for mode in compiled independent; do
        node --experimental-strip-types research/wallet-coverage/check.mjs "$RUN_DIR" "$PWD/sdk" "$mode"
        node --experimental-strip-types research/typed-signing/sites.mjs "$RUN_DIR" "$PWD/sdk" "$mode" "$PWD/research/wallet-coverage"
        node "$previous/compare.mjs" "$RUN_DIR" "$mode"
        node "$FL/check.mjs" "$RUN_DIR" "$mode"
        node --experimental-strip-types "$lab/check.mjs" "$RUN_DIR" "$PWD/sdk" "$mode"
    done
    cmp "$RUN_DIR"/{compiled,independent}.json
    cmp "$RUN_DIR"/sites-{compiled,independent}.json
    cmp "$RUN_DIR"/sessions-{compiled,independent}.json
    if [[ ${3:-} != --fresh ]]; then
        cmp "$RUN_DIR/vm.json" "$lab/$id/vm.json"
        cmp "$RUN_DIR/after.json" "$lab/$id/after.json"
        cmp "$RUN_DIR/sites-independent.json" "$lab/$id/sites.json"
        cmp "$RUN_DIR/sessions-independent.json" "$lab/$id/sessions.json"
    fi
done
