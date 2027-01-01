#!/usr/bin/env bash
set -euo pipefail

# Build Linux AppImage, .deb, and .rpm artifacts with the binary and data
# directories beside each other so ContentPaths::resolve finds them.
# Env overrides: VERSION, ARCH, TARGET_DIR, DIST_DIR, DSA_APP_BIN,
# APPIMAGETOOL, APPIMAGETOOL_URL.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT"

VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' crates/dsa-app/Cargo.toml | head -n1)}"
if [ -z "$VERSION" ]; then
  echo "package_linux: could not determine version; set VERSION=<semver>" >&2
  exit 1
fi

ARCH="${ARCH:-$(uname -m)}"
case "$ARCH" in
  x86_64|amd64)
    ARCH="x86_64"
    DEB_ARCH="amd64"
    RPM_ARCH="x86_64"
    APPIMAGE_ARCH="x86_64"
    ;;
  aarch64|arm64)
    ARCH="aarch64"
    DEB_ARCH="arm64"
    RPM_ARCH="aarch64"
    APPIMAGE_ARCH="aarch64"
    ;;
  *)
    DEB_ARCH="$ARCH"
    RPM_ARCH="$ARCH"
    APPIMAGE_ARCH="$ARCH"
    ;;
esac

TARGET_DIR="${TARGET_DIR:-target}"
DIST_DIR="${DIST_DIR:-dist}"
BIN="${DSA_APP_BIN:-$TARGET_DIR/release/dsa-app}"

if [ ! -x "$BIN" ]; then
  echo "package_linux: missing release binary $BIN; run: cargo build --release -p dsa-app" >&2
  exit 1
fi
for dir in content snippets sheet assets icons; do
  if [ ! -d "$dir" ]; then
    echo "package_linux: missing data directory: $dir" >&2
    exit 1
  fi
done

missing=()
for tool in dpkg-deb rpmbuild; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    missing+=("$tool")
  fi
done
if [ "${#missing[@]}" -gt 0 ]; then
  echo "package_linux: missing required tools: ${missing[*]}" >&2
  echo "  Debian/Ubuntu: sudo apt-get install -y dpkg-dev rpm fakeroot file desktop-file-utils wget" >&2
  echo "  Fedora: sudo dnf install -y dpkg rpm-build file desktop-file-utils wget" >&2
  exit 1
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/rustyleet-linux-pkg-XXXXXX")"
cleanup() {
  rm -rf "$WORK"
}
trap cleanup EXIT

mkdir -p "$DIST_DIR"
APP_NAME="RustyLeet-$VERSION-$ARCH"
APPIMAGE_OUT="$DIST_DIR/$APP_NAME.AppImage"
DEB_OUT="$DIST_DIR/$APP_NAME.deb"
RPM_OUT="$DIST_DIR/$APP_NAME.rpm"
DESKTOP_ICON="assets/brand/rustyleet-logo.svg"
if [ ! -f "$DESKTOP_ICON" ]; then
  echo "package_linux: missing brand icon $DESKTOP_ICON" >&2
  exit 1
fi

install_payload() {
  local dest="$1"
  mkdir -p "$dest"
  cp "$BIN" "$dest/RustyLeet"
  chmod +x "$dest/RustyLeet"
  for dir in content snippets sheet assets icons; do
    cp -R "$dir" "$dest/"
  done
  for required in \
    "$dest/RustyLeet" \
    "$dest/content/curriculum.json" \
    "$dest/snippets" \
    "$dest/sheet/problems.json" \
    "$dest/assets" \
    "$dest/icons/svg"; do
    if [ ! -e "$required" ]; then
      echo "package_linux: missing bundled resource: $required" >&2
      exit 1
    fi
  done
}

write_desktop() {
  local path="$1"
  local exec_path="$2"
  cat > "$path" <<DESKTOP
[Desktop Entry]
Type=Application
Name=RustyLeet
Comment=Offline-first DSA learning desktop app
Exec=$exec_path
Icon=rustyleet
Terminal=false
Categories=Education;
DESKTOP
}

validate_desktop() {
  local path="$1"
  if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "$path"
  fi
}

# --- AppImage -------------------------------------------------------------
APPDIR="$WORK/RustyLeet.AppDir"
mkdir -p "$APPDIR/usr/bin"
install_payload "$APPDIR/usr/bin"
cat > "$APPDIR/AppRun" <<'APPRUN'
#!/bin/sh
set -eu
HERE="${APPDIR:-$(dirname "$(readlink -f "$0")")}"
export DSA_CONTENT_DIR="$HERE/usr/bin"
exec "$HERE/usr/bin/RustyLeet" "$@"
APPRUN
chmod +x "$APPDIR/AppRun"
write_desktop "$APPDIR/rustyleet.desktop" "RustyLeet"
validate_desktop "$APPDIR/rustyleet.desktop"
if command -v rsvg-convert >/dev/null 2>&1; then
  rsvg-convert -w 256 -h 256 "$DESKTOP_ICON" -o "$APPDIR/rustyleet.png"
  cp "$APPDIR/rustyleet.png" "$APPDIR/.DirIcon"
else
  cp "$DESKTOP_ICON" "$APPDIR/rustyleet.svg"
  cp "$DESKTOP_ICON" "$APPDIR/.DirIcon"
fi

APPIMAGETOOL="${APPIMAGETOOL:-}"
if [ -z "$APPIMAGETOOL" ]; then
  if command -v appimagetool >/dev/null 2>&1; then
    APPIMAGETOOL="$(command -v appimagetool)"
  else
    if [ "$APPIMAGE_ARCH" != "x86_64" ] && [ -z "${APPIMAGETOOL_URL:-}" ]; then
      echo "package_linux: no pinned prebuilt appimagetool for $APPIMAGE_ARCH; set APPIMAGETOOL or APPIMAGETOOL_URL" >&2
      exit 1
    fi
    APPIMAGETOOL="$WORK/appimagetool-$APPIMAGE_ARCH.AppImage"
    APPIMAGETOOL_URL="${APPIMAGETOOL_URL:-https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-$APPIMAGE_ARCH.AppImage}"
    echo "package_linux: downloading appimagetool from $APPIMAGETOOL_URL" >&2
    if command -v wget >/dev/null 2>&1; then
      wget -q -O "$APPIMAGETOOL" "$APPIMAGETOOL_URL"
    elif command -v curl >/dev/null 2>&1; then
      curl -fL --retry 3 -o "$APPIMAGETOOL" "$APPIMAGETOOL_URL"
    else
      echo "package_linux: appimagetool not found and neither wget nor curl is available" >&2
      exit 1
    fi
    chmod +x "$APPIMAGETOOL"
    # Extract instead of mounting with FUSE so containers and minimal CI runners work.
    ( cd "$WORK" && "$APPIMAGETOOL" --appimage-extract >/dev/null )
    APPIMAGETOOL="$WORK/squashfs-root/AppRun"
  fi
fi
if [ ! -x "$APPIMAGETOOL" ]; then
  echo "package_linux: appimagetool is not executable: $APPIMAGETOOL" >&2
  exit 1
fi
ARCH="$APPIMAGE_ARCH" "$APPIMAGETOOL" "$APPDIR" "$APPIMAGE_OUT"

# --- .deb -----------------------------------------------------------------
DEB_ROOT="$WORK/deb-root"
mkdir -p \
  "$DEB_ROOT/DEBIAN" \
  "$DEB_ROOT/usr/bin" \
  "$DEB_ROOT/usr/share/applications" \
  "$DEB_ROOT/usr/share/icons/hicolor/scalable/apps"
install_payload "$DEB_ROOT/opt/rustyleet"
ln -s /opt/rustyleet/RustyLeet "$DEB_ROOT/usr/bin/rustyleet"
write_desktop "$DEB_ROOT/usr/share/applications/rustyleet.desktop" "/opt/rustyleet/RustyLeet"
validate_desktop "$DEB_ROOT/usr/share/applications/rustyleet.desktop"
cp "$DESKTOP_ICON" "$DEB_ROOT/usr/share/icons/hicolor/scalable/apps/rustyleet.svg"
INSTALLED_SIZE="$(du -sk "$DEB_ROOT/opt/rustyleet" | cut -f1)"
cat > "$DEB_ROOT/DEBIAN/control" <<CONTROL
Package: rustyleet
Version: $VERSION
Section: education
Priority: optional
Architecture: $DEB_ARCH
Maintainer: RustyLeet <noreply@rustyleet.dev>
Installed-Size: $INSTALLED_SIZE
Description: Offline-first native desktop app for learning DSA deeply
 RustyLeet pairs reasoning-first lessons and interactive visualizers with
 local code execution for C++20, C17, Python 3.12+, and Java.
CONTROL
if dpkg-deb --help 2>&1 | grep -q -- '--root-owner-group'; then
  dpkg-deb --build --root-owner-group "$DEB_ROOT" "$DEB_OUT"
else
  if ! command -v fakeroot >/dev/null 2>&1; then
    echo "package_linux: dpkg-deb lacks --root-owner-group and fakeroot is unavailable" >&2
    exit 1
  fi
  fakeroot dpkg-deb --build "$DEB_ROOT" "$DEB_OUT"
fi

# --- .rpm -----------------------------------------------------------------
RPM_TOP="$WORK/rpmbuild"
mkdir -p "$RPM_TOP/BUILD" "$RPM_TOP/RPMS" "$RPM_TOP/SOURCES" "$RPM_TOP/SPECS" "$RPM_TOP/SRPMS"
RPM_STAGE="$WORK/rpm-stage"
mkdir -p \
  "$RPM_STAGE/usr/bin" \
  "$RPM_STAGE/usr/share/applications" \
  "$RPM_STAGE/usr/share/icons/hicolor/scalable/apps"
install_payload "$RPM_STAGE/opt/rustyleet"
ln -s /opt/rustyleet/RustyLeet "$RPM_STAGE/usr/bin/rustyleet"
write_desktop "$RPM_STAGE/usr/share/applications/rustyleet.desktop" "/opt/rustyleet/RustyLeet"
validate_desktop "$RPM_STAGE/usr/share/applications/rustyleet.desktop"
cp "$DESKTOP_ICON" "$RPM_STAGE/usr/share/icons/hicolor/scalable/apps/rustyleet.svg"
TGZ_ROOT="$WORK/rpm-tgz/rustyleet-$VERSION"
mkdir -p "$TGZ_ROOT"
cp -a "$RPM_STAGE/." "$TGZ_ROOT/"
tar -C "$WORK/rpm-tgz" -czf "$RPM_TOP/SOURCES/rustyleet-$VERSION.tar.gz" "rustyleet-$VERSION"
cat > "$RPM_TOP/SPECS/rustyleet.spec" <<SPEC
%global debug_package %{nil}
%global _enable_debug_packages 0
%global __debug_install_post %{nil}

Name: rustyleet
Version: $VERSION
Release: 1
Summary: Offline-first native desktop app for learning DSA deeply
License: MIT AND CC-BY-SA-4.0
BuildArch: $RPM_ARCH
Source0: rustyleet-$VERSION.tar.gz

%description
RustyLeet pairs reasoning-first lessons and interactive visualizers with local
code execution for C++20, C17, Python 3.12+, and Java.

%prep
%setup -q

%build

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a opt usr %{buildroot}/

%files
%defattr(-,root,root,-)
/opt/rustyleet
/usr/bin/rustyleet
/usr/share/applications/rustyleet.desktop
/usr/share/icons/hicolor/scalable/apps/rustyleet.svg
SPEC
rpmbuild --define "_topdir $RPM_TOP" --define "_build_id_links none" -bb "$RPM_TOP/SPECS/rustyleet.spec"
RPM_BUILT="$(find "$RPM_TOP/RPMS" -name "rustyleet-$VERSION-1.*.rpm" -print -quit)"
if [ -z "$RPM_BUILT" ]; then
  echo "package_linux: rpmbuild did not produce an rpm under $RPM_TOP/RPMS" >&2
  exit 1
fi
cp "$RPM_BUILT" "$RPM_OUT"

for artifact in "$APPIMAGE_OUT" "$DEB_OUT" "$RPM_OUT"; do
  if [ ! -s "$artifact" ]; then
    echo "package_linux: missing artifact $artifact" >&2
    exit 1
  fi
done

echo "package_linux: wrote $APPIMAGE_OUT"
echo "package_linux: wrote $DEB_OUT"
echo "package_linux: wrote $RPM_OUT"
