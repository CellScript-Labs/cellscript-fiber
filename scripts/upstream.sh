#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
case ${1:-} in
  native) suffix= ;;
  diagnostic) suffix=-diagnostic ;;
  *) echo 'Choose native or diagnostic after building the binaries' >&2; exit 2 ;;
esac
printf 'Upstream test suite with %s entry points\n' "$1"
# Preserve upstream's source and build directory. Only substitute the two binaries.
tmp=$(mktemp -d "$PWD/target/combined.XXXXXXXX")
echo "$tmp"
mkdir -p "$tmp/build/debug"
ln -s "$PWD/.deps/fiber/deps" "$tmp/deps"
cp "target/artifacts/commitment$suffix.elf" "$tmp/build/debug/commitment-lock"
cp "target/artifacts/funding$suffix.elf" "$tmp/build/debug/funding-lock"
(
  cd .deps/fiber
  unset CARGO_TARGET_DIR
  TOP="$tmp" MODE=debug cargo +1.85.1 test --locked -p tests --lib -- --test-threads=1 | tee "$tmp/replaced.log"
  grep -Fq 'test result: ok. 19 passed; 0 failed;' "$tmp/replaced.log"
)
