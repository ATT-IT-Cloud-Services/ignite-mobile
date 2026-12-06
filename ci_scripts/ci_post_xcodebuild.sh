#!/usr/bin/env bash
# Xcode Cloud post-build hook. For macOS it packages the app produced by the
# wrapper target into a DMG; for iOS the archive is the distributable artifact.
#
# Xcode Cloud keeps the .xcarchive; the DMG lands in
# $CI_DERIVED_DATA_PATH/artifacts and can be exported by a post-action.
set -euo pipefail

ROOT="${CI_PRIMARY_REPOSITORY_PATH:-$(pwd)}"
cd "$ROOT"

if [[ "${CI_PRODUCT_PLATFORM:-}" != "macOS" ]]; then
  echo "Not macOS; no DMG step."
  exit 0
fi

APP=""
for root in "${CI_ARCHIVE_PATH:-}" "${CI_DERIVED_DATA_PATH:-$ROOT/build}"; do
  [[ -n "${root}" && -d "${root}" ]] || continue
  APP="$(find "${root}" -type d -name '*.app' -print -quit 2>/dev/null || true)"
  [[ -n "${APP}" ]] && break
done
if [[ -z "${APP}" ]]; then
  echo "No .app found for the DMG step." >&2
  exit 1
fi

VERSION="${CI_BUILD_NUMBER:-0}"
OUT="${CI_DERIVED_DATA_PATH:-$ROOT/build}/artifacts"
mkdir -p "$OUT"
DMG="${OUT}/$(basename "${APP}" .app)-${VERSION}.dmg"

if command -v hdiutil >/dev/null 2>&1; then
  STAGE="$(mktemp -d)"
  cp -R "$APP" "$STAGE/"
  ln -s /Applications "$STAGE/Applications"
  hdiutil create -volname "$(basename "${APP}" .app)" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
  rm -rf "$STAGE"
  echo "DMG: $DMG"
else
  echo "hdiutil missing; Xcode Cloud macOS should provide it." >&2
  exit 1
fi
