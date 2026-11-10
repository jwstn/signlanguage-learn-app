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
for pair in "512:signlanguage-learn.png" "256:signlanguage-learn-256.png"; do
    size=${pair%%:*}
    file=${pair#*:}
    install -Dm644 "$root/packaging/$file" \
        "$prefix/share/icons/hicolor/${size}x${size}/apps/signlanguage-learn.png"
done

mkdir -p "$prefix/share/applications"
escaped=${bin//&/\\&}
sed "s|@BIN@|$escaped|g" "$root/packaging/signlanguage-learn.desktop" \
    > "$prefix/share/applications/signlanguage-learn.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Installed $bin"
echo "Desktop entry: $prefix/share/applications/signlanguage-learn.desktop"
