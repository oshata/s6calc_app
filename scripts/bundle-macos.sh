#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="S6 Calc"
BUNDLE_DIR="$ROOT/target/bundle"
APP_DIR="$BUNDLE_DIR/$APP_NAME.app"
DMG_STAGING="$BUNDLE_DIR/dmg-staging"
DMG_OUT="$ROOT/S6_Calc.dmg"
BIN="$ROOT/target/release/s6-calc"

if [ ! -f "$BIN" ]; then
  echo "Building release binary..."
  cargo build --release --manifest-path "$ROOT/Cargo.toml" -p s6calc-app --bin s6-calc
fi

rm -rf "$BUNDLE_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BIN" "$APP_DIR/Contents/MacOS/s6-calc"
chmod +x "$APP_DIR/Contents/MacOS/s6-calc"
cp "$ROOT/icon.icns" "$APP_DIR/Contents/Resources/icon.icns"

cat > "$APP_DIR/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>S6 Calc</string>
  <key>CFBundleExecutable</key>
  <string>s6-calc</string>
  <key>CFBundleIconFile</key>
  <string>icon.icns</string>
  <key>CFBundleIdentifier</key>
  <string>com.luke.s6calc</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>S6 Calc</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>2.0.0</string>
  <key>CFBundleVersion</key>
  <string>2.0.0</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSPrincipalClass</key>
  <string>NSApplication</string>
</dict>
</plist>
EOF

# Ad-hoc sign so Apple Silicon macOS launches cleanly
codesign --force --deep --sign - "$APP_DIR"

mkdir -p "$DMG_STAGING"
cp -R "$APP_DIR" "$DMG_STAGING/"
ln -s /Applications "$DMG_STAGING/Applications"

rm -f "$DMG_OUT"
hdiutil create -volname "S6 Calc" -srcfolder "$DMG_STAGING" -ov -format UDZO "$DMG_OUT"
rm -rf "$DMG_STAGING"

echo "Built $DMG_OUT ($(du -h "$DMG_OUT" | cut -f1))"
