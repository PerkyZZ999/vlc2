#!/usr/bin/env bash
# Plays test clips in the app and reports what N-001 asks about: the decoder
# in use, dropped and delayed frames, CPU time, and the time from launch to
# the first frames. Usage: tests/perf/run.sh [seconds per clip, default 20] [name-filter]
# (runs in a private KWin session with the real GPU, see tools/headless.sh;
# that session's screen is virtual, 60 Hz, so clips above 60 fps drop frames
# at the display by design: read their decoder drops instead.)
# With VLC installed, each clip is also played in VLC for the same time, for
# its "frames displayed" and "frames lost" (counted from the start); VLC2_PERF_VLC=0
# skips it. VLC2_PERF_OPTIONS="name=value ..." sets mpv options once a clip plays.
# VLC2_PERF_PLAYER=mpv plays the clips in plain mpv instead, as a baseline.
# cpu% is the player's CPU time over the run as a percentage of one core (200 = two
# cores' worth). gpu-r% / gpu-v% are its share of the GPU's render (rcs + ccs) and
# video (vcs + vecs, summed) engine time from DRM fdinfo (tests/perf/gpu.py). The
# busiest threads of each run are written to out/<clip>.threads.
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
# "tid name ticks" for every thread of $1.
thread_ticks() { for t in /proc/"$1"/task/*; do awk -v t="${t##*/}" '{ sub(/^[^(]*\(/, ""); n = $0; sub(/\).*/, "", n); gsub(/ /, "_", n); sub(/^[^)]*\) /, ""); print t, n, $12 + $13 }' "$t/stat" 2>/dev/null; done; }
# CPU % of one core per thread between two thread_ticks lists over $3 seconds, busiest first.
thread_report() { awk -v main="$4" -v s="$3" -v hz="$(getconf CLK_TCK)" 'NR == FNR { a[$1] = $3; next } { d = $3 - a[$1]; if (d > 0) printf "%6.1f %s%s\n", d / hz / s * 100, $2, ($1 == main ? " (main)" : "") }' "$1" "$2" | sort -rn | head -12; }
now() { date +%s.%N; }

echo "load average at start: $(cut -d' ' -f1-3 /proc/loadavg)"
printf '%-34s %-11s %6s %8s %7s %8s %8s %6s %6s %6s %7s\n' clip decoder fps at-start dropped delayed dec-drop cpu% gpu-r% gpu-v% start-s
failed=0
for path in "$media"/* "$root"/tests/media/jellyfish_*; do
    [[ -e "$path" ]] || continue
    name="$(basename "$path")"
    [[ -n "$filter" && "$name" != *"$filter"* ]] && continue
    rm -f "$out/mpv.sock"
    launched="$(now)"
    if [[ "${VLC2_PERF_PLAYER:-}" == mpv ]]; then
        mpv --no-config --hwdec=auto-safe --fs --input-ipc-server="$out/mpv.sock" "$path" > "$out/$name.log" 2>&1 &
    else
        XDG_CONFIG_HOME="$out/home/config" XDG_DATA_HOME="$out/home/data" XDG_CACHE_HOME="$out/home/cache" \
            VLC2_MPV_IPC="$out/mpv.sock" "$bin" --no-onboarding "$path" > "$out/$name.log" 2>&1 &
    fi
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
    for option in ${VLC2_PERF_OPTIONS:-}; do
        printf '{"command":["set_property","%s","%s"]}\n' "${option%%=*}" "${option#*=}" | socat - "UNIX-CONNECT:$out/mpv.sock" > /dev/null
    done
    # The clips loop so that a run can be longer than the clip.
    printf '{"command":["set_property","loop-file","inf"]}\n' | socat - "UNIX-CONNECT:$out/mpv.sock" > /dev/null
    # Drops while the first frames settle are counted apart from the steady run.
    sleep 2
    early="$(ask frame-drop-count)"
    before="$(ticks "$pid")"
    gpu_before="$("$here/gpu.py" snapshot "$pid")"
    thread_ticks "$pid" > "$out/threads.before"
    : > "$out/$name.counters"
    # mpv restarts its counters each time the clip loops, so they are polled and summed.
    declare -A last=([frame-drop-count]="$early") total=()
    end=$((SECONDS + seconds))
    while ((SECONDS < end)); do
        sleep 0.25
        for counter in frame-drop-count vo-delayed-frame-count decoder-frame-drop-count; do
            value="$(ask "$counter")"
            [[ "$value" =~ ^[0-9]+$ ]] || continue
            [[ "$value" != "${last[$counter]:-0}" ]] && printf '%s %s %s %s -> %s\n' "$((seconds - end + SECONDS))" "$(ask time-pos)" "$counter" "${last[$counter]:-0}" "$value" >> "$out/$name.counters"
            ((value < ${last[$counter]:-0})) && total[$counter]=$((${total[$counter]:-0} + ${last[$counter]}))
            last[$counter]=$value
        done
    done
    count() { echo $((${total[$1]:-0} + ${last[$1]:-0})); }
    cpu="$(awk -v a="$before" -v b="$(ticks "$pid")" -v s="$seconds" -v hz="$(getconf CLK_TCK)" 'BEGIN { printf "%.0f", (b - a) / hz / s * 100 }')"
    read -r gpu_r gpu_v < <("$here/gpu.py" busy "$gpu_before" "$("$here/gpu.py" snapshot "$pid")")
    thread_ticks "$pid" > "$out/threads.after"
    thread_report "$out/threads.before" "$out/threads.after" "$seconds" "$pid" > "$out/$name.threads"
    printf '%-34s %-11s %6.1f %8s %7s %8s %8s %6s %6s %6s %7.2f\n' "$name" "$(ask hwdec-current)" "$(ask container-fps)" \
        "$early" "$(($(count frame-drop-count) - early))" "$(count vo-delayed-frame-count)" "$(count decoder-frame-drop-count)" "$cpu" "$gpu_r" "$gpu_v" \
        "$(awk -v a="$launched" -v b="$started" 'BEGIN { print b - a }')"
    unset last total
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    if [[ "${VLC2_PERF_VLC:-1}" != 0 ]] && command -v vlc > /dev/null; then
        # VLC 3 has no working Wayland window here; it draws through Xwayland (tools/headless.sh).
        { sleep "$((seconds + 2))"; echo stats; sleep 1; echo quit; } |
            vlc -I cli --loop --no-video-title-show "$path" > "$out/$name.vlc" 2> /dev/null &
        vlc_pid=$!
        sleep 2
        before="$(ticks "$vlc_pid" 2>/dev/null || echo 0)"
        gpu_before="$("$here/gpu.py" snapshot "$vlc_pid")"
        sleep "$seconds"
        read -r vlc_gpu_r vlc_gpu_v < <("$here/gpu.py" busy "$gpu_before" "$("$here/gpu.py" snapshot "$vlc_pid")")
        vlc_cpu="$(awk -v a="$before" -v b="$(ticks "$vlc_pid" 2>/dev/null || echo 0)" -v s="$seconds" -v hz="$(getconf CLK_TCK)" 'BEGIN { printf "%.0f", (b - a) / hz / s * 100 }')"
        wait "$vlc_pid" 2>/dev/null || true
        printf '%-34s VLC: %s frames displayed, %s lost, %s%% CPU, GPU render %s%% video %s%%\n' "" \
            "$(sed -n 's/.*frames displayed *: *\([0-9]*\).*/\1/p' "$out/$name.vlc")" "$(sed -n 's/.*frames lost *: *\([0-9]*\).*/\1/p' "$out/$name.vlc")" "$vlc_cpu" "$vlc_gpu_r" "$vlc_gpu_v"
    fi
done
exit $failed
