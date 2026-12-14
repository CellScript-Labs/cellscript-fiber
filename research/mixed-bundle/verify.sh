#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
unset CARGO_TARGET_DIR
./scripts/check.sh
