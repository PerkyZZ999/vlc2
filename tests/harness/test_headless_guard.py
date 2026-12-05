"""The headless guard refuses every way back to the real session (no GUI is started)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
import headless_guard  # noqa: E402

REAL = {"VLC2_GUARD_REAL_RUNTIME": "/run/user/1000", "VLC2_GUARD_REAL_BUS": "unix:path=/run/user/1000/bus",
        "VLC2_GUARD_REAL_WAYLAND": "/run/user/1000/wayland-1", "VLC2_GUARD_REAL_DISPLAY": ":0"}
SEALED = dict(REAL, XDG_RUNTIME_DIR="/tmp/h/run", DBUS_SESSION_BUS_ADDRESS="unix:path=/tmp/h/run/bus",
              WAYLAND_DISPLAY="vlc2-headless-1", DISPLAY=":1", QT_QPA_PLATFORMTHEME="vlc2-none",
              QT_NO_XDG_DESKTOP_PORTAL="1", GTK_USE_PORTAL="0", KDE_DEBUG="1")
PRIVATE = {"/tmp/h/run/vlc2-headless-1", "/tmp/h/run/bus"}


def check(env=None, visible=PRIVATE, names=("org.freedesktop.DBus", "org.a11y.Bus")):
    return headless_guard.problems(SEALED if env is None else env, lambda p: p in visible, None if names is None else list(names))


class Guard(unittest.TestCase):
    def test_the_sealed_session_passes(self):
        self.assertEqual(check(), [])

    def test_the_real_session_is_refused(self):
        real = dict(REAL, XDG_RUNTIME_DIR="/run/user/1000", DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/1000/bus",
                    WAYLAND_DISPLAY="wayland-1", DISPLAY=":0")
        found = " | ".join(check(real, visible={"/run/user/1000/wayland-1", "/run/user/1000/bus"}))
        for words in ["XDG_RUNTIME_DIR is the real one", "session bus is the real one", "DISPLAY is the real one",
                      "real session bus is reachable", "real compositor socket is reachable", "QT_QPA_PLATFORMTHEME", "portals"]:
            self.assertIn(words, found)

    def test_each_leak_alone_is_refused(self):
        for change, words in [({"DBUS_SESSION_BUS_ADDRESS": "unix:path=/run/user/1000/bus"}, "real one"),
                              ({"DBUS_SESSION_BUS_ADDRESS": "unix:abstract=/tmp/dbus-x"}, "not in the private runtime dir"),
                              ({"WAYLAND_DISPLAY": ""}, "wayland-0"),
                              ({"WAYLAND_DISPLAY": "/run/user/1000/wayland-1"}, "absolute path"),
                              ({"DISPLAY": ":0.0"}, "DISPLAY is the real one"),
                              ({"XDG_RUNTIME_DIR": ""}, "XDG_RUNTIME_DIR is unset"),
                              ({"QT_QPA_PLATFORMTHEME": "kde"}, "QT_QPA_PLATFORMTHEME"),
                              ({"GTK_USE_PORTAL": "1"}, "portals")]:
            with self.subTest(change=change):
                self.assertTrue(any(words in p for p in check(dict(SEALED, **change))), check(dict(SEALED, **change)))

    def test_a_visible_real_socket_is_refused(self):
        self.assertTrue(any("compositor socket is reachable" in p for p in check(visible=PRIVATE | {"/run/user/1000/wayland-1"})))
        self.assertTrue(any("session bus is reachable" in p for p in check(visible=PRIVATE | {"/run/user/1000/bus"})))

    def test_a_missing_private_compositor_is_refused(self):
        self.assertTrue(any("no private compositor socket" in p for p in check(visible={"/tmp/h/run/bus"})))

    def test_a_bus_that_can_start_desktop_services_is_refused(self):
        for name in ["org.freedesktop.portal.Desktop", "org.freedesktop.impl.portal.desktop.kde", "org.freedesktop.secrets",
                     "org.kde.kwalletd6", "org.freedesktop.Notifications"]:
            with self.subTest(name=name):
                self.assertTrue(any(name in p for p in check(names=["org.a11y.Bus", name])))
        self.assertTrue(any("could not list" in p for p in check(names=None)))

    def test_bus_path_reads_unix_addresses(self):
        self.assertEqual(headless_guard.bus_path("unix:path=/a/bus,guid=1"), "/a/bus")
        self.assertEqual(headless_guard.bus_path("unix:abstract=/x"), "")


if __name__ == "__main__":
    unittest.main()
