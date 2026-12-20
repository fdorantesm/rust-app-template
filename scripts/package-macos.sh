#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="${APP_NAME:-$(awk -F'"' '/^name[[:space:]]*=[[:space:]]*"/ {print $2; exit}' "$ROOT/Cargo.toml")}"
DISPLAY_NAME="${DISPLAY_NAME:-$APP_NAME}"
BUNDLE_ID="${BUNDLE_ID:-com.example.${APP_NAME}}"
APP_PATH="${1:-$ROOT/dist/$APP_NAME.app}"
VERSION="${2:-${VERSION:-$(awk -F'"' '/^version[[:space:]]*=[[:space:]]*"/ {print $2; exit}' "$ROOT/Cargo.toml")}}"
SHORT_VERSION="${VERSION#v}"

BIN="$ROOT/target/release/$APP_NAME"
if [ ! -f "$BIN" ]; then
  echo "Missing $BIN. Run: cargo build --release" >&2
  exit 1
fi

rm -rf "$APP_PATH"
mkdir -p "$APP_PATH/Contents/MacOS" "$APP_PATH/Contents/Resources"
cp "$BIN" "$APP_PATH/Contents/MacOS/$APP_NAME"

PLIST="$APP_PATH/Contents/Info.plist"
plutil -create xml1 "$PLIST"
plutil -insert CFBundleDevelopmentRegion -string "en" "$PLIST"
plutil -insert CFBundleDisplayName -string "$DISPLAY_NAME" "$PLIST"
plutil -insert CFBundleExecutable -string "$APP_NAME" "$PLIST"
plutil -insert CFBundleIdentifier -string "$BUNDLE_ID" "$PLIST"
plutil -insert CFBundleInfoDictionaryVersion -string "6.0" "$PLIST"
plutil -insert CFBundleName -string "$DISPLAY_NAME" "$PLIST"
plutil -insert CFBundlePackageType -string "APPL" "$PLIST"
plutil -insert CFBundleShortVersionString -string "$SHORT_VERSION" "$PLIST"
plutil -insert CFBundleVersion -string "$SHORT_VERSION" "$PLIST"
plutil -insert LSMinimumSystemVersion -string "11.0" "$PLIST"
plutil -insert NSHighResolutionCapable -bool true "$PLIST"

codesign --force --sign - "$APP_PATH"
echo "Created $APP_PATH"
