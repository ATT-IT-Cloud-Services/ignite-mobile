#!/usr/bin/env bash
# Xcode Cloud post-clone hook.
#
# Installs the Rust toolchain and the Dioxus CLI before Xcode starts building.
# Xcode Cloud runs this once after cloning the app repository.
set -euo pipefail

ROOT="${CI_PRIMARY_REPOSITORY_PATH:-$(pwd)}"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain 1.100.0
fi
rustup toolchain install 1.100.0 --profile minimal
rustup default 1.100.0

# Xcode Cloud builds both families from the same repository.
rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin 2>/dev/null || true

if ! command -v dx >/dev/null 2>&1; then
  cargo install dioxus-cli --version 0.7.10 --locked
fi

# Xcode Cloud resolves the configured project before the build. Generate the
# wrapper when the app repository does not carry the committed .xcodeproj yet.
if [[ ! -d "${ROOT}/ios/App/App.xcodeproj" ]]; then
  if ! command -v xcodegen >/dev/null 2>&1; then
    brew install xcodegen
  fi
  (cd "${ROOT}" && xcodegen generate --spec ios/App/project.yml)
fi

echo "Rust: $(rustc --version)"
echo "Dioxus: $(dx --version)"
