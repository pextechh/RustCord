#!/bin/sh
# Packs a release build into dist/RustCord-<version>-linux-x86_64.AppImage.
# Run from the repository root after `cargo build --release -p rustcord`,
# with linuxdeploy and its GTK plugin on PATH (or LINUXDEPLOY pointing at it).
set -eu

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name="RustCord-$version-linux-x86_64"
appdir="dist/$name.AppDir"
linuxdeploy=${LINUXDEPLOY:-linuxdeploy}

rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications" \
    "$appdir/usr/share/icons/hicolor/256x256/apps" "$appdir/usr/share/metainfo"
install -m 755 target/release/rustcord "$appdir/usr/bin/rustcord"
install -m 644 apps/rustcord/assets/icon-256.png "$appdir/usr/share/icons/hicolor/256x256/apps/rustcord.png"
install -m 644 packaging/linux/rustcord.desktop "$appdir/usr/share/applications/dev.rustcord.RustCord.desktop"
install -m 644 packaging/linux/dev.rustcord.RustCord.appdata.xml "$appdir/usr/share/metainfo/dev.rustcord.RustCord.appdata.xml"
install -m 644 LICENSE "$appdir/LICENSE"
install -m 644 THIRD_PARTY_NOTICES.md "$appdir/THIRD_PARTY_NOTICES.md"

# AppImage wants the entry, the icon and the program at the AppDir root too.
ln -sf usr/share/applications/dev.rustcord.RustCord.desktop "$appdir/dev.rustcord.RustCord.desktop"
ln -sf usr/share/icons/hicolor/256x256/apps/rustcord.png "$appdir/rustcord.png"

"$linuxdeploy" --appdir "$appdir" \
    --executable "$appdir/usr/bin/rustcord" \
    --desktop-file "$appdir/usr/share/applications/dev.rustcord.RustCord.desktop" \
    --icon-file "$appdir/usr/share/icons/hicolor/256x256/apps/rustcord.png" \
    --plugin gtk --output appimage

built=$(ls -t RustCord-*.AppImage dist/RustCord-*.AppImage 2>/dev/null | head -n 1)
mv -f "$built" "dist/$name.AppImage"
(cd dist && sha256sum "$name.AppImage" > "$name.AppImage.sha256")
rm -rf "$appdir"
echo "dist/$name.AppImage"
