#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(git -C .deps/fiber rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C .deps/fiber status --porcelain)"
(cd research/failure-abi && sha256sum -c SHA256SUMS)
trial=$(mktemp -d "$PWD/target/failure-abi.XXXXXXXX")
echo "Offline verification directory $trial"
mkdir -p "$trial/target/artifacts"
cp .deps/fiber/build/release/funding-lock "$trial/target/upstream.elf"
cp .deps/fiber/build/release/commitment-lock "$trial/target/commitment-reference.elf"
for program in funding commitment; do
    cp "target/mixed-review/$program/lock.elf" "$trial/target/artifacts/$program.elf"
done
research/failure-abi/signed.sh "$trial"
