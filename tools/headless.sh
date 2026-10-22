#!/usr/bin/env bash
# Runs a command inside a private, invisible KWin Wayland session (virtual
# framebuffer, real GPU), so GUI tests never open windows on the desktop.
# Xwayland is on for programs without a working Wayland path (VLC 3's command
# line player in tests/perf); the app itself stays a Wayland client.
#
# Sealed from the real session (after the 2026-10-22 incident, where a test's
# folder dialog started xdg-desktop-portal-kde, which crash-looped and flooded
# the real desktop's crash handler):
# - bwrap hides the real runtime dir (session bus, Wayland socket) and the X11
#   sockets; the test gets its own XDG_RUNTIME_DIR, bus and compositor;
# - the environment is rebuilt from a short allow list (no DISPLAY, desktop or
#   session variables leak in);
# - the private bus can start only the accessibility bus: no portal, secret
#   service or KDE daemon; Qt uses its own dialogs (no platform theme, no
#   portal); KCrash is off, so nothing calls the desktop's crash dialog;
# - tools/headless_guard.py checks all of this inside, before the command, and
#   aborts (exit 97) if anything real is reachable.
# The command's output is printed when it finishes.
# VLC2_HEADLESS_RUNTIME, when set, is the private runtime dir to use (it must
# not be the real one), so a caller outside can reach sockets the app makes.
# Usage: tools/headless.sh command [args...]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
command -v bwrap >/dev/null || { echo "headless: bwrap is needed to seal the test session" >&2; exit 97; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
real_runtime="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
real_bus="${DBUS_SESSION_BUS_ADDRESS:-unix:path=$real_runtime/bus}"
real_wayland="$real_runtime/${WAYLAND_DISPLAY:-wayland-0}"
real_display="${DISPLAY:-}"
runtime="${VLC2_HEADLESS_RUNTIME:-$tmp/run}"
mkdir -p "$runtime" "$tmp/services"
chmod 700 "$runtime"
[[ "$(realpath "$runtime")/" != "$(realpath "$real_runtime")/"* ]] || { echo "headless: VLC2_HEADLESS_RUNTIME is in the real runtime dir" >&2; exit 97; }
[[ -f /usr/share/dbus-1/services/org.a11y.Bus.service ]] && cp /usr/share/dbus-1/services/org.a11y.Bus.service "$tmp/services/"
cat > "$tmp/bus.conf" <<CONF
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <keep_umask/>
  <listen>unix:path=$runtime/bus</listen>
  <servicedir>$tmp/services</servicedir>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
CONF

keep=()
while IFS='=' read -r name _; do
    [[ "$name" =~ ^(HOME|USER|LOGNAME|PATH|SHELL|LANG|LANGUAGE|LC_[A-Z]+|TERM|TZ|XDG_(CONFIG|DATA|CACHE|STATE)_HOME|VLC2_[A-Z0-9_]+|QT_FORCE_STDERR_LOGGING|NO_PROXY|no_proxy|CARGO_[A-Z_]+|RUSTUP_[A-Z_]+|RUST_[A-Z_]+)$ ]] && keep+=("$name=${!name}")
done < <(env)
sealed=("${keep[@]}" XDG_RUNTIME_DIR="$runtime" QT_QPA_PLATFORM=wayland VLC2_HEADLESS=1
    QT_QPA_PLATFORMTHEME=vlc2-none QT_NO_XDG_DESKTOP_PORTAL=1 GTK_USE_PORTAL=0 KDE_DEBUG=1 KCRASH_AUTO_RESTARTED=1
    VLC2_GUARD_REAL_RUNTIME="$real_runtime" VLC2_GUARD_REAL_BUS="$real_bus" VLC2_GUARD_REAL_WAYLAND="$real_wayland"
    VLC2_GUARD_REAL_DISPLAY="$real_display")

inner="python3 $(printf '%q' "$root/tools/headless_guard.py") > $tmp/out 2>&1 || { echo 97 > $tmp/status; exit; }; $(printf '%q ' "$@") >> $tmp/out 2>&1; echo \$? > $tmp/status"
env -i "${sealed[@]}" bwrap --dev-bind / / --tmpfs "$real_runtime" --tmpfs /tmp/.X11-unix --bind "$tmp" "$tmp" --die-with-parent \
    dbus-run-session --config-file="$tmp/bus.conf" -- kwin_wayland --virtual --xwayland --width 1920 --height 1080 --no-lockscreen \
    --socket "vlc2-headless-$$" --exit-with-session "bash -c $(printf '%q' "$inner")" >/dev/null 2>&1 || true
cat "$tmp/out" 2>/dev/null || true
exit "$(cat "$tmp/status" 2>/dev/null || echo 125)"
