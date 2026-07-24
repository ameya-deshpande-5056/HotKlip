#!/bin/bash
# HotKlip Uninstall Script
# Safely removes installed application files without modifying system schemas or resetting dconf.

set -e

APP_NAME="hotklip"
INSTALL_DIR="/opt/${APP_NAME}"
DESKTOP_DIR="${HOME}/.local/share/applications"
AUTOSTART_DIR="${HOME}/.config/autostart"
ICON_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"
DBUS_SERVICE="/usr/share/dbus-1/services/com.hotklip.Daemon.service"
DATA_DIR="${HOME}/.local/share/${APP_NAME}"
CONFIG_DIR="${HOME}/.config/${APP_NAME}"

PURGE=false
if [ "$1" = "--purge" ]; then
    PURGE=true
fi

echo "══════════════════════════════════════════════"
echo "  HotKlip — Uninstalling..."
echo "══════════════════════════════════════════════"
echo

echo "[1/4] Stopping running HotKlip processes..."
pkill -x hotklip-daemon 2>/dev/null || true
pkill -x hotklip 2>/dev/null || true
pkill -x hotklip-ui 2>/dev/null || true

echo "[2/4] Removing installation directory..."
if [ -d "${INSTALL_DIR}" ]; then
    sudo rm -rf "${INSTALL_DIR}"
fi
sudo rm -f "${DBUS_SERVICE}"

echo "[3/4] Removing desktop and autostart entries..."
rm -f "${DESKTOP_DIR}/hotklip.desktop"
rm -f "${AUTOSTART_DIR}/hotklip-autostart.desktop"

echo "[4/4] Removing icons..."
rm -f "${ICON_DIR}/hotklip.svg"
gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" 2>/dev/null || true

if [ "${PURGE}" = true ]; then
    echo "Purging user data..."
    rm -rf "${DATA_DIR}"
    rm -rf "${CONFIG_DIR}"
    echo "  ✓ User data removed from ${DATA_DIR}"
fi

echo
echo "══════════════════════════════════════════════"
echo "  Uninstall complete."
if [ "${PURGE}" = false ]; then
    echo ""
    echo "  Note: User history data is preserved at:"
    echo "  ${DATA_DIR}"
    echo ""
    echo "  To completely remove user data, re-run with:"
    echo "    ./scripts/uninstall.sh --purge"
    echo "  or run: hotklip --purge-data"
fi
echo "══════════════════════════════════════════════"
