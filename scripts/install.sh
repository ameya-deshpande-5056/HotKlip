#!/bin/bash
# HotKlip Install Script
# Installs application binaries, desktop entry, autostart, and icons safely.
# NOTE: HotKlip NEVER modifies desktop keybindings or dconf/gsettings schemas.

set -e

APP_NAME="hotklip"
INSTALL_DIR="/opt/${APP_NAME}"
DESKTOP_DIR="${HOME}/.local/share/applications"
AUTOSTART_DIR="${HOME}/.config/autostart"
ICON_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"
DATA_DIR="${HOME}/.local/share/${APP_NAME}"
LOG_DIR="${DATA_DIR}/logs"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "${SCRIPT_DIR}")"

echo "══════════════════════════════════════════════"
echo "  HotKlip — Clipboard History Manager"
echo "  Installation Script"
echo "══════════════════════════════════════════════"
echo

echo "[0/5] Stopping running HotKlip processes..."
pkill -x hotklip-daemon 2>/dev/null || true
pkill -x hotklip 2>/dev/null || true
pkill -x hotklip-ui 2>/dev/null || true

echo "Building HotKlip release binaries..."
cd "${PROJECT_DIR}"
cargo build --release
echo "Build complete."
echo

echo "[1/5] Creating installation directory..."
sudo mkdir -p "${INSTALL_DIR}"
sudo cp "${PROJECT_DIR}/target/release/hotklip-daemon" "${INSTALL_DIR}/"
sudo cp "${PROJECT_DIR}/target/release/hotklip" "${INSTALL_DIR}/"
sudo chmod 755 "${INSTALL_DIR}/hotklip-daemon"
sudo chmod 755 "${INSTALL_DIR}/hotklip"
sudo ln -sf "${INSTALL_DIR}/hotklip" "${INSTALL_DIR}/hotklip-ui"
sudo install -D -m 644 "${PROJECT_DIR}/data/com.hotklip.Daemon.service" \
    /usr/share/dbus-1/services/com.hotklip.Daemon.service

echo "[2/5] Installing desktop entry..."
mkdir -p "${DESKTOP_DIR}"
cp "${PROJECT_DIR}/data/hotklip.desktop" "${DESKTOP_DIR}/"
chmod 644 "${DESKTOP_DIR}/hotklip.desktop"

echo "[3/5] Installing autostart entry..."
mkdir -p "${AUTOSTART_DIR}"
cp "${PROJECT_DIR}/data/hotklip-autostart.desktop" "${AUTOSTART_DIR}/"
chmod 644 "${AUTOSTART_DIR}/hotklip-autostart.desktop"

echo "[4/5] Installing application icon..."
mkdir -p "${ICON_DIR}"
cp "${PROJECT_DIR}/data/icons/hotklip.svg" "${ICON_DIR}/hotklip.svg"
chmod 644 "${ICON_DIR}/hotklip.svg"
gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" 2>/dev/null || true

echo "[5/5] Creating user data and log directories..."
mkdir -p "${DATA_DIR}/cache/images"
mkdir -p "${DATA_DIR}/cache/previews"
mkdir -p "${LOG_DIR}"

echo
echo "══════════════════════════════════════════════"
echo "  Installation complete!"
echo ""
echo "  • Daemon autostarts on user login: ${INSTALL_DIR}/hotklip-daemon"
echo "  • Manual keyboard shortcut setup (Optional):"
echo "    In Cinnamon/GNOME Settings -> Keyboard -> Custom Shortcuts:"
echo "    Name:    HotKlip Clipboard"
echo "    Command: /opt/hotklip/hotklip --show"
echo "    Shortcut: Super+V"
echo ""
echo "  • To start the daemon now:"
echo "    ${INSTALL_DIR}/hotklip-daemon &"
echo "══════════════════════════════════════════════"
