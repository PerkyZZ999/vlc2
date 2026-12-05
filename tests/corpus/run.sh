#!/usr/bin/env bash
# Plays a corpus of generated media files in the app, one after the other, and
# checks that the app survives each: good files must play, broken ones must
# leave the player idle. Usage: tests/corpus/run.sh [name-filter]
# (runs in a private KWin session, see tools/headless.sh; needs ffmpeg and socat)
set -euo pipefail
. "$(dirname "$0")/../lib.sh"
out="$root/tests/corpus/out"
media="$out/media"
mkdir -p "$media" "$out/home"
build_app
seal "$out/home"

picture=(-f lavfi -i "testsrc2=size=320x240:rate=30:duration=3")
tone=(-f lavfi -i "sine=frequency=440:duration=3")
make() { [[ -s "$media/$1" ]] || ffmpeg -v error -y "${@:2}" "$media/$1" 2> /dev/null; }

# name, expectation (play | fail), how to make it
make h264-aac.mp4 "${picture[@]}" "${tone[@]}" -c:v libx264 -pix_fmt yuv420p -c:a aac
make hevc-opus.mkv "${picture[@]}" "${tone[@]}" -c:v libx265 -pix_fmt yuv420p -c:a libopus
make hevc-10bit.mkv "${picture[@]}" -c:v libx265 -pix_fmt yuv420p10le
make vp9-vorbis.webm "${picture[@]}" "${tone[@]}" -c:v libvpx-vp9 -c:a libvorbis
make av1.mkv "${picture[@]}" -c:v libsvtav1
make mpeg2.ts "${picture[@]}" "${tone[@]}" -c:v mpeg2video -c:a mp2
make video-only.mp4 "${picture[@]}" -c:v libx264 -pix_fmt yuv420p
make odd-size.mp4 -f lavfi -i "testsrc2=size=322x242:rate=24:duration=3" -c:v libx264 -pix_fmt yuv444p
make tone.mp3 "${tone[@]}" -c:a libmp3lame
make tone.flac "${tone[@]}" -c:a flac
make tone.ogg "${tone[@]}" -c:a libvorbis
make tone.wav "${tone[@]}"
make "spaces and ünïcode.mp4" "${picture[@]}" -c:v libx264 -pix_fmt yuv420p
[[ -s "$media/truncated.mp4" ]] || head -c 20000 "$media/h264-aac.mp4" > "$media/truncated.mp4"
[[ -e "$media/empty.mkv" ]] || : > "$media/empty.mkv"
[[ -s "$media/text.mp4" ]] || echo "this is not a video" > "$media/text.mp4"
[[ -s "$media/noise.mkv" ]] || head -c 50000 /dev/urandom > "$media/noise.mkv"

expect() {
    case "$1" in
        truncated.mp4 | empty.mkv | text.mp4 | noise.mkv | missing.mp4) echo fail ;;
        *) echo play ;;
    esac
}

ask() { mpv_get "$out/mpv.sock" "$1"; }

for path in "$media"/* "$media/missing.mp4"; do
    name="$(basename "$path")"
    [[ -n "${1:-}" && "$name" != *"$1"* ]] && continue
    rm -f "$out/mpv.sock"
    VLC2_MPV_IPC="$out/mpv.sock" "$bin" --no-onboarding "$path" > "$out/$name.log" 2>&1 &
    pid=$!
    seen=none
    last="no answer"
    for _ in $(seq 1 40); do
        sleep 0.25
        kill -0 "$pid" 2>/dev/null || { seen=crashed; break; }
        position="$(ask time-pos || true)"
        last="${position:-no answer}"
        if [[ -n "$position" && "$position" != null ]] && awk "BEGIN { exit !($position > 0.3) }"; then
            seen=play
            break
        fi
        [[ "$(ask idle-active || true)" == true && "$(ask playlist-count || true)" == 0 ]] && seen=fail
    done
    # A file that never got going within ten seconds counts as failed to play.
    [[ "$seen" == none ]] && seen=fail
    kill -0 "$pid" 2>/dev/null || seen=crashed
    stop "$pid"
    crashed "$out/$name.log" && seen=crashed
    wanted="$(expect "$name")"
    if [[ "$seen" == "$wanted" ]]; then
        printf '%-28s ok (%s)\n' "$name" "$seen"
    else
        printf '%-28s WRONG: %s, expected %s (last time-pos: %s)\n' "$name" "$seen" "$wanted" "$last"
        failed=1
    fi
done
exit $failed
