#!/usr/bin/env bash
# Runs the QML unit tests (tst_*.qml) offscreen, cut off from the desktop
# session: no display, no session bus, no portal or platform-theme dialogs.
set -euo pipefail
here="$(dirname "$0")"
mapfile -t no_portals < <(grep -v '^#' "$here/../../tools/no-portals.env")
exec env -u DISPLAY -u WAYLAND_DISPLAY -u XAUTHORITY -u SESSION_MANAGER -u XDG_CURRENT_DESKTOP -u KDE_FULL_SESSION \
    DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent/vlc2-no-bus "${no_portals[@]}" QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen /usr/lib/qt6/bin/qmltestrunner -input "$here"
