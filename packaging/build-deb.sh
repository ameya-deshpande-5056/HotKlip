#!/bin/bash
# Script to build a Debian package (.deb) for HotKlip
# Enforces strict 755/644 file permissions and safe maintainer scripts.

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "${SCRIPT_DIR}")"
BUILD_DIR="${PROJECT_DIR}/target/debian_pkg"
DEB_NAME="hotklip_0.1.0_amd64.deb"

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

echo "Building HotKlip release binaries..."
cd "${PROJECT_DIR}"
cargo build --release

echo "Preparing Debian package directory..."
rm -rf "${BUILD_DIR}"
mkdir -p "${BUILD_DIR}/DEBIAN"
mkdir -p "${BUILD_DIR}/opt/hotklip"
mkdir -p "${BUILD_DIR}/usr/share/applications"
mkdir -p "${BUILD_DIR}/etc/xdg/autostart"
mkdir -p "${BUILD_DIR}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${BUILD_DIR}/usr/share/dbus-1/services"

# Copy maintainer scripts
cp "${PROJECT_DIR}/packaging/debian/control" "${BUILD_DIR}/DEBIAN/control"
cp "${PROJECT_DIR}/packaging/debian/prerm" "${BUILD_DIR}/DEBIAN/prerm"
cp "${PROJECT_DIR}/packaging/debian/postrm" "${BUILD_DIR}/DEBIAN/postrm"

# Create clean postinst maintainer script (Icon cache update only, NO gsettings/dconf calls)
cat << 'EOF' > "${BUILD_DIR}/DEBIAN/postinst"
#!/bin/sh
set -e
if [ -x /usr/bin/gtk-update-icon-cache ]; then
    gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor 2>/dev/null || true
fi
echo "HotKlip installed successfully. Executable location: /opt/hotklip/hotklip --show"
exit 0
EOF

# Copy binaries
cp "${PROJECT_DIR}/target/release/hotklip" "${BUILD_DIR}/opt/hotklip/"
cp "${PROJECT_DIR}/target/release/hotklip-daemon" "${BUILD_DIR}/opt/hotklip/"
ln -sf "/opt/hotklip/hotklip" "${BUILD_DIR}/opt/hotklip/hotklip-ui"

# Copy desktop and icon files
cp "${PROJECT_DIR}/data/hotklip.desktop" "${BUILD_DIR}/usr/share/applications/"
cp "${PROJECT_DIR}/data/hotklip-autostart.desktop" "${BUILD_DIR}/etc/xdg/autostart/hotklip.desktop"
cp "${PROJECT_DIR}/data/icons/hotklip.svg" "${BUILD_DIR}/usr/share/icons/hicolor/scalable/apps/hotklip.svg"
cp "${PROJECT_DIR}/data/com.hotklip.Daemon.service" "${BUILD_DIR}/usr/share/dbus-1/services/"

# ─── Permission & Safety Validation ──────────────────────────────────────
echo "Validating file permissions..."

# Maintainer scripts permissions: 755
chmod 755 "${BUILD_DIR}/DEBIAN/control"
chmod 755 "${BUILD_DIR}/DEBIAN/postinst"
chmod 755 "${BUILD_DIR}/DEBIAN/prerm"
chmod 755 "${BUILD_DIR}/DEBIAN/postrm"

# Executable binaries permissions: 755
chmod 755 "${BUILD_DIR}/opt/hotklip/hotklip"
chmod 755 "${BUILD_DIR}/opt/hotklip/hotklip-daemon"

# Desktop entries & assets permissions: 644
chmod 644 "${BUILD_DIR}/usr/share/applications/hotklip.desktop"
chmod 644 "${BUILD_DIR}/etc/xdg/autostart/hotklip.desktop"
chmod 644 "${BUILD_DIR}/usr/share/icons/hicolor/scalable/apps/hotklip.svg"
chmod 644 "${BUILD_DIR}/usr/share/dbus-1/services/com.hotklip.Daemon.service"

# Ensure directories have 755 permissions
find "${BUILD_DIR}" -type d -exec chmod 755 {} +

# Fail build if any world-writable regular files exist
if [ $(find "${BUILD_DIR}" -type f -perm -0002 | wc -l) -gt 0 ]; then
    echo "ERROR: Found world-writable files in package payload!"
    exit 1
fi


echo "  ✓ Executables: 755"
echo "  ✓ Data/Icons/Desktops: 644"
echo "  ✓ Maintainer scripts: 755"
echo "  ✓ No world-writable files present"

# Verify no gsettings or dconf calls in maintainer scripts
if grep -q -E "gsettings|dconf" "${BUILD_DIR}/DEBIAN/"*; then
    echo "ERROR: Maintainer scripts contain unsafe gsettings or dconf calls!"
    exit 1
fi
echo "  ✓ Zero gsettings/dconf calls verified in package maintainer scripts"

# Build .deb
echo "Building .deb package..."
dpkg-deb --build "${BUILD_DIR}" "${PROJECT_DIR}/target/${DEB_NAME}"

echo "=============================================="
echo "Package created at: ${PROJECT_DIR}/target/${DEB_NAME}"
echo "=============================================="
