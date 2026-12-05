#!/usr/bin/env bash
# Plays each file in vlc2 for a few seconds and prints mpv's decode statistics.
# Usage: tools/hwdec-check.sh [-t seconds] file...   (env VLC2_HWDEC overrides the hwdec setting)
# It keeps the user's own settings on purpose, so that their hardware decoding choice applies.
set -euo pipefail
. "$(dirname "$0")/../tests/lib.sh"
build_app
secs=8
if [[ "${1:-}" == -t ]]; then secs="$2"; shift 2; fi
sock="$(mktemp -u "${XDG_RUNTIME_DIR:-/tmp}/vlc2-mpv-XXXXXX.sock")"

for file in "$@"; do
    VLC2_MPV_IPC="$sock" "$bin" --no-onboarding "$file" >/dev/null 2>&1 &
    pid=$!
    sleep "$secs"
    printf '%s\n' "$(basename "$file")"
    for p in hwdec-current video-params/hw-pixelformat video-params/w video-params/h container-fps \
        estimated-vf-fps time-pos frame-drop-count decoder-frame-drop-count vo-delayed-frame-count; do
        printf '  %-28s %s\n' "$p" "$(mpv_get "$sock" "$p" | tr -d '"')"
    done
    stop "$pid"
    rm -f "$sock"
done
