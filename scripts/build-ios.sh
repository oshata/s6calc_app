#!/usr/bin/env bash
set -euo pipefail

# Build S6 Calc native Rust iOS app bundle (unsigned; ready for Simulator or Xcode signing).
# Usage:
#   ./scripts/build-ios.sh device   # aarch64-apple-ios (default)
#   ./scripts/build-ios.sh sim      # aarch64-apple-ios-sim

MODE="${1:-device}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"

if [ "$MODE" = "sim" ]; then
  TARGET="aarch64-apple-ios-sim"
  SDK="iphonesimulator"
  MIN_VER_FLAG="-mios-simulator-version-min=16.0"
else
  TARGET="aarch64-apple-ios"
  SDK="iphoneos"
  MIN_VER_FLAG="-miphoneos-version-min=16.0"
fi

echo "Building s6calc-app staticlib for $TARGET ($SDK)..."
if command -v rustup >/dev/null 2>&1; then
  TOOLCHAIN="${RUST_TOOLCHAIN:-stable}"
  echo "Using rustup toolchain: $TOOLCHAIN"
  rustup target add --toolchain "$TOOLCHAIN" "$TARGET"
  RUSTC_BIN="$(rustup which --toolchain "$TOOLCHAIN" rustc)"
  RUSTC="$RUSTC_BIN" rustup run "$TOOLCHAIN" cargo build --release --manifest-path "$ROOT/Cargo.toml" -p s6calc-app --lib --target "$TARGET"
  STATIC_LIB="$ROOT/target/$TARGET/release/libs6calc_app.a"
else
  cargo build --release --manifest-path "$ROOT/Cargo.toml" -p s6calc-app --lib --target "$TARGET"
  STATIC_LIB="$ROOT/target/$TARGET/release/libs6calc_app.a"
fi

OUT_APP="$ROOT/target/ios/$MODE/S6Calc.app"
rm -rf "$OUT_APP"
mkdir -p "$OUT_APP"

SDK_PATH="$(xcrun --sdk "$SDK" --show-sdk-path)"
CLANG="$(xcrun --sdk "$SDK" --find clang)"

echo "Linking $OUT_APP/S6Calc..."
"$CLANG" \
  -isysroot "$SDK_PATH" \
  -arch arm64 \
  "$MIN_VER_FLAG" \
  "$ROOT/ios/main.c" \
  "$STATIC_LIB" \
  -o "$OUT_APP/S6Calc" \
  -framework UIKit \
  -framework Foundation \
  -framework Metal \
  -framework QuartzCore \
  -framework CoreGraphics \
  -framework CoreText \
  -framework CoreFoundation \
  -framework ImageIO \
  -framework UniformTypeIdentifiers \
  -framework AudioToolbox \
  -lobjc \
  -lc++

cp "$ROOT/ios/Info.plist" "$OUT_APP/Info.plist"
cp "$ROOT/icons/icon-192.png" "$OUT_APP/AppIcon60x60@2x.png"
cp "$ROOT/icons/icon-512.png" "$OUT_APP/AppIcon60x60@3x.png"

if [ "$MODE" = "sim" ]; then
  codesign --force --sign - "$OUT_APP"
fi

echo "Built unsigned iOS bundle: $OUT_APP"
