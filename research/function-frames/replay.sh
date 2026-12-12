#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/function-frames"
compiler=$(realpath "${1:?supply a CellScript checkout containing both measured revisions}")
(cd "$lab" && sha256sum --check SHA256SUMS)
source_rev=$(cat "$lab/source.rev")
git cat-file -e "$source_rev^{commit}"
./scripts/prepare.sh
if [[ ! -f .deps/fiber/build/release/funding-lock || ! -f .deps/fiber/build/release/commitment-lock ]]; then
  ./scripts/reference.sh
fi
(cd .deps/fiber/deps && sha256sum --check checksums.txt)
mkdir -p target
base=$(mktemp -d "$root/target/function-frames.XXXXXXXX")
echo "Temporary results under $base"
for arm in control candidate; do
  rev=$(cat "$lab/$arm.rev")
  git -C "$compiler" cat-file -e "$rev^{commit}"
  dir="$base/$arm"
  mkdir -p "$dir"/{target,.deps/cellscript}
  git archive "$source_rev" | tar xf - -C "$dir"
  git -C "$compiler" archive "$rev" | tar xf - -C "$dir/.deps/cellscript"
  (
    cd "$dir"
    export CARGO_TARGET_DIR="$dir/target"
    ln -s "$root/.deps/fiber" .deps/fiber
    cp .deps/fiber/build/release/funding-lock target/upstream.elf
    cp .deps/fiber/build/release/commitment-lock target/commitment-reference.elf
    git init -q
    git apply --unidiff-zero research/failure-abi/control.patch
    git apply "$lab/trace.patch"
    cp "$lab/$arm"/{funding,commitments}.json docs/
    cargo run --locked
    for trial in 1 2; do
      cargo test --locked --test replay compare_ -- --test-threads=1 | tee "trial-$trial.log"
      grep -Fq 'test result: ok. 2 passed;' "trial-$trial.log"
      for suite in funding commitments; do
        cmp "target/$suite.json" "$lab/$arm/$suite.json"
      done
    done
  )
done
node "$lab/check.mjs"
