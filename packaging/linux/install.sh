#!/bin/sh
# Install OpenRevo for Linux (system-wide).
# Build the release binaries first:
#   pnpm build
#   cd src-tauri && cargo build --release --features custom-protocol -p open-revo
#   cargo build --release -p openrevo-core --bin openrevo-ec-daemon
set -eu

if [ "$(id -u)" -ne 0 ]; then
    echo "run as root: sudo $0" >&2
    exit 1
fi

ROOT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
APP="$ROOT_DIR/src-tauri/target/release/open-revo"
DAEMON="$ROOT_DIR/src-tauri/target/release/openrevo-ec-daemon"

if [ ! -x "$APP" ] || [ ! -x "$DAEMON" ]; then
    echo "release binaries not found." >&2
    echo "build them first:" >&2
    echo "  pnpm build" >&2
    echo "  cd src-tauri && cargo build --release --features custom-protocol -p open-revo" >&2
    echo "  cargo build --release -p openrevo-core --bin openrevo-ec-daemon" >&2
    exit 1
fi

install -Dm755 "$APP" /usr/local/bin/open-revo
install -Dm755 "$DAEMON" /usr/local/bin/openrevo-ec-daemon
install -Dm644 "$ROOT_DIR/packaging/linux/openrevo-ec-daemon.service" \
    /etc/systemd/system/openrevo-ec-daemon.service
install -Dm644 "$ROOT_DIR/packaging/linux/openrevo.desktop" \
    /usr/share/applications/openrevo.desktop
install -Dm644 "$ROOT_DIR/src-tauri/icons/icon.png" \
    /usr/share/icons/hicolor/512x512/apps/openrevo.png

if ! getent group openrevo >/dev/null 2>&1; then
    groupadd --system openrevo
fi
if [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
    usermod -aG openrevo "$SUDO_USER"
fi

systemctl daemon-reload
systemctl enable --now openrevo-ec-daemon.service

echo "OpenRevo installed."
echo "If your user was just added to the openrevo group, log out and back in."
echo "Then run: open-revo"
echo "Daemon status: systemctl status openrevo-ec-daemon"
