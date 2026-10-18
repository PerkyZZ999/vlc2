#!/usr/bin/env bash
# Runs a command inside a private, invisible KWin Wayland session (virtual
# framebuffer, real GPU), so GUI tests never open windows on the desktop.
# Xwayland is on for programs without a working Wayland path (VLC 3's command
# line player in tests/perf); the app itself stays a Wayland client.
# The command's output is printed when it finishes.
# Usage: tools/headless.sh command [args...]
set -euo pipefail
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
inner="$(printf '%q ' "$@") > $tmp/out 2>&1; echo \$? > $tmp/status"
env -u DISPLAY -u WAYLAND_DISPLAY QT_QPA_PLATFORM=wayland VLC2_HEADLESS=1 \
    dbus-run-session -- kwin_wayland --virtual --xwayland --width 1920 --height 1080 --no-lockscreen \
    --socket "vlc2-headless-$$" --exit-with-session "bash -c $(printf '%q' "$inner")" >/dev/null 2>&1 || true
cat "$tmp/out" 2>/dev/null || true
exit "$(cat "$tmp/status" 2>/dev/null || echo 125)"
