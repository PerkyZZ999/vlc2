#!/usr/bin/env python3
"""Refuses to start a GUI test that could reach the real desktop session.

tools/headless.sh runs it inside the sealed session, before the test command.
The real session's addresses come in as VLC2_GUARD_REAL_* (taken by
headless.sh before it scrubbed the environment). Exit 97 lists every problem.
"""
import os
import subprocess
import sys

# Bus names whose activation in the test session would start desktop services
# (the portal crash-looped there on 2026-10-22 and took the desktop with it).
FORBIDDEN_NAMES = ("portal", "secret", "kwallet", "kded", "plasma", "notification")
NO_PORTALS = dict(line.split("=", 1) for line in open(os.path.join(os.path.dirname(__file__), "no-portals.env")).read().splitlines()
                  if line and not line.startswith("#"))


def bus_path(address):
    """The socket path of a `unix:path=...` D-Bus address, or ""."""
    for part in address.split(";"):
        for field in part.removeprefix("unix:").split(","):
            if field.startswith("path="):
                return field.removeprefix("path=")
    return ""


def problems(env, exists, activatable):
    """What lets `env` reach the real session. `exists(path)` says whether a path
    is visible, `activatable` lists the bus names the test bus can start."""
    found = []
    runtime = env.get("XDG_RUNTIME_DIR", "")
    real_runtime = env.get("VLC2_GUARD_REAL_RUNTIME", "")
    real_bus = env.get("VLC2_GUARD_REAL_BUS", "")
    real_wayland = env.get("VLC2_GUARD_REAL_WAYLAND", "")
    real_display = env.get("VLC2_GUARD_REAL_DISPLAY", "")
    if not runtime:
        found.append("XDG_RUNTIME_DIR is unset")
    elif real_runtime and os.path.realpath(runtime) == os.path.realpath(real_runtime):
        found.append(f"XDG_RUNTIME_DIR is the real one ({runtime})")
    bus = env.get("DBUS_SESSION_BUS_ADDRESS", "")
    path = bus_path(bus)
    if not bus:
        found.append("no private session bus")
    elif not path or not runtime or not path.startswith(runtime.rstrip("/") + "/"):
        found.append(f"the session bus is not in the private runtime dir: {bus}")
    if real_bus and (bus == real_bus or (path and path == bus_path(real_bus))):
        found.append(f"the session bus is the real one ({bus})")
    wayland = env.get("WAYLAND_DISPLAY", "")
    if not wayland:
        found.append("WAYLAND_DISPLAY is unset (Qt would fall back to wayland-0)")
    elif wayland.startswith("/"):
        found.append(f"WAYLAND_DISPLAY is an absolute path: {wayland}")
    elif runtime and not exists(os.path.join(runtime, wayland)):
        found.append(f"no private compositor socket {wayland} in {runtime}")
    display = env.get("DISPLAY", "")
    if real_display and display.split(".")[0] == real_display.split(".")[0]:
        found.append(f"DISPLAY is the real one ({display})")
    for name, real in (("session bus", bus_path(real_bus)), ("compositor socket", real_wayland)):
        if real and exists(real):
            found.append(f"the real {name} is reachable at {real}")
    for name, value in NO_PORTALS.items():
        if env.get(name) != value:
            found.append(f"{name} is not {value}: portals or native, portal-backed dialogs could open (tools/no-portals.env)")
    if activatable is None:
        found.append("could not list the test bus's activatable names")
    else:
        for name in activatable:
            if any(word in name.lower() for word in FORBIDDEN_NAMES):
                found.append(f"the test bus can start {name}")
    return found


def activatable_names():
    try:
        reply = subprocess.run(["dbus-send", "--session", "--print-reply", "--dest=org.freedesktop.DBus", "/org/freedesktop/DBus",
                                "org.freedesktop.DBus.ListActivatableNames"], capture_output=True, text=True, timeout=5)
    except (OSError, subprocess.TimeoutExpired):
        return None
    if reply.returncode != 0:
        return None
    return [line.split('"')[1] for line in reply.stdout.splitlines() if line.strip().startswith('string "')]


def main():
    found = problems(dict(os.environ), os.path.exists, activatable_names())
    for problem in found:
        print(f"headless guard: {problem}", file=sys.stderr)
    return 97 if found else 0


if __name__ == "__main__":
    sys.exit(main())
