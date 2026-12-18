#!/usr/bin/env bash
# Drives the running app over MPRIS, as media keys and the desktop's media controls do,
# and checks what it reports.
# (runs in a private KWin session with its own session bus, see tools/headless.sh)
set -euo pipefail
. "$(dirname "$0")/../lib.sh"
out="$root/tests/mpris/out"
rm -rf "$out"
mkdir -p "$out"
build_app
first="$out/First clip.mkv" second="$out/second.mkv"
for clip in "$first" "$second"; do
    ffmpeg -v error -f lavfi -i testsrc2=size=320x240:rate=25:duration=60 -c:v libx264 -pix_fmt yuv420p "$clip"
done
seal "$out"
# The portal calls the app makes to keep the computer awake (no portal answers in this session).
dbus-monitor --session "type='method_call',interface='org.freedesktop.portal.Inhibit'" > "$out/inhibit.log" 2>&1 &
monitor=$!
"$bin" --no-onboarding "$first" > "$out/app.log" 2>&1 &
pid=$!
trap 'kill $pid $monitor 2>/dev/null || true' EXIT

name=org.mpris.MediaPlayer2.vlc2 path=/org/mpris/MediaPlayer2 player=org.mpris.MediaPlayer2.Player
get() { busctl --user get-property "$name" "$path" "$player" "$1" 2>/dev/null || true; }
call() { busctl --user call "$name" "$path" "$player" "$@"; }

expect "the app is on the bus" "busctl --user list --no-pager" "$name"
expect "the desktop identifies MediaCone" "busctl --user get-property $name $path org.mpris.MediaPlayer2 Identity" '^s "MediaCone"$'
expect "it plays" "get PlaybackStatus" '"Playing"'
expect "a playing video keeps the screen on and the computer awake (D-067)" "grep -A3 'member=Inhibit' $out/inhibit.log" 'uint32 12'
expect "metadata names the file by URL" "get Metadata" 'file://.*/First%20clip.mkv'
expect "the length is in microseconds" "get Metadata" '"mpris:length" x 60[0-9]{6}'
call Pause
expect "Pause pauses" "get PlaybackStatus" '"Paused"'
call PlayPause
expect "PlayPause plays again" "get PlaybackStatus" '"Playing"'
call Pause
before="$(get Position | cut -d' ' -f2)"
call Seek x 20000000
expect "Seek moves the position on by 20 s" "echo \$(( \$(get Position | cut -d' ' -f2) - before ))" '^(19|20|21)[0-9]{6}$'
busctl --user set-property "$name" "$path" "$player" Volume d 0.4
expect "Volume sets the level" "get Volume" 'd 0.4'
call OpenUri s "file://$second"
expect "OpenUri plays another file" "get Metadata" 'second.mkv'
call Stop
expect "Stop stops" "get PlaybackStatus" '"Stopped"'
busctl --user call "$name" "$path" org.mpris.MediaPlayer2 Quit
if ends "$pid"; then echo "ok   Quit quits"; else echo "FAIL Quit quits"; failed=1; fi
crashed "$out/app.log" && failed=1
exit $failed
