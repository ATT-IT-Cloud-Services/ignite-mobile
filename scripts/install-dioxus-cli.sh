#!/usr/bin/env bash
# Installs the prebuilt Dioxus CLI for the current host. Avoids compiling
# dioxus-cli (and its OpenSSL dependency) on runners without libssl-dev.
set -euo pipefail

VERSION="${DIOXUS_VERSION:-0.7.10}"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) TARGET="x86_64-unknown-linux-gnu" ;;
  Linux-aarch64 | Linux-arm64) TARGET="aarch64-unknown-linux-gnu" ;;
  Darwin-arm64) TARGET="aarch64-apple-darwin" ;;
  Darwin-x86_64) TARGET="x86_64-apple-darwin" ;;
  *)
    echo "No prebuilt Dioxus CLI for $(uname -s)-$(uname -m)" >&2
    exit 1
    ;;
esac

DEST="${DX_INSTALL_DIR:-$HOME/.cargo/bin}"
mkdir -p "$DEST"
ARCHIVE="dx-${TARGET}.tar.gz"
BASE="https://github.com/DioxusLabs/dioxus/releases/download/v${VERSION}"

TMP="$(mktemp -d)"
trap 'rm -rf "${TMP}"' EXIT

curl -fsSL --retry 3 "${BASE}/${ARCHIVE}" -o "${TMP}/${ARCHIVE}"
curl -fsSL --retry 3 "${BASE}/dx-${TARGET}.sha256" -o "${TMP}/checksums"
grep "  ${ARCHIVE}$" "${TMP}/checksums" >"${TMP}/check.sha"
(cd "${TMP}" && sha256sum -c check.sha)
tar -xzf "${TMP}/${ARCHIVE}" -C "${TMP}"
install -m 0755 "${TMP}/dx" "${DEST}/dx"

if [[ -n "${GITHUB_PATH:-}" ]]; then
  echo "${DEST}" >>"${GITHUB_PATH}"
fi

"${DEST}/dx" --version
