# VLC v2

A desktop media player in Rust that implements the Figma redesign of VLC by the maintainer (`VLC Redesign (Community)`) pixel for pixel. libmpv plays the media (FFmpeg, hardware decoding, libass). The UI is Qt 6 QML through Qt Bridge for Rust, with one small C++ item that draws the video.

"VLC v2" is a working name (D-011). The project is in development (slice S9, hardening) and has no release.

## Status

- MVP target: Linux x86_64 on KDE Wayland/X11 (D-005). Windows and macOS come later.
- Development is local. Nothing goes to GitHub before the MVP (D-006).
- Current state, open loops and the next task: [docs/project/STATE.md](docs/project/STATE.md).

## Requirements

- Rust 1.89 or newer (edition 2024)
- System Qt ≥ 6.10 with QtQml/QtQuick private headers, found through `qmake6` on `PATH` (D-004)
- System libmpv and a C++ compiler
- For the GUI test scripts: KWin (`kwin_wayland`), `dbus-run-session`, ffmpeg, socat, Python 3, curl

## Build and run

```sh
cargo build --workspace
cargo run -p vlc2-app -- path/to/file.mkv   # binary: target/debug/vlc2
```

To open files from the file manager, put `vlc2` on your `PATH` and copy the desktop entry:
`install -Dm644 packaging/vlc2.desktop ~/.local/share/applications/vlc2.desktop`.

## Tests

```sh
cargo test --workspace     # unit and libmpv integration tests
tests/qml/run.sh           # QML unit tests (offscreen)
tests/visual/run.sh        # screenshots compared with Figma references
python tests/app/run.py    # running-app flows
tests/a11y/run.sh          # screen-reader names over AT-SPI (N-004)
tests/corpus/run.sh        # robustness against generated media
tests/perf/run.sh          # performance (N-001)
```

The GUI scripts run inside a private KWin session (`tools/headless.sh`), which is invisible. No windows open on the desktop.

## Layout

| Path | Contents |
|---|---|
| `crates/vlc2-core` | mpv wrapper: commands, property observation, event thread |
| `crates/vlc2-library` | folder scanner, SQLite store, thumbnails, history, playlists |
| `crates/vlc2-settings` | typed TOML settings and the shortcut map |
| `crates/vlc2-video` | C++ `MpvVideoItem` (QML module `Vlc2.Video`) |
| `crates/vlc2-app` | the `vlc2` binary: Qt Bridge objects and the QML UI (`qml/Vlc2/Ui`) |
| `tools/visual-diff` | compares an app screenshot with a Figma reference |
| `tools/` | private KWin session, `hwdec` statistics, Figma export scripts |
| `packaging/` | the desktop entry (`vlc2.desktop`) |
| `tests/` | app, qml, visual, corpus and perf harnesses |
| `docs/project/` | brief, requirements, architecture, decisions, roadmap, validation log |
| `docs/design/STATES.md` | interaction states not drawn in Figma (D-012) |

## License

GPL-3.0-or-later (D-010). The maintainer must confirm the license before the project goes public.
