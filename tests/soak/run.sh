#!/usr/bin/env bash
# Opens the corpus's video files in one running window again and again, as a file manager
# would with "Only allow one VLC window", and prints the app's memory, threads and open
# files every ten opens; stops if the app dies. Run tests/corpus/run.sh once first.
# Usage: tests/soak/run.sh [seconds, default 600] [pause between opens, default 1.5]
# (runs in a private KWin session, see tools/headless.sh)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
[[ -n "${VLC2_HEADLESS:-}" ]] || exec "$root/tools/headless.sh" "$0" "$@"
out="$here/out"
rm -rf "$out"
mkdir -p "$out/config/vlc2"
printf '[values]\n"library/opening-files/only-allow-one-vlc-window" = true\n' > "$out/config/vlc2/settings.toml"
cargo build -q --manifest-path "$root/Cargo.toml" -p vlc2-app
bin="$root/target/debug/vlc2"
media="$root/tests/corpus/out/media"
files=(h264-aac.mp4 hevc-opus.mkv vp9-vorbis.webm av1.mkv mpeg2.ts odd-size.mp4 hevc-10bit.mkv)
for name in "${files[@]}"; do [[ -s "$media/$name" ]] || { echo "missing $media/$name: run tests/corpus/run.sh first"; exit 1; }; done
export XDG_CONFIG_HOME="$out/config" XDG_DATA_HOME="$out/data" XDG_CACHE_HOME="$out/cache" VLC2_AO=null QT_FORCE_STDERR_LOGGING=1
"$bin" --no-onboarding "$media/${files[0]}" > "$out/app.log" 2>&1 &
pid=$!
sleep 5
start=$(date +%s)
opens=0
while (( $(date +%s) - start < ${1:-600} )); do
    opens=$((opens + 1))
    timeout 10 "$bin" --no-onboarding "$media/${files[$((opens % ${#files[@]}))]}" > /dev/null 2>&1 || true
    sleep "${2:-1.5}"
    kill -0 "$pid" 2>/dev/null || { echo "the app died after $opens opens (see $out/app.log)"; exit 1; }
    if (( opens % 10 == 0 )); then
        echo "opens $opens rss_kb $(awk '/VmRSS/ {print $2}' "/proc/$pid/status") threads $(ls "/proc/$pid/task" | wc -l) fds $(ls "/proc/$pid/fd" | wc -l)"
    fi
done
kill "$pid"
wait "$pid" 2>/dev/null || true
echo "the app survived $opens opens"
