#!/usr/bin/env bash
# Builds the Rust app and installs it into the Xcode wrapper target's product.
#
# Called from the wrapper target's build phase (see ../xcodegen/project.yml).
# The bundle identifier in Dioxus.toml must equal PRODUCT_BUNDLE_IDENTIFIER of
# the Xcode target, otherwise signing fails after the copy.
set -euo pipefail

ROOT="${CI_PRIMARY_REPOSITORY_PATH:-}"
if [[ -z "${ROOT}" ]]; then
  # Mirrored app repository: ci_scripts/ sits at the repository root.
  ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fi
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

PLATFORM="${1:-macos}"
case "$PLATFORM" in
  ios)
    DX_ARGS=(--ios --package-types ios)
    ;;
  *)
    DX_ARGS=(--desktop --package-types macos)
    ;;
esac

OUT="$ROOT/build/apple"
rm -rf "$OUT"
mkdir -p "$OUT"

dx bundle "${DX_ARGS[@]}" --out-dir "$OUT"

APP_PATH="$(find "$OUT" "$ROOT/target/dx" -type d -name '*.app' -print -quit 2>/dev/null || true)"
if [[ -z "${APP_PATH}" ]]; then
  echo "No .app bundle produced by dx." >&2
  exit 1
fi

PLIST="${APP_PATH}/Contents/Info.plist"
[[ -f "${PLIST}" ]] || PLIST="${APP_PATH}/Info.plist"
BUNDLE_ID="$(plutil -extract CFBundleIdentifier raw "$PLIST")"
EXPECTED="${PRODUCT_BUNDLE_IDENTIFIER:-${IGNITE_BUNDLE_ID:-}}"
if [[ -n "${EXPECTED}" && "${BUNDLE_ID}" != "${EXPECTED}" ]]; then
  echo "Bundle identifier mismatch: Dioxus=${BUNDLE_ID} Xcode=${EXPECTED}" >&2
  echo "Set bundle.identifier in Dioxus.toml to the Xcode target's identifier." >&2
  exit 1
fi

if [[ -n "${BUILT_PRODUCTS_DIR:-}" && -n "${WRAPPER_NAME:-}" ]]; then
  DEST="${BUILT_PRODUCTS_DIR}/${WRAPPER_NAME}"
  mkdir -p "${DEST}"
  rsync -a --delete "${APP_PATH}/" "${DEST}/"
  echo "Installed ${APP_PATH} into ${DEST}"
else
  echo "Built ${APP_PATH} (no Xcode environment, left in ${OUT})"
fi
