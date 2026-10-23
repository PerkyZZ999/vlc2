#!/usr/bin/env bash
# Starts the app with VLC 3's command-line options and checks what mpv was told.
# (runs in a private KWin session, see tools/headless.sh)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
[[ -n "${VLC2_HEADLESS:-}" ]] || exec "$root/tools/headless.sh" "$0" "$@"
out="$here/out"
rm -rf "$out"
mkdir -p "$out"
cargo build -q --manifest-path "$root/Cargo.toml" -p vlc2-app
for name in a b; do
    ffmpeg -v error -f lavfi -i testsrc2=size=320x240:rate=25:duration=60 -f lavfi -i sine=duration=60 \
        -c:v libx264 -pix_fmt yuv420p -c:a aac "$out/$name.mkv"
done
printf '1\n00:00:01,000 --> 00:00:50,000\nHello\n' > "$out/extra, one.srt"
socket="$XDG_RUNTIME_DIR/cli.sock"
failed=0
pid=
launch() { # options... files...
    rm -f "$socket"
    XDG_CONFIG_HOME="$out/config" XDG_DATA_HOME="$out/data" XDG_CACHE_HOME="$out/cache" VLC2_AO=null \
        VLC2_MPV_IPC="$socket" QT_FORCE_STDERR_LOGGING=1 "$root/target/debug/vlc2" --no-onboarding "$@" >> "$out/app.log" 2>&1 &
    pid=$!
}
get() { printf '{"command":["get_property","%s"]}\n' "$1" | socat - "UNIX-CONNECT:$socket" 2>/dev/null | sed -n 's/.*"data":\(.*\),"request_id.*/\1/p'; }
expect() { # what, property, pattern
    for _ in $(seq 1 40); do
        if [[ "$(get "$2")" =~ $3 ]]; then echo "ok   $1"; return; fi
        sleep 0.25
    done
    echo "FAIL $1: $2 = $(get "$2")"
    failed=1
}
stop() { kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; }

launch --start-time 20 --stop-time 40 --no-audio --sub-file "$out/extra, one.srt" "$out/a.mkv" "$out/b.mkv"
expect "--start-time starts there" time-pos '^(2[0-9])\.'
expect "--no-audio plays without sound" aid '^false$'
expect "--sub-file loads the subtitles" track-list 'extra, one.srt'
expect "the second file is queued" playlist-count '^2$'
stop

launch -L -Z "$out/a.mkv" "$out/b.mkv"
expect "-L repeats the queue" loop-playlist '"inf"'
expect "-Z shuffles" shuffle '^true$'
stop

launch -R "$out/a.mkv"
expect "-R repeats the file" loop-file '"inf"'
stop

# Playlists: VLC's XSPF (read by the app, relative entries too) and PLS (read by mpv).
printf '<?xml version="1.0" encoding="UTF-8"?>\n<playlist version="1" xmlns="http://xspf.org/ns/0/"><trackList><track><location>b.mkv</location></track><track><location>file://%s/a.mkv</location></track></trackList></playlist>\n' "$out" > "$out/list.xspf"
launch "$out/list.xspf"
expect "an XSPF playlist opens as its entries" playlist-count '^2$'
expect "in its order" path 'b\.mkv'
stop
printf '[playlist]\nFile1=%s/a.mkv\nFile2=%s/b.mkv\nNumberOfEntries=2\n' "$out" "$out" > "$out/list.pls"
launch "$out/list.pls"
expect "a PLS playlist plays its first entry" path 'a\.mkv'
stop

launch --start-time 57 --play-and-exit "$out/a.mkv"
for _ in $(seq 1 60); do kill -0 "$pid" 2>/dev/null || break; sleep 0.25; done
if kill -0 "$pid" 2>/dev/null; then echo "FAIL --play-and-exit quits at the end"; failed=1; stop; else echo "ok   --play-and-exit quits at the end"; fi

grep -E "panicked|Segmentation|TypeError|ReferenceError" "$out/app.log" && failed=1
exit $failed
