#!/usr/bin/env bash
# Install the release build for the current user, or under PREFIX=/usr/local with sudo.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
prefix=${PREFIX:-$HOME/.local}
bin="$prefix/bin/signlanguage-learn"
release="$root/target/release/signlanguage-learn"

if [[ ! -x "$release" ]]; then
    echo "No release binary at $release — run: cargo build --release" >&2
    exit 1
fi

install -Dm755 "$release" "$bin"
install -Dm644 "$root/packaging/signlanguage-learn.png" \
    "$prefix/share/icons/hicolor/512x512/apps/signlanguage-learn.png"
install -Dm644 "$root/packaging/signlanguage-learn-256.png" \
    "$prefix/share/icons/hicolor/256x256/apps/signlanguage-learn.png"

mkdir -p "$prefix/share/applications"
sed "s|@BIN@|$bin|g" "$root/packaging/signlanguage-learn.desktop" \
    > "$prefix/share/applications/signlanguage-learn.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Installed $bin"
echo "Desktop entry: $prefix/share/applications/signlanguage-learn.desktop"
