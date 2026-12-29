#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
DIST_DIR="$ROOT_DIR/release-dist"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
ARCH="$(uname -m)"
STAGE_DIR="$DIST_DIR/ResearchStudio-macOS-${ARCH}-v${VERSION}"
ZIP_PATH="${STAGE_DIR}.zip"

echo "==> Building Research Studio v${VERSION} for macOS (${ARCH})..."
cd "$ROOT_DIR"
npm ci
npm run build
npm run tauri build -- --bundles app

APP_PATH="$ROOT_DIR/src-tauri/target/release/bundle/macos/Research Studio.app"
if [[ ! -d "$APP_PATH" ]]; then
  echo "ERROR: Expected app bundle not found at: $APP_PATH" >&2
  exit 1
fi

echo "==> Staging release package..."
rm -rf "$STAGE_DIR" "$ZIP_PATH"
mkdir -p "$STAGE_DIR"
cp -R "$APP_PATH" "$STAGE_DIR/"
cp "$ROOT_DIR/INSTALL_IT.md" "$STAGE_DIR/"
cp "$ROOT_DIR/INSTALL_EN.md" "$STAGE_DIR/"
cp "$ROOT_DIR/README.md" "$STAGE_DIR/"

echo "==> Creating ZIP archive..."
cd "$DIST_DIR"
ditto -c -k --sequesterRsrc --keepParent "$(basename "$STAGE_DIR")" "$(basename "$ZIP_PATH")"
shasum -a 256 "$(basename "$ZIP_PATH")" > "${ZIP_PATH}.sha256"

echo "==> Done:"
echo "    ZIP: $ZIP_PATH"
echo "    SHA: ${ZIP_PATH}.sha256"
