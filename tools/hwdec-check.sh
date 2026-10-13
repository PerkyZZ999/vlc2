#!/usr/bin/env bash
# Plays each file in vlc2 for a few seconds and prints mpv's decode statistics.
# Usage: tools/hwdec-check.sh [-t seconds] file...   (env VLC2_HWDEC overrides the hwdec setting)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
[[ -n "${VLC2_HEADLESS:-}" ]] || exec "$root/tools/headless.sh" "$0" "$@"
secs=8
if [[ "${1:-}" == -t ]]; then secs="$2"; shift 2; fi
sock="$(mktemp -u "${XDG_RUNTIME_DIR:-/tmp}/vlc2-mpv-XXXXXX.sock")"

prop() {
    printf '{"command":["get_property","%s"]}\n' "$1" | socat - "UNIX-CONNECT:$sock" | sed -E 's/.*"data":"?([^",}]*)"?.*/\1/'
}

for file in "$@"; do
    VLC2_MPV_IPC="$sock" "$root/target/debug/vlc2" "$file" >/dev/null 2>&1 &
    pid=$!
    sleep "$secs"
    printf '%s\n' "$(basename "$file")"
    for p in hwdec-current video-params/hw-pixelformat video-params/w video-params/h container-fps \
        estimated-vf-fps time-pos frame-drop-count decoder-frame-drop-count vo-delayed-frame-count; do
        printf '  %-28s %s\n' "$p" "$(prop "$p")"
    done
    kill "$pid"
    wait "$pid" 2>/dev/null || true
    rm -f "$sock"
done
