<p align="center">
  <img src="crates/vlc2-app/qml/Vlc2/Ui/icons/mediacone.svg" width="96" height="96" alt="MediaCone">
</p>

<h1 align="center">MediaCone</h1>

<p align="center">
  <strong>A modern take on the VLC interface.</strong><br>
  A Linux media player built with Rust, Qt Quick and libmpv.
</p>

<p align="center">
  <a href="https://github.com/PerkyZZ999/MediaCone/releases/tag/v0.1.0">Download v0.1.0</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#keyboard-shortcuts">Keyboard shortcuts</a> ·
  <a href="https://github.com/PerkyZZ999/MediaCone/issues">Report an issue</a>
</p>

![Dark library view with episode thumbnails and a video playing in the mini player](.github/assets/library.png)

Browse a season while the current episode keeps playing in the corner. Open a folder of music, queue an album or jump back to a film from **Continue Watching**. Your library, playlists and playback history stay on your computer.

**MediaCone** is an independent project by [PerkyZZ999](https://github.com/PerkyZZ999), inspired by [Juxtopposed’s VLC redesign](https://www.figma.com/community/file/1691465999134370980). It has no affiliation with VideoLAN or the official VLC media player.

## Inside the player

| Video · Light theme | Music · Dark theme |
|:---:|:---:|
| [![Video playback with the episode browser open](.github/assets/video.png)](.github/assets/video.png) | [![Music playback with album art, a track list and a seek waveform](.github/assets/music.png)](.github/assets/music.png) |

*Screenshots from the v0.1.0 build using sample media.*

- **Library** — Index folders, browse thumbnails, search your collection and resume unfinished videos.
- **Playback** — Open local files, playlists or network streams. Switch audio tracks, load external subtitles and jump between chapters.
- **Sound and picture** — Adjust the equalizer, fine-tune subtitle timing and save named presets for individual settings panels.
- **Desktop controls** — Use media keys and the KDE media widget via MPRIS, or keep playback visible in the mini player.

## Run on Linux

Download the **[Linux x86_64 archive](https://github.com/PerkyZZ999/MediaCone/releases/download/v0.1.0/mediacone-0.1.0-linux-x86_64.tar.gz)** and its [SHA256SUMS](https://github.com/PerkyZZ999/MediaCone/releases/download/v0.1.0/SHA256SUMS) file into the same directory.

```sh
sha256sum -c SHA256SUMS
tar -xzf mediacone-0.1.0-linux-x86_64.tar.gz
cd mediacone-0.1.0-linux-x86_64
./vlc2
```

This build uses system libraries. It was tested with **Qt 6.12.1** and **mpv 0.42.0** on KDE Wayland. It requires matching Qt private APIs, the QML, Quick, SVG and Widgets modules, OpenGL, `libmpv.so.2`, glibc 2.39 or newer and the C++ runtime. If your distribution ships a different Qt version, build against your local libraries.

The executable retains the original `vlc2` name so existing scripts, settings and libraries keep working.

## Build from source

Development targets **Linux x86_64**, primarily KDE Plasma on Wayland. You’ll need the following to build the player.

- Rust 1.89 or newer, Cargo, a C++ compiler and `pkg-config`
- Qt 6.10 or newer with QML, Quick, SVG, Widgets, matching private headers and `qmake6` on your `PATH`
- libmpv and its development headers

```sh
git clone https://github.com/PerkyZZ999/MediaCone.git
cd MediaCone
cargo build --locked --release -p vlc2-app
./target/release/vlc2
```

Install FFmpeg and `ffprobe` for clips and cue detection, and `curl` for downloads.

For file manager integration, install the executable in a directory on your `PATH` and register the desktop entry.

```sh
install -Dm755 target/release/vlc2 "$HOME/.local/bin/vlc2"
install -Dm644 crates/vlc2-app/qml/Vlc2/Ui/icons/mediacone.svg "$HOME/.local/share/icons/hicolor/scalable/apps/mediacone.svg"
install -Dm644 packaging/vlc2.desktop "$HOME/.local/share/applications/vlc2.desktop"
```

## Try it from the terminal

Once `vlc2` is on your `PATH`, you can open several files in order, start partway through a movie or index a folder.

```sh
vlc2 "Episode 01.mkv" "Episode 02.mkv"
vlc2 --fullscreen --start-time 90 --sub-file "Film.srt" "Film.mkv"
vlc2 --add-folder "$HOME/Videos"
vlc2 --help
```

## Keyboard shortcuts

| Action | Default keys |
|---|---|
| Play or pause | <kbd>Space</kbd> |
| Seek backward or forward | <kbd>←</kbd> / <kbd>→</kbd> |
| Change volume or mute | <kbd>↑</kbd> / <kbd>↓</kbd> / <kbd>M</kbd> |
| Toggle fullscreen or leave it | <kbd>F</kbd> / <kbd>Esc</kbd> |
| Cycle subtitles or audio tracks | <kbd>V</kbd> / <kbd>B</kbd> |
| Show the queue or library | <kbd>Q</kbd> / <kbd>L</kbd> |
| Open a file, folder or stream | <kbd>Ctrl+O</kbd> / <kbd>Ctrl+F</kbd> / <kbd>Ctrl+N</kbd> |
| Open settings | <kbd>Ctrl+P</kbd> |

## Development status

This is an early build. Some controls remain disabled. X11, sustained 4K playback and the week-long daily-use trial are still on the [validation checklist](docs/project/STATE.md).

Rapid file switching has triggered an [Intel VA-API driver crash](docs/upstream/mpv-vaapi-render-api-crash.md) on the development machine. If you encounter it, try `VLC2_HWDEC=vaapi-copy vlc2` or use `VLC2_HWDEC=no vlc2` for software decoding.

<details>
<summary>Local data and bug reports</summary>

By default, settings live in `~/.config/vlc2/settings.toml` and the library database in `~/.local/share/vlc2/library.db`. The app follows the XDG base directory settings.

When [filing an issue](https://github.com/PerkyZZ999/MediaCone/issues/new), include the steps to reproduce, your Linux distribution, session type, GPU, Qt and mpv versions, and the output of `vlc2 --version`. Remove private paths and stream credentials from logs.

</details>

## Under the hood

Rust manages playback, the SQLite library, settings and desktop integration. Qt Bridge connects those services to the QML views. A small C++ item renders video through libmpv and OpenGL.

<!-- Cards generated by https://embedui.dev -->
<p align="center">
  <a href="https://github.com/PerkyZZ999/MediaCone"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://cdn.embedui.dev/v1/github/repo/PerkyZZ999/MediaCone.svg?theme=obsidian&showLatestRelease=false&showLicense=false&width=410">
    <img alt="MediaCone on GitHub: live stars, forks, open issues and language" src="https://cdn.embedui.dev/v1/github/repo/PerkyZZ999/MediaCone.svg?theme=light&showLatestRelease=false&showLicense=false&width=410" width="414" height="220" align="top"></picture></a>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/tech-stack-dark.svg">
    <img alt="Tech stack with Rust, QML, Qt Bridge, libmpv, C++, OpenGL, SQLite, D-Bus, and Linux" src=".github/assets/tech-stack-light.svg" width="414" height="220" align="top">
  </picture>
</p>

[Architecture](docs/project/ARCHITECTURE.md) · [Roadmap](docs/project/ROADMAP.md) · [Design states](docs/design/STATES.md) · [Validation history](docs/project/VALIDATION.md)

<details>
<summary>Build and test the workspace</summary>

The graphical suites use an isolated KWin session. Install `kwin_wayland`, Xwayland, `dbus-run-session`, Bubblewrap, FFmpeg, socat, Python 3, curl and the Qt test tools. For the accessibility check, use a Python interpreter with PyGObject and the AT-SPI 2.0 bindings.

```sh
cargo build --locked --workspace
cargo test --locked --workspace
tests/qml/run.sh           # Offscreen QML tests
tests/visual/run.sh        # Compare rendered scenes with Figma references
python3 tests/app/run.py   # Exercise the running app
tests/cli/run.sh           # Command-line playback and playlists
tests/mpris/run.sh         # Desktop media controls
tests/a11y/run.sh          # Accessible names over AT-SPI
tests/corpus/run.sh        # Generated and malformed media
tests/perf/run.sh          # Playback performance
```

</details>

## License and credits

The project’s code is licensed under [GPL-3.0-or-later](LICENSE).

**Interface design** by [Juxtopposed](https://www.youtube.com/@juxtopposed). Explore the [Figma Community file](https://www.figma.com/community/file/1691465999134370980) or watch [I Redesigned VLC After 25 Years](https://www.youtube.com/watch?v=ERFeOgqk324).

The interface uses [Inter](crates/vlc2-app/fonts/Inter-LICENSE.txt) and [DM Mono](crates/vlc2-app/fonts/DMMono-LICENSE.txt) under the SIL Open Font License.
