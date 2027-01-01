#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: scripts/package_macos.sh <target-triple>" >&2
  exit 2
fi

TARGET="$1"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT"

VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' crates/dsa-app/Cargo.toml | head -n1)}"
if [ -z "$VERSION" ]; then
  echo "package_macos: could not determine version; set VERSION=<semver>" >&2
  exit 1
fi

case "$TARGET" in
  aarch64-apple-darwin)
    ARCH="aarch64"
    ;;
  x86_64-apple-darwin)
    ARCH="x86_64"
    ;;
  *)
    ARCH="${TARGET%%-*}"
    ;;
esac

BIN="target/$TARGET/release/dsa-app"
if [ ! -f "$BIN" ]; then
  echo "package_macos: missing binary $BIN; build with cargo build --release -p dsa-app --target $TARGET first" >&2
  exit 1
fi

APP="dist/RustyLeet.app"
CONTENTS="$APP/Contents"
MACOS_DIR="$CONTENTS/MacOS"
RESOURCES="$CONTENTS/Resources"
DMG="dist/RustyLeet-$VERSION-$ARCH.dmg"
PKG="dist/RustyLeet-$VERSION-$ARCH.pkg"

rm -rf "$APP"
mkdir -p "$MACOS_DIR" "$RESOURCES"

cp "$BIN" "$MACOS_DIR/RustyLeet"
chmod +x "$MACOS_DIR/RustyLeet"

for dir in content snippets sheet assets icons; do
  if [ ! -d "$dir" ]; then
    echo "package_macos: missing data directory: $dir" >&2
    exit 1
  fi
  cp -R "$dir" "$RESOURCES/"
done

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/rustyleet-macos-pkg-XXXXXX")"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

# Icon generation is best-effort: skip cleanly when the conversion tools are absent
# (e.g. stock GitHub macOS runners without rsvg-convert). Omit CFBundleIconFile
# instead of shipping an invalid icon.
ICON_FILE=""
if command -v rsvg-convert >/dev/null 2>&1 \
  && command -v sips >/dev/null 2>&1 \
  && command -v iconutil >/dev/null 2>&1 \
  && [ -f "assets/brand/rustyleet-logo.svg" ]; then
  ICONSET="$TMP_DIR/AppIcon.iconset"
  if (
    set -e
    mkdir -p "$ICONSET"
    svg="$ROOT/assets/brand/rustyleet-logo.svg"
    render() {
      rsvg-convert -w "$1" -h "$1" "$svg" -o "$ICONSET/$2"
    }
    render 16 icon_16x16.png
    render 32 icon_16x16@2x.png
    render 32 icon_32x32.png
    render 64 icon_32x32@2x.png
    render 128 icon_128x128.png
    render 256 icon_128x128@2x.png
    render 256 icon_256x256.png
    render 512 icon_256x256@2x.png
    render 512 icon_512x512.png
    render 1024 icon_512x512@2x.png
    iconutil -c icns "$ICONSET" -o "$RESOURCES/AppIcon.icns"
  ); then
    ICON_FILE="AppIcon"
  else
    rm -f "$RESOURCES/AppIcon.icns"
    echo "package_macos: icon conversion failed; continuing without AppIcon.icns" >&2
  fi
else
  echo "package_macos: rsvg-convert/sips/iconutil unavailable; continuing without AppIcon.icns" >&2
fi

ICON_PLIST=""
if [ -n "$ICON_FILE" ]; then
  ICON_PLIST="  <key>CFBundleIconFile</key>
  <string>$ICON_FILE</string>"
fi

cat > "$CONTENTS/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>RustyLeet</string>
  <key>CFBundleDisplayName</key>
  <string>RustyLeet</string>
  <key>CFBundleIdentifier</key>
  <string>dev.rustyleet.app</string>
  <key>CFBundleExecutable</key>
  <string>RustyLeet</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>10.15</string>
${ICON_PLIST}
</dict>
</plist>
PLIST

for required in \
  "$RESOURCES/content/curriculum.json" \
  "$RESOURCES/snippets" \
  "$RESOURCES/sheet/problems.json" \
  "$RESOURCES/assets" \
  "$RESOURCES/icons/svg"; do
  if [ ! -e "$required" ]; then
    echo "package_macos: missing bundled resource: $required" >&2
    exit 1
  fi
done

DMG_STAGE="$TMP_DIR/dmg-stage"
mkdir -p "$DMG_STAGE"
ditto "$APP" "$DMG_STAGE/RustyLeet.app"
ln -s /Applications "$DMG_STAGE/Applications"

rm -f "$DMG"
hdiutil create -volname RustyLeet -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG"

# Build a native macOS Installer .pkg targeting /Applications/RustyLeet.app.
PKG_ROOT="$TMP_DIR/pkg-root"
mkdir -p "$PKG_ROOT"
ditto "$APP" "$PKG_ROOT/RustyLeet.app"
COMPONENT_PLIST="$TMP_DIR/component.plist"
pkgbuild --analyze --root "$PKG_ROOT" "$COMPONENT_PLIST"
python3 - "$COMPONENT_PLIST" <<'PY'
import plistlib
import sys

path = sys.argv[1]
with open(path, "rb") as handle:
    components = plistlib.load(handle)
for item in components:
    item["BundleIsRelocatable"] = False
with open(path, "wb") as handle:
    plistlib.dump(components, handle)
PY

rm -f "$PKG"
pkgbuild \
  --root "$PKG_ROOT" \
  --component-plist "$COMPONENT_PLIST" \
  --install-location /Applications \
  --identifier dev.rustyleet.app \
  --version "$VERSION" \
  "$PKG"

echo "package_macos: app bundle: $ROOT/$APP"
echo "package_macos: dmg: $ROOT/$DMG"
echo "package_macos: pkg: $ROOT/$PKG"
