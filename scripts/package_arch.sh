#!/usr/bin/env bash
set -euo pipefail

# Build a native Arch Linux pacman package (.pkg.tar.zst) with the binary and
# data directories under /opt/rustyleet so ContentPaths::resolve finds them.
# Env overrides: VERSION, ARCH, TARGET_DIR, DIST_DIR, DSA_APP_BIN.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT"

VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' crates/dsa-app/Cargo.toml | head -n1)}"
if [ -z "$VERSION" ]; then
  echo "package_arch: could not determine version; set VERSION=<semver>" >&2
  exit 1
fi

ARCH="${ARCH:-$(uname -m)}"
case "$ARCH" in
  x86_64|amd64)
    ARCH="x86_64"
    PKG_ARCH="x86_64"
    ;;
  aarch64|arm64)
    ARCH="aarch64"
    PKG_ARCH="aarch64"
    ;;
  *)
    PKG_ARCH="$ARCH"
    ;;
esac

TARGET_DIR="${TARGET_DIR:-target}"
DIST_DIR="${DIST_DIR:-dist}"
BIN="${DSA_APP_BIN:-$TARGET_DIR/release/dsa-app}"
DESKTOP_ICON="assets/brand/rustyleet-logo.svg"

if [ ! -x "$BIN" ]; then
  echo "package_arch: missing release binary $BIN; run: cargo build --release -p dsa-app" >&2
  exit 1
fi
for dir in content snippets sheet assets icons; do
  if [ ! -d "$dir" ]; then
    echo "package_arch: missing data directory: $dir" >&2
    exit 1
  fi
done
for file in "$DESKTOP_ICON" "LICENSE-MIT" "LICENSE-CC-BY-SA-4.0"; do
  if [ ! -f "$file" ]; then
    echo "package_arch: missing required file: $file" >&2
    exit 1
  fi
done
if ! command -v makepkg >/dev/null 2>&1; then
  echo "package_arch: makepkg is required (run on Arch Linux or an archlinux:base-devel container)" >&2
  exit 1
fi
if [ "$(id -u)" -eq 0 ]; then
  echo "package_arch: makepkg cannot run as root; invoke this script as a non-root user" >&2
  exit 1
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/rustyleet-arch-pkg-XXXXXX")"
cleanup() {
  rm -rf "$WORK"
}
trap cleanup EXIT

STAGE="$WORK/stage"
mkdir -p "$STAGE/opt/rustyleet"
cp "$BIN" "$STAGE/opt/rustyleet/RustyLeet"
chmod 755 "$STAGE/opt/rustyleet/RustyLeet"
for dir in content snippets sheet assets icons; do
  cp -R "$dir" "$STAGE/opt/rustyleet/"
done
for required in \
  "$STAGE/opt/rustyleet/RustyLeet" \
  "$STAGE/opt/rustyleet/content/curriculum.json" \
  "$STAGE/opt/rustyleet/snippets" \
  "$STAGE/opt/rustyleet/sheet/problems.json" \
  "$STAGE/opt/rustyleet/assets" \
  "$STAGE/opt/rustyleet/icons/svg"; do
  if [ ! -e "$required" ]; then
    echo "package_arch: missing bundled resource: $required" >&2
    exit 1
  fi
done

cat > "$STAGE/rustyleet.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=RustyLeet
Comment=Offline-first DSA learning desktop app
Exec=/opt/rustyleet/RustyLeet
Icon=rustyleet
Terminal=false
Categories=Education;
DESKTOP
if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$STAGE/rustyleet.desktop"
fi
cp "$DESKTOP_ICON" "$STAGE/rustyleet.svg"
cp "LICENSE-MIT" "$STAGE/LICENSE-MIT"
cp "LICENSE-CC-BY-SA-4.0" "$STAGE/LICENSE-CC-BY-SA-4.0"

BUILD_DIR="$WORK/pkgbuild"
mkdir -p "$BUILD_DIR"
tar -C "$STAGE" -cf "$BUILD_DIR/payload.tar" .

cat > "$BUILD_DIR/PKGBUILD" <<PKGBUILD
pkgname=rustyleet
pkgver=${VERSION}
pkgrel=1
pkgdesc='Offline-first native desktop app for learning Data Structures & Algorithms deeply'
arch=('${PKG_ARCH}')
url='https://github.com/RevanRaoK/RustyLeet'
license=('MIT' 'CC-BY-SA-4.0')
depends=('glibc' 'libxcb' 'libxkbcommon' 'libxkbcommon-x11' 'vulkan-icd-loader' 'fontconfig')
optdepends=(
  'gcc: run C17 and C++20 snippets locally'
  'clang: alternative C17 and C++20 compiler'
  'python: run Python 3.12+ snippets locally'
  'jdk-openjdk: run Java snippets locally'
  'vulkan-swrast: software Vulkan rendering (lavapipe) without GPU drivers'
)
options=('!debug' '!strip')
source=('payload.tar')
sha256sums=('SKIP')

package() {
  install -d "\$pkgdir/opt/rustyleet"
  cp -a "\$srcdir/opt/rustyleet/." "\$pkgdir/opt/rustyleet/"
  install -d "\$pkgdir/usr/bin"
  ln -s /opt/rustyleet/RustyLeet "\$pkgdir/usr/bin/rustyleet"
  install -Dm644 "\$srcdir/rustyleet.desktop" "\$pkgdir/usr/share/applications/rustyleet.desktop"
  install -Dm644 "\$srcdir/rustyleet.svg" "\$pkgdir/usr/share/icons/hicolor/scalable/apps/rustyleet.svg"
  install -Dm644 "\$srcdir/LICENSE-MIT" "\$pkgdir/usr/share/licenses/rustyleet/LICENSE-MIT"
  install -Dm644 "\$srcdir/LICENSE-CC-BY-SA-4.0" "\$pkgdir/usr/share/licenses/rustyleet/LICENSE-CC-BY-SA-4.0"
}
PKGBUILD

(
  cd "$BUILD_DIR"
  PKGEXT='.pkg.tar.zst' makepkg --force --nodeps --clean
)

PKG_BUILT="$(find "$BUILD_DIR" -maxdepth 1 -name "rustyleet-${VERSION}-1-${PKG_ARCH}.pkg.tar.zst" -print -quit)"
if [ -z "$PKG_BUILT" ] || [ ! -s "$PKG_BUILT" ]; then
  echo "package_arch: makepkg did not produce rustyleet-${VERSION}-1-${PKG_ARCH}.pkg.tar.zst" >&2
  exit 1
fi

mkdir -p "$DIST_DIR"
PKG_OUT="$DIST_DIR/RustyLeet-${VERSION}-${ARCH}.pkg.tar.zst"
cp "$PKG_BUILT" "$PKG_OUT"

echo "package_arch: wrote $PKG_OUT"
