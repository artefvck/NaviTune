#!/usr/bin/env bash
set -euo pipefail

APP_NAME="NaviTune"
BIN_NAME="navitune"
BUNDLE_ID="com.navitune.navitune"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d '"' -f2)"
DIST_DIR="dist"
APP_DIR="${DIST_DIR}/${APP_NAME}.app"
ARCH_MODE="${1:-universal}"

rm -rf "${APP_DIR}"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

case "${ARCH_MODE}" in
    universal)
        echo "==> Installing Rust macOS targets (aarch64 & x86_64)..."
        rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null 2>&1 || true

        echo "==> Building ${BIN_NAME} v${VERSION} for Apple Silicon (arm64)..."
        MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --target aarch64-apple-darwin

        echo "==> Building ${BIN_NAME} v${VERSION} for Intel (x86_64)..."
        MACOSX_DEPLOYMENT_TARGET=10.15 cargo build --release --target x86_64-apple-darwin

        echo "==> Creating Universal Binary with lipo..."
        lipo -create \
            "target/aarch64-apple-darwin/release/${BIN_NAME}" \
            "target/x86_64-apple-darwin/release/${BIN_NAME}" \
            -output "${APP_DIR}/Contents/MacOS/${BIN_NAME}"
        DMG_SUFFIX="Universal"
        ;;
    arm64|aarch64)
        echo "==> Building ${BIN_NAME} v${VERSION} for Apple Silicon (arm64) only..."
        rustup target add aarch64-apple-darwin >/dev/null 2>&1 || true
        MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --target aarch64-apple-darwin
        cp "target/aarch64-apple-darwin/release/${BIN_NAME}" "${APP_DIR}/Contents/MacOS/${BIN_NAME}"
        DMG_SUFFIX="arm64"
        ;;
    x86_64|intel)
        echo "==> Building ${BIN_NAME} v${VERSION} for Intel (x86_64) only..."
        rustup target add x86_64-apple-darwin >/dev/null 2>&1 || true
        MACOSX_DEPLOYMENT_TARGET=10.15 cargo build --release --target x86_64-apple-darwin
        cp "target/x86_64-apple-darwin/release/${BIN_NAME}" "${APP_DIR}/Contents/MacOS/${BIN_NAME}"
        DMG_SUFFIX="x86_64"
        ;;
    *)
        echo "Usage: $0 [universal|arm64|x86_64]"
        exit 1
        ;;
esac

chmod +x "${APP_DIR}/Contents/MacOS/${BIN_NAME}"

if [ -f "assets/icon.icns" ]; then
    cp "assets/icon.icns" "${APP_DIR}/Contents/Resources/icon.icns"
fi

echo "==> Writing Info.plist..."
cat << PLIST > "${APP_DIR}/Contents/Info.plist"
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://apple.com"\>
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>icon.icns</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.15</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
PLIST

echo "==> Ad-hoc signing ${APP_DIR}..."
codesign --force --deep --sign - "${APP_DIR}"

echo "==> Verifying binary architectures..."
lipo -info "${APP_DIR}/Contents/MacOS/${BIN_NAME}"

echo "==> Packaging compressed DMG..."
DMG_PATH="${DIST_DIR}/${APP_NAME}-${VERSION}-macOS-${DMG_SUFFIX}.dmg"
rm -f "${DMG_PATH}"
hdiutil create -volname "${APP_NAME}" -srcfolder "${APP_DIR}" -ov -format UDZO "${DMG_PATH}"

echo "==> Done! Output artifacts:"
ls -lh "${APP_DIR}/Contents/MacOS/${BIN_NAME}" "${DMG_PATH}"
