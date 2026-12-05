#!/usr/bin/env bash
set -euo pipefail

BIN_SRC="$(dirname "$0")/target/release/rustcord"
if [[ ! -f "$BIN_SRC" ]]; then
    echo "Release ikilisi bulunamadı, derleniyor..."
    cargo build --release -p rustcord
fi

INSTALL_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"

mkdir -p "$INSTALL_DIR" "$APP_DIR"
cp "$BIN_SRC" "$INSTALL_DIR/rustcord"
chmod +x "$INSTALL_DIR/rustcord"

cat > "$APP_DIR/rustcord.desktop" <<EOF
[Desktop Entry]
Name=RustCord
Comment=Yerel ve hızlı Discord masaüstü istemcisi
Exec=$INSTALL_DIR/rustcord
Type=Application
Categories=Network;InstantMessaging;
Terminal=false
EOF

DESKTOP_DIR="$(command -v xdg-user-dir >/dev/null 2>&1 && xdg-user-dir DESKTOP || true)"
if [[ -z "$DESKTOP_DIR" || "$DESKTOP_DIR" == "$HOME" ]]; then
    if [[ -d "$HOME/Masaüstü" ]]; then
        DESKTOP_DIR="$HOME/Masaüstü"
    else
        DESKTOP_DIR="$HOME/Desktop"
        mkdir -p "$DESKTOP_DIR"
    fi
fi
cp "$APP_DIR/rustcord.desktop" "$DESKTOP_DIR/rustcord.desktop"
chmod +x "$DESKTOP_DIR/rustcord.desktop"
echo "Masaüstü kısayolu oluşturuldu: $DESKTOP_DIR/rustcord.desktop"

echo "RustCord kuruldu: $INSTALL_DIR/rustcord"
echo "Uygulama menüsü kısayolu oluşturuldu: $APP_DIR/rustcord.desktop"
