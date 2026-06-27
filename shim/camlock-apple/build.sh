#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
BUILD_DIR="$SCRIPT_DIR/.build"
mkdir -p "$BUILD_DIR"
cat <<MSG
[camlock-apple] Placeholder build script.
Use this script to invoke clang/xcodebuild for the AVFoundation control shim.
MSG
