#!/usr/bin/env bash
# Installs the Android command-line SDK and NDK needed by `dx bundle --android`.
#
#   mobile/scripts/setup-android-sdk.sh
#
# The script is idempotent and writes the exported variables to $GITHUB_ENV /
# $GITHUB_PATH when those files exist. PIN: bump the command-line tools build
# and NDK deliberately (AGENTS §12), never rely on floating "latest" at build
# time unless this script is what resolves it.
set -euo pipefail

# Always use the shell-owned SDK; a preinstalled runner SDK may be
# root-owned or half-installed and then shadows the packages we install.
SDK_ROOT="${IGNITE_ANDROID_SDK_ROOT:-$HOME/android-sdk}"
CMDLINE_TOOLS_BUILD="${ANDROID_CMDLINE_TOOLS_BUILD:-17093898}"
NDK_VERSION="${ANDROID_NDK_VERSION:-27.2.12479018}"
CMDLINE_TOOLS_BASE="https://dl.google.com/android/repository"

case "$(uname -s)" in
  Linux*) HOST_TAG="linux" ;;
  Darwin*) HOST_TAG="mac" ;;
  MINGW* | MSYS* | CYGWIN*) HOST_TAG="win" ;;
  *) echo "Unsupported host for the Android SDK: $(uname -s)" >&2; exit 1 ;;
esac

if ! command -v java >/dev/null 2>&1; then
  echo "Java is required (JDK 21). Install it before running this script." >&2
  exit 1
fi

mkdir -p "${SDK_ROOT}/cmdline-tools"

if [[ ! -x "${SDK_ROOT}/cmdline-tools/latest/bin/sdkmanager" ]]; then
  echo "Installing Android command-line tools ${CMDLINE_TOOLS_BUILD} (${HOST_TAG})"
  archive="$(mktemp -t cmdline-tools-XXXXXX.zip)"
  curl -fsSL --retry 3 \
    "${CMDLINE_TOOLS_BASE}/commandlinetools-${HOST_TAG}-${CMDLINE_TOOLS_BUILD}_latest.zip" \
    -o "${archive}"
  unzip -q -o "${archive}" -d "${SDK_ROOT}/cmdline-tools"
  rm -f "${archive}"
  # The archive extracts to cmdline-tools/cmdline-tools; sdkmanager expects
  # cmdline-tools/latest.
  if [[ -d "${SDK_ROOT}/cmdline-tools/cmdline-tools" ]]; then
    rm -rf "${SDK_ROOT}/cmdline-tools/latest"
    mv "${SDK_ROOT}/cmdline-tools/cmdline-tools" "${SDK_ROOT}/cmdline-tools/latest"
  fi
fi

export ANDROID_HOME="${SDK_ROOT}"
export ANDROID_SDK_ROOT="${SDK_ROOT}"
export PATH="${SDK_ROOT}/cmdline-tools/latest/bin:${SDK_ROOT}/platform-tools:${PATH}"

echo "Accepting SDK licenses"
yes | sdkmanager --sdk_root="${SDK_ROOT}" --licenses >/dev/null || true

# A previous failed install leaves build-tools 34 in a half-written state.
rm -rf "${SDK_ROOT}/build-tools/34.0.0"

# Compile/target SDK is pinned in each Dioxus.toml ([android] compile_sdk/target_sdk).
PACKAGES=(
  "platform-tools"
  "platforms;android-34"
  "build-tools;34.0.0"
  "platforms;android-35"
  "build-tools;35.0.0"
  "cmake;3.22.1"
)
sdkmanager --sdk_root="${SDK_ROOT}" "${PACKAGES[@]}"

if ! sdkmanager --sdk_root="${SDK_ROOT}" "ndk;${NDK_VERSION}"; then
  echo "NDK ${NDK_VERSION} unavailable; selecting the newest published NDK" >&2
  NDK_VERSION="$(
    sdkmanager --sdk_root="${SDK_ROOT}" --list \
      | sed -n 's/^ *ndk;\([0-9][0-9.]*\).*/\1/p' \
      | sort -V \
      | tail -n 1
  )"
  if [[ -z "${NDK_VERSION}" ]]; then
    echo "No Android NDK found in the SDK repository." >&2
    exit 1
  fi
  sdkmanager --sdk_root="${SDK_ROOT}" "ndk;${NDK_VERSION}"
fi

export ANDROID_NDK_HOME="${SDK_ROOT}/ndk/${NDK_VERSION}"
export ANDROID_NDK_ROOT="${ANDROID_NDK_HOME}"

if [[ -n "${GITHUB_ENV:-}" ]]; then
  {
    echo "ANDROID_HOME=${ANDROID_HOME}"
    echo "ANDROID_SDK_ROOT=${ANDROID_SDK_ROOT}"
    echo "ANDROID_NDK_HOME=${ANDROID_NDK_HOME}"
    echo "ANDROID_NDK_ROOT=${ANDROID_NDK_ROOT}"
  } >>"${GITHUB_ENV}"
fi
if [[ -n "${GITHUB_PATH:-}" ]]; then
  {
    echo "${SDK_ROOT}/cmdline-tools/latest/bin"
    echo "${SDK_ROOT}/platform-tools"
  } >>"${GITHUB_PATH}"
fi

echo "Android SDK: ${SDK_ROOT}"
echo "Android NDK: ${ANDROID_NDK_HOME}"
