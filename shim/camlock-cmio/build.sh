#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
BUILD_DIR="$SCRIPT_DIR/.build"
mkdir -p "$BUILD_DIR"
cat <<MSG
[camlock-cmio] Placeholder build script.
Implement CoreMediaIO DAL build steps here once the shim sources exist.
MSG
