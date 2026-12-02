#!/usr/bin/env bash
set -euo pipefail

APP_NAME="NaviTune"
BIN_NAME="navitune"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d '"' -f2)"
DIST_DIR="dist"
ARCH_MODE="${1:-x86_64}"

if ! command -v cargo-xwin >/dev/null 2>&1; then
    echo "[ERROR] Install cargo-xwin first: cargo install cargo-xwin"
    exit 1
fi

build_win_arch() {
    local ARCH_LABEL="$1"
    local TARGET="$2"
    local STAGE_DIR="${DIST_DIR}/${APP_NAME}-${VERSION}-Windows-${ARCH_LABEL}"
    local ZIP_PATH="${DIST_DIR}/${APP_NAME}-${VERSION}-Windows-${ARCH_LABEL}.zip"

    echo "=== Cross-Compiling ${APP_NAME} v${VERSION} for Windows (${TARGET}) on macOS ==="
    rustup target add "${TARGET}" >/dev/null 2>&1 || true
    cargo xwin build --release --target "${TARGET}"

    rm -rf "${STAGE_DIR}"
    mkdir -p "${STAGE_DIR}"
    cp "target/${TARGET}/release/${BIN_NAME}.exe" "${STAGE_DIR}/${BIN_NAME}.exe"
    [ -f "README.md" ] && cp "README.md" "${STAGE_DIR}/"
    [ -f "doc/CROSS_OS_INSTALL.md" ] && cp "doc/CROSS_OS_INSTALL.md" "${STAGE_DIR}/"

    rm -f "${ZIP_PATH}"
    (cd "${DIST_DIR}" && zip -rq "${APP_NAME}-${VERSION}-Windows-${ARCH_LABEL}.zip" "${APP_NAME}-${VERSION}-Windows-${ARCH_LABEL}")

    echo "[DONE] Windows ${ARCH_LABEL} v${VERSION} release ready:"
    ls -lh "${ZIP_PATH}"
}

case "${ARCH_MODE}" in
    x86_64|x64)
        build_win_arch "x86_64" "x86_64-pc-windows-msvc"
        ;;
    arm64|aarch64)
        build_win_arch "arm64" "aarch64-pc-windows-msvc"
        ;;
    all)
        build_win_arch "x86_64" "x86_64-pc-windows-msvc"
        build_win_arch "arm64" "aarch64-pc-windows-msvc"
        ;;
    *)
        echo "Usage: $0 [x86_64|arm64|all]"
        exit 1
        ;;
esac
