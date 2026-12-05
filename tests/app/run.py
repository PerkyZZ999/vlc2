#!/usr/bin/env python3
"""Exercise the real QML app with isolated data and a local attachment server."""

import http.server
import io
import json
import os
import socket
from pathlib import Path
import subprocess
import tempfile
import threading
import time
import wave


ROOT = Path(__file__).resolve().parents[2]
NO_PORTALS = dict(line.split("=", 1) for line in (ROOT / "tools/no-portals.env").read_text().splitlines()
                  if line and not line.startswith("#"))
SUBTITLE = b"1\n00:00:00,000 --> 00:00:01,000\nTest subtitle\n"


class Attachments(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if "/slow/" in self.path:
            time.sleep(2)
        body = SUBTITLE
        if self.path.endswith(".wav"):
            with io.BytesIO() as buffer:
                with wave.open(buffer, "wb") as audio:
                    audio.setparams((1, 2, 8000, 0, "NONE", "not compressed"))
                    audio.writeframes(b"\0\0" * 800)
                body = buffer.getvalue()
        self.send_response(404 if "/fail/" in self.path else 200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_args):
        pass


SECOND_LAUNCH = []
SEEN_FILTERS = set()


def watch_filters(path):
    """Deinterlacing method: asks mpv for its `vf` over JSON IPC until a deinterlacer shows up."""
    deadline = time.monotonic() + 45
    while time.monotonic() < deadline and not any("yadif" in name for name in SEEN_FILTERS):
        try:
            with socket.socket(socket.AF_UNIX) as connection:
                connection.settimeout(2)
                connection.connect(str(path))
                connection.sendall(b'{"command": ["get_property", "vf"]}\n')
                reply = json.loads(connection.makefile().readline())
                SEEN_FILTERS.update(item.get("name", "") for item in reply.get("data") or [])
        except (OSError, ValueError):
            pass
        time.sleep(0.3)


def launch_again(env, media):
    """"Only allow one VLC window": once the first window listens, a second launch hands over and exits."""
    # The sealed session's runtime dir (tools/headless.sh): the first window's socket is there.
    runtime = Path(env["VLC2_HEADLESS_RUNTIME"])
    before = set(runtime.glob("vlc2-*.sock"))
    deadline = time.monotonic() + 40
    while time.monotonic() < deadline and not set(runtime.glob("vlc2-*.sock")) - before:
        time.sleep(0.2)
    time.sleep(3)  # the first window finishes its earlier checks
    # No display: should the hand-over fail, the launch must not open a window on the desktop.
    # It runs outside the sandbox, so it gets only the private bus and runtime dir, and no portals.
    quiet = {key: value for key, value in env.items()
             if key not in ("DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY", "SESSION_MANAGER", "XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP",
                            "KDE_FULL_SESSION", "DESKTOP_SESSION")}
    quiet.update(NO_PORTALS, QT_QPA_PLATFORM="offscreen", XDG_RUNTIME_DIR=str(runtime),
                 DBUS_SESSION_BUS_ADDRESS=f"unix:path={runtime}/bus")
    try:
        second = subprocess.run([str(ROOT / "target/debug/vlc2"), str(media)], env=quiet, capture_output=True, timeout=10)
        SECOND_LAUNCH.append(second.returncode)
    except subprocess.TimeoutExpired:
        SECOND_LAUNCH.append("timeout")
    for stale in set(runtime.glob("vlc2-*.sock")) - before:
        stale.unlink(missing_ok=True)


def run(root):
    subprocess.run(["cargo", "build", "--locked", "-p", "vlc2-app"], cwd=ROOT, check=True)
    ui = root / "Vlc2/Ui"
    ui.mkdir(parents=True)
    source = ROOT / "crates/vlc2-app/qml/Vlc2/Ui"
    for item in source.iterdir():
        if item.name != "Main.qml":
            (ui / item.name).symlink_to(item, target_is_directory=item.is_dir())
    media = root / "media"
    media.mkdir()
    # Real media, independent of the optional tests/media corpus.
    clip = media / "Episode.mkv"
    subprocess.run([
        "ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i",
        "color=c=blue:s=320x180:r=10:d=8", "-c:v", "mpeg4", str(clip),
    ], check=True)
    (media / "Second.mkv").symlink_to(clip)
    loose = root / "loose"
    loose.mkdir()
    subprocess.run([
        "ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i",
        "color=c=green:s=320x180:r=10:d=40", "-c:v", "mpeg4", str(loose / "Long.mkv"),
    ], check=True)
    for name in ["Clip.mkv", "Other.mkv"]:
        (loose / name).symlink_to(clip)
    # Songs for the album, track and disc orders: (album, disc, track); Untagged has none.
    music = root / "music"
    music.mkdir()
    for name, tags in [("One", ("Abbey", 1, 9)), ("Two", ("Abbey", 2, 1)), ("Three", ("Abbey", 2, 4)), ("Untagged", None)]:
        metadata = [] if tags is None else ["-metadata", f"album={tags[0]}", "-metadata", f"disc={tags[1]}", "-metadata", f"track={tags[2]}"]
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i", "sine=duration=1", *metadata,
                        str(music / f"{name}.mp3")], check=True)
    for name in ["Episode.local.srt", "Second.local.srt"]:
        (media / name).write_bytes(SUBTITLE)
    # A two-minute film with two embedded subtitles, for the subtitle timeline (D-059).
    subtitled = root / "subtitled"
    subtitled.mkdir()
    cues = subtitled / "cues.srt"
    cues.write_text("1\n00:00:01,000 --> 00:00:02,500\nOne\n\n2\n00:00:04,000 --> 00:00:05,000\nTwo\n")
    subprocess.run([
        "ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i", "color=c=gray:s=320x180:r=10:d=120", "-i", str(cues),
        "-map", "0", "-map", "1", "-c:v", "mpeg4", "-c:s", "srt", str(subtitled / "Subtitled.mkv"),
    ], check=True)
    # Records the desktop notifications the app asks for, one argument list per line.
    bin_dir = root / "bin"
    bin_dir.mkdir()
    notified = root / "notified.txt"
    fake = bin_dir / "notify-send"
    fake.write_text(f"#!/bin/sh\nprintf '%s|' \"$@\" >> {notified}\necho >> {notified}\n")
    fake.chmod(0o755)
    # "Pause when another app uses audio": a sound server whose streams follow a timeline from its first listing.
    started = root / "pactl-started"
    pactl = bin_dir / "pactl"
    pactl.write_text(f"""#!/usr/bin/env python3
import json, os, time
mark = {str(started)!r}
if not os.path.exists(mark):
    open(mark, "w").write(str(time.time()))
t = time.time() - float(open(mark).read())
def stream(index, role):
    return {{"index": index, "corked": False, "properties": {{"application.process.id": "999999", "media.role": role}}}}
# 1-5 s a long system sound, 6-7.2 s a short song blip, 8-11 s another app's music.
streams = [stream(3, "event")] if 1 <= t < 5 else [stream(5, "music")] if 6 <= t < 7.2 else [stream(7, "music")] if 8 <= t < 11 else []
print(json.dumps(streams))
""")
    pactl.chmod(0o755)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Attachments)
    worker = threading.Thread(target=server.serve_forever, daemon=True)
    worker.start()
    try:
        output = ROOT / "tests/visual/out"
        output.mkdir(parents=True, exist_ok=True)
        for flows in ["Flows.qml", "Settings.qml"]:
            template = (Path(__file__).with_name(flows)).read_text()
            template = template.replace("@UI_IMPORT@", source.as_uri())
            template = template.replace("@MEDIA@", json.dumps(str(media)))
            template = template.replace("@LOOSE@", json.dumps(str(loose)))
            template = template.replace("@MUSIC@", json.dumps(str(music)))
            template = template.replace("@SUBTITLED@", json.dumps(str(subtitled / "Subtitled.mkv")))
            template = template.replace("@URL@", json.dumps(f"http://127.0.0.1:{server.server_port}"))
            template = template.replace("@OUTPUT@", json.dumps(str(output)))
            identity = f"vlc2-flows-{os.getpid()}"
            template = template.replace("@SYSLOG@", json.dumps(identity))
            # Each file starts from fresh settings, library and cache.
            state = root / flows.removesuffix(".qml")
            env = dict(os.environ, XDG_CONFIG_HOME=str(state / "config"),
                       XDG_DATA_HOME=str(state / "data"), XDG_CACHE_HOME=str(state / "cache"),
                       PATH=f"{bin_dir}:{os.environ['PATH']}", QT_FORCE_STDERR_LOGGING="1", VLC2_AO="null",
                       NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost",
                       VLC2_HEADLESS_RUNTIME=str(state / "run"))
            for restart in [False, True]:
                (ui / "Main.qml").write_text(template.replace("@RESTART@", str(restart).lower()))
                second = None
                filters = None
                if flows == "Settings.qml" and not restart:
                    env["VLC2_MPV_IPC"] = str(state / "mpv.sock")
                    filters = threading.Thread(target=watch_filters, args=(state / "mpv.sock",))
                    filters.start()
                if flows == "Settings.qml" and restart:
                    second = threading.Thread(target=launch_again, args=(env, loose / "Other.mkv"))
                    second.start()
                result = subprocess.run([
                    str(ROOT / "tools/headless.sh"), "timeout", "--kill-after=5", "120", str(ROOT / "target/debug/vlc2"),
                    "--no-onboarding", "--add-folder", str(media), "--qml-dir", str(root),
                ], cwd=ROOT, env=env, capture_output=True, text=True, timeout=140)
                if second:
                    second.join()
                if filters:
                    filters.join()
                    env.pop("VLC2_MPV_IPC")
                    if not any("yadif" in name for name in SEEN_FILTERS):
                        raise SystemExit(f"App flow checks failed: mpv filters {SEEN_FILTERS}")
                print(result.stdout, end="")
                print(result.stderr, end="")
                log = result.stdout + result.stderr
                errors = ("Binding loop", "TypeError", "ReferenceError", "Unable to assign")
                if result.returncode or "FLOWS COMPLETE" not in log or any(error in log for error in errors):
                    raise SystemExit(f"App flow checks failed: {flows} ended with code {result.returncode}")
                if flows == "Flows.qml" or restart:
                    # Log details: "Errors only" by default (Flows.qml never changes it); "Everything"
                    # once the first Settings.qml run chose it.
                    logs = list((state / "config").rglob("vlc2.log"))
                    lines = [line for log in logs for line in log.read_text().splitlines()]
                    levels = {line[1:line.index("]")] for line in lines if line.startswith("[") and "]" in line}
                    wanted_debug = flows == "Settings.qml"
                    if wanted_debug and "debug" not in levels or not wanted_debug and levels - {"error", "fatal"}:
                        raise SystemExit(f"App flow checks failed: log levels {sorted(levels)} in {logs}")
                    for log in logs:
                        log.unlink()
                if second and SECOND_LAUNCH != [0]:
                    raise SystemExit(f"App flow checks failed: the second launch ended with {SECOND_LAUNCH}")
                if flows == "Settings.qml" and restart:
                    # The restart rescans after the library comes back on; its log line reaches
                    # the system log under the identity the first run chose.
                    journal = ""
                    for _ in range(20):
                        journal = subprocess.run(["journalctl", "--no-pager", "-o", "cat", "-t", identity],
                                                 capture_output=True, text=True).stdout
                        if "scanned" in journal:
                            break
                        time.sleep(0.25)
                    if "scanned" not in journal:
                        raise SystemExit("App flow checks failed: nothing reached the system log")
                if flows == "Settings.qml" and not restart:
                    # Only the files opened after choosing "Always"; earlier files kept "When minimized".
                    popups = notified.read_text().splitlines() if notified.exists() else []
                    if [name for line in popups for name in ["Episode.mkv", "Long.mkv"] if f"|{name}|" in line] != ["Episode.mkv", "Long.mkv"]:
                        raise SystemExit(f"App flow checks failed: track notifications {popups}")
                    shots = [(output / f"settings-statistics-{state}.png").read_bytes() for state in ["off", "on"]]
                    if shots[0] == shots[1]:
                        raise SystemExit("App flow checks failed: the statistics overlay did not show")
                    shots = [(output / f"settings-file-manager-{state}.png").read_bytes() for state in ["off", "on"]]
                    if shots[0] == shots[1]:
                        raise SystemExit("App flow checks failed: the file-manager switch did not turn on")
    finally:
        server.shutdown()
        server.server_close()
        worker.join()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="vlc2-flows-") as directory:
        run(Path(directory))
