#!/usr/bin/env bash
# Plays test clips in the app and reports what N-001 asks about: the decoder
# in use, dropped and delayed frames, CPU time, and the time from launch to
# the first frames. Usage: tests/perf/run.sh [seconds per clip, default 20] [name-filter]
# (runs in a private KWin session with the real GPU, see tools/headless.sh;
# that session's screen is virtual, 60 Hz, so clips above 60 fps drop frames
# at the display by design: read their decoder drops instead.)
# With VLC installed, each clip is also played in VLC for the same time, for
# its "frames displayed" and "frames lost" (counted from the start).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
[[ -n "${VLC2_HEADLESS:-}" ]] || exec "$root/tools/headless.sh" "$0" "$@"
seconds="${1:-20}"
filter="${2:-}"
out="$here/out"
media="$out/media"
mkdir -p "$media" "$out/home"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p vlc2-app
bin="$root/target/release/vlc2"

# Synthetic clips for the size / rate / codec pairs of N-001; real footage from tests/media is added when present.
make() {
    [[ -s "$media/$1" ]] || ffmpeg -v error -y -f lavfi -i "testsrc2=size=$2:rate=$3:duration=30" -vf noise=alls=12:allf=t "${@:4}" "$media/$1" 2> /dev/null
}
make 1080p120-h264.mp4 1920x1080 120 -c:v libx264 -preset veryfast -pix_fmt yuv420p
make 1080p120-hevc.mkv 1920x1080 120 -c:v libx265 -preset ultrafast -pix_fmt yuv420p
make 1080p120-vp9.webm 1920x1080 120 -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -row-mt 1 -b:v 8M
make 1080p120-av1.mkv 1920x1080 120 -c:v libsvtav1 -preset 12
make 2160p60-h264.mp4 3840x2160 60 -c:v libx264 -preset veryfast -pix_fmt yuv420p
make 2160p60-hevc.mkv 3840x2160 60 -c:v libx265 -preset ultrafast -pix_fmt yuv420p
make 2160p60-vp9.webm 3840x2160 60 -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -row-mt 1 -b:v 20M
make 2160p60-av1.mkv 3840x2160 60 -c:v libsvtav1 -preset 12

ask() { printf '{"command":["get_property","%s"]}\n' "$1" | socat - "UNIX-CONNECT:$out/mpv.sock" 2>/dev/null | sed -n 's/.*"data":"\{0,1\}\([^,}"]*\).*/\1/p'; }
ticks() { awk '{ print $14 + $15 }' "/proc/$1/stat"; }
now() { date +%s.%N; }

printf '%-34s %-11s %6s %8s %7s %8s %8s %6s %7s\n' clip decoder fps at-start dropped delayed dec-drop cpu% start-s
failed=0
for path in "$media"/* "$root"/tests/media/jellyfish_*; do
    [[ -e "$path" ]] || continue
    name="$(basename "$path")"
    [[ -n "$filter" && "$name" != *"$filter"* ]] && continue
    rm -f "$out/mpv.sock"
    launched="$(now)"
    XDG_CONFIG_HOME="$out/home/config" XDG_DATA_HOME="$out/home/data" XDG_CACHE_HOME="$out/home/cache" \
        VLC2_MPV_IPC="$out/mpv.sock" "$bin" --no-onboarding "$path" > "$out/$name.log" 2>&1 &
    pid=$!
    started=""
    for _ in $(seq 1 200); do
        sleep 0.05
        position="$(ask time-pos || true)"
        if [[ -n "$position" && "$position" != null ]] && awk "BEGIN { exit !($position > 0) }"; then
            started="$(now)"
            break
        fi
    done
    if [[ -z "$started" ]]; then
        printf '%-34s did not start\n' "$name"
        failed=1
        kill "$pid" 2>/dev/null || true
        continue
    fi
    # The clips loop so that a run can be longer than the clip.
    printf '{"command":["set_property","loop-file","inf"]}\n' | socat - "UNIX-CONNECT:$out/mpv.sock" > /dev/null
    # Drops while the first frames settle are counted apart from the steady run.
    sleep 2
    early="$(ask frame-drop-count)"
    before="$(ticks "$pid")"
    sleep "$seconds"
    cpu="$(awk -v a="$before" -v b="$(ticks "$pid")" -v s="$seconds" -v hz="$(getconf CLK_TCK)" 'BEGIN { printf "%.0f", (b - a) / hz / s * 100 }')"
    printf '%-34s %-11s %6.1f %8s %7s %8s %8s %6s %7.2f\n' "$name" "$(ask hwdec-current)" "$(ask container-fps)" \
        "$early" "$(( $(ask frame-drop-count) - early ))" "$(ask vo-delayed-frame-count)" "$(ask decoder-frame-drop-count)" "$cpu" \
        "$(awk -v a="$launched" -v b="$started" 'BEGIN { print b - a }')"
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    if command -v vlc > /dev/null; then
        { sleep "$((seconds + 2))"; echo stats; sleep 1; echo quit; } |
            vlc -I cli --loop --no-video-title-show "$path" > "$out/$name.vlc" 2> /dev/null || true
        printf '%-34s VLC: %s frames displayed, %s lost\n' "" \
            "$(sed -n 's/.*frames displayed *: *\([0-9]*\).*/\1/p' "$out/$name.vlc")" "$(sed -n 's/.*frames lost *: *\([0-9]*\).*/\1/p' "$out/$name.vlc")"
    fi
done
exit $failed
