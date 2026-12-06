#!/usr/bin/env bash
# Xcode Cloud pre-build hook. Keeps the expensive Rust build cache warm and
# fails early with a readable message when the toolchain is incomplete.
set -euo pipefail

ROOT="${CI_PRIMARY_REPOSITORY_PATH:-$(pwd)}"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

command -v dx >/dev/null 2>&1 || {
  echo "Dioxus CLI missing. ci_post_clone.sh should have installed it." >&2
  exit 1
}

echo "Xcode Cloud platform: ${CI_PRODUCT_PLATFORM:-unknown}"
echo "Artifacts target: ${CI_DERIVED_DATA_PATH:-unset}"
