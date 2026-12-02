#!/usr/bin/env bash
set -euo pipefail

APP_NAME="NaviTune"
BIN_NAME="navitune"
TARGET="x86_64-pc-windows-msvc"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d '"' -f2)"
DIST_DIR="dist"
STAGE_DIR="${DIST_DIR}/${APP_NAME}-${VERSION}-Windows-x86_64"

echo "=== Cross-Compiling ${APP_NAME} v${VERSION} for Windows (${TARGET}) on macOS ==="
if ! command -v cargo-xwin >/dev/null 2>&1; then
    echo "[ERROR] Install cargo-xwin first: cargo install cargo-xwin && rustup target add ${TARGET}"
    exit 1
fi

rustup target add "${TARGET}" >/dev/null 2>&1 || true
cargo xwin build --release --target "${TARGET}"

rm -rf "${STAGE_DIR}"
mkdir -p "${STAGE_DIR}"
cp "target/${TARGET}/release/${BIN_NAME}.exe" "${STAGE_DIR}/${BIN_NAME}.exe"
[ -f "README.md" ] && cp "README.md" "${STAGE_DIR}/"
[ -f "doc/CROSS_OS_INSTALL.md" ] && cp "doc/CROSS_OS_INSTALL.md" "${STAGE_DIR}/"

ZIP_PATH="${DIST_DIR}/${APP_NAME}-${VERSION}-Windows-x86_64.zip"
rm -f "${ZIP_PATH}"
(cd "${DIST_DIR}" && zip -rq "${APP_NAME}-${VERSION}-Windows-x86_64.zip" "${APP_NAME}-${VERSION}-Windows-x86_64")

echo "[DONE] Windows v${VERSION} release ready:"
ls -lh "${ZIP_PATH}"
