#!/usr/bin/env python3
"""Screen-reader pass (N-004, W-091): starts the player on a clip and reads it back through
AT-SPI, as Orca would. Fails when an expected control is missing from the tree or when a
focusable control has no name. Run inside tools/headless.sh (tests/a11y/run.sh does)."""
import os, subprocess, sys, tempfile, time
from pathlib import Path

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

ROOT = Path(__file__).resolve().parents[2]
EXPECTED = [("button", "Previous"), ("button", "Next"), ("button", "Fullscreen"), ("button", "Queue"),
            ("slider", "Position"), ("slider", "Volume"), ("combo box", "Sleep Timer"), ("combo box", "Audio Visualizer")]
EITHER = [("button", "Play"), ("button", "Pause")]
INTERACTIVE = {"button", "slider", "check box", "toggle button", "combo box", "menu item", "text", "spin button"}


def walk(node, depth=0):
    if node is None or depth > 60:
        return
    yield node
    for i in range(node.get_child_count()):
        yield from walk(node.get_child_at_index(i), depth + 1)


def app_tree(deadline):
    while time.monotonic() < deadline:
        desktop = Atspi.get_desktop(0)
        for i in range(desktop.get_child_count()):
            app = desktop.get_child_at_index(i)
            if app is not None and app.get_name() in ("vlc2", "VLC"):
                nodes = [(n.get_role_name(), n.get_name() or "", n.get_state_set()) for n in walk(app)]
                if any(role == "slider" for role, _, _ in nodes):
                    return nodes
        time.sleep(0.5)
    return []


def start_bus():
    """The private session cannot reach systemd, so the AT-SPI bus and registry start by hand."""
    helpers = [subprocess.Popen(["/usr/lib/at-spi-bus-launcher", "--launch-immediately"])]
    time.sleep(1.5)
    helpers.append(subprocess.Popen(["/usr/lib/at-spi2-registryd", "--use-gnome-session"][:1]))
    time.sleep(1)
    return helpers


def main():
    helpers = start_bus()
    with tempfile.TemporaryDirectory() as tmp:
        clip = Path(tmp) / "Clip.mkv"
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i", "color=c=blue:s=320x180:r=10:d=30",
                        "-c:v", "mpeg4", str(clip)], check=True)
        env = dict(os.environ, XDG_CONFIG_HOME=f"{tmp}/config", XDG_DATA_HOME=f"{tmp}/data", XDG_CACHE_HOME=f"{tmp}/cache",
                   QT_LINUX_ACCESSIBILITY_ALWAYS_ON="1", QT_ACCESSIBILITY="1")
        app = subprocess.Popen([str(ROOT / "target/debug/vlc2"), "--no-onboarding", str(clip)], env=env,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            Atspi.init()
            nodes = app_tree(time.monotonic() + 30)
        finally:
            app.terminate()
            app.wait(10)
            for helper in helpers:
                helper.terminate()
    if not nodes:
        sys.exit("A11Y FAIL: the app never showed up on the AT-SPI bus")
    names = {(role, name) for role, name, _ in nodes}
    missing = [f"{role} '{name}'" for role, name in EXPECTED if (role, name) not in names]
    if not set(EITHER) & names:
        missing.append("button 'Play' or 'Pause'")
    unnamed = sorted({role for role, name, states in nodes
                      if role in INTERACTIVE and not name and states.contains(Atspi.StateType.FOCUSABLE)
                      and states.contains(Atspi.StateType.SHOWING)})
    for role, name, _ in nodes:
        if os.environ.get("A11Y_DUMP"): print("  ", role, repr(name))
    print(f"A11Y {len(nodes)} accessible nodes, {sum(1 for r, _, _ in nodes if r in INTERACTIVE)} interactive")
    if missing or unnamed:
        sys.exit(f"A11Y FAIL: missing {missing}; focusable without a name: {unnamed}")
    print("A11Y PASS the player's controls are named for screen readers")


if __name__ == "__main__":
    main()
