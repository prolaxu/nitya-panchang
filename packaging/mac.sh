#!/bin/sh
# On a Mac: one app for both kinds of processor, in a .dmg in dist/. It is signed
# without a certificate, which Apple silicon needs to run it at all.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=11.0
cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin
app="target/dmg/Nitya Panchang.app"
rm -rf target/dmg
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" dist
lipo -create -output "$app/Contents/MacOS/nitya-panchang" \
    target/aarch64-apple-darwin/release/nitya-panchang target/x86_64-apple-darwin/release/nitya-panchang
cp packaging/icon.icns LICENSE NOTICE "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Nitya Panchang</string>
    <key>CFBundleDisplayName</key><string>Nitya Panchang</string>
    <key>CFBundleIdentifier</key><string>io.github.prolaxu.nitya-panchang</string>
    <key>CFBundleExecutable</key><string>nitya-panchang</string>
    <key>CFBundleIconFile</key><string>icon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
P
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications target/dmg/Applications
hdiutil create -volname "Nitya Panchang" -srcfolder target/dmg -ov -format UDZO "dist/Nitya-Panchang-$version-mac-universal.dmg"
