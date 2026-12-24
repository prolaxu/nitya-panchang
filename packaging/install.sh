#!/bin/sh
# Builds the app and adds it to this user's menu. Nothing needs root.
set -eu
cd "$(dirname "$0")/.."
cargo build --release
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 target/release/nitya-panchang "$HOME/.local/bin/nitya-panchang"
install -Dm644 ui/assets/icon.png "$data/icons/hicolor/256x256/apps/nitya-panchang.png"
mkdir -p "$data/applications"
# The full path, since a desktop may not look in ~/.local/bin.
sed "s|^Exec=.*|Exec=\"$HOME/.local/bin/nitya-panchang\"|" packaging/nitya-panchang.desktop \
    > "$data/applications/nitya-panchang.desktop"
echo "Installed. Look for Nitya Panchang in the menu."
