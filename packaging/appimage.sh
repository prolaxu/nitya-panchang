#!/bin/sh
# Packs target/release/nitya-panchang as an AppImage in dist/. `APPIMAGETOOL` is
# the tool from github.com/AppImage/appimagetool.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
dir=target/AppDir
rm -rf "$dir"
install -Dm755 target/release/nitya-panchang "$dir/usr/bin/nitya-panchang"
install -Dm644 packaging/nitya-panchang.desktop "$dir/usr/share/applications/nitya-panchang.desktop"
install -Dm644 ui/assets/icon.png "$dir/usr/share/icons/hicolor/256x256/apps/nitya-panchang.png"
install -Dm644 LICENSE "$dir/usr/share/doc/nitya-panchang/LICENSE"
install -Dm644 NOTICE "$dir/usr/share/doc/nitya-panchang/NOTICE"
ln -s usr/share/applications/nitya-panchang.desktop "$dir/nitya-panchang.desktop"
ln -s usr/share/icons/hicolor/256x256/apps/nitya-panchang.png "$dir/nitya-panchang.png"
ln -s nitya-panchang.png "$dir/.DirIcon"
ln -s usr/bin/nitya-panchang "$dir/AppRun"
mkdir -p dist
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$dir" "dist/Nitya-Panchang-$version-linux-x86_64.AppImage"
