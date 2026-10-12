# VLC v2: design summary and plan

Source: Figma `VLC Redesign (Community)`, file key `vu6RUz6qSWnc4OBdycLgy3`, single page `0:1`, about 100 top-level frames.

## 1. What the design contains

### Screens (1920×1080 unless noted)
| Area | Frames | Notes |
|---|---|---|
| Player (video) | 7 × `Player` | Frameless window: custom title bar (logo, `⋯` menu, sidebar toggle, breadcrumb, centered title, window buttons). Bottom bar: prev / play / next, current time, seek bar (orange fill), duration, volume meter, audio, subtitles, settings, playlist |
| Library | inside `Player` frames | Left sidebar (Home, Videos, Music, Network, Playlists, Recent, Add item). Home view has rows for Continue Watching, Listen Again and Frequently Visited Folders. Folder view is a grid or list with breadcrumb, sort, view toggle and search. A floating mini-player sits bottom-right |
| Player – Music | 2 | Large album art over a blurred backdrop, title and artist. Seek bar is a waveform. Has ±10s skip buttons |
| Player – hide UI / Light | 1 + 1 | Chrome-less mode. Light theme variant |
| Player – customize | 9 | Drag-and-drop toolbar editor with about 30 items (spacer, divider, speed, ±10/15s, stop, repeat, shuffle, record, snapshot, PiP, HDR, zoom, chapters, bookmarks, etc.) |
| Settings (1048×865) | 19 | Search plus categories: General, Interface, Privacy, Controls, Playback, Video, Audio, Subtitles, Library, Network, Performance, Recording, Extensions. Each category has an "Advanced Options" expander |
| Dialogs | 7 | Add subtitles to playlist/folder (4 steps), keyboard shortcuts, open network stream, new playlist |
| Onboarding (1090×759) | 11 | Wizard steps covering theme (Light/Dark/System) and accent color among others |

### Components
Controls sheet, sidebar, Button, Toggle (ON/OFF pill), Dropdown, Values/slider, setting category, option rows, context menus (generic, file, folder, playlist, right-click), Sorting/View options, thumbnail, media/playlist cards, Miniplayer, volume, Current Time/Duration popovers, subtitle pickers, Profiles. Panels: Video (Essential, Crop, Colors, HDR), Audio (Equalizer + presets, Compressor, Spatializer, Stereo Widener, Visualizer). About 670 icon instances.

### Tokens (Figma variables, Dark)
| Token | Value |
|---|---|
| Accent/Main, Accent/Logo | `#D37918` |
| BG/Accent Bright | `#371F06` |
| BG/B2 · B1 Transparent · A4 · A3 | `#090909` · `#0E0E0E` · `#191919` · `#1B1B1B` |
| FG/A1 · A2 · A3 · A4 · B1 | `#969696` · `#8F8F8F` · `#6B6B6B` · `#404040` · `#161616` |
| Divider/Dim · Bright | `#222222` · `#373737` |
| Effect `bg blur` | background blur, radius 50 |

The design offers 9 accent presets: orange, red, olive, green, teal, blue, purple, pink and grey. Light theme tokens exist only on the Light frame and have not been extracted yet.

## 2. Architecture

```
vlc2/
  crates/
    core/      playback engine (libmpv via render API), events, tracks, filters
    library/   media scan, SQLite (rusqlite), thumbnails, watch history
    settings/  typed config (serde + TOML), profiles, shortcuts
    app/       UI binding layer + main()
  ui/          QML (or .slint) screens + components generated from Figma tokens
```

- **Playback:** libmpv via the render API, which brings FFmpeg, hardware decoding, subtitles (libass), HDR tone mapping and audio filters (EQ and compressor through lavfi). Codecs are not rewritten.
- **Library:** `notify` for folder watching, `ffprobe` or mpv for metadata, cached thumbnails.
- **Design tokens:** a script exports Figma variables to a single theme file, so changing the accent color only swaps tokens.

## 3. UI toolkit comparison

| | Qt6/QML + cxx-qt | Slint | GPUI |
|---|---|---|---|
| Video embedding | Proven (mpv's official Qt Quick example; VLC 4 uses QML) | OpenGL underlay works but is less flexible | No external GPU texture API. Frames would need CPU copies, which is weak for 4K |
| Design features (blur, popovers, drag-drop, animations) | Full | Mostly (no native backdrop blur) | Good, but low-level |
| Maturity and docs | Very high | Good | Pre-1.0, sparse docs, built for Zed |
| Rust purity | Rust core with a QML UI. Needs a C++ toolchain and Qt | Pure Rust | Pure Rust |
| Packaging | Heavy (Qt runtime about 40–80 MB) | Light | Light |

**Recommendation: Qt6/QML with cxx-qt.** This design is VLC-scale: frosted-glass blur, a drag-and-drop toolbar editor, many popovers and 13 settings categories. QML is the most proven way to put that UI on top of a video surface. All logic stays in Rust; only the view layer is QML. Choose Slint instead only if a 100% Rust toolchain matters more than you'd lose on the UI side. GPUI is not recommended for a video player today.

## 4. Phases
1. **Skeleton:** workspace, cxx-qt and libmpv building on Linux, Windows and macOS. Frameless window with title bar and bottom bar. Opening a file plays it.
2. **Player:** seek, volume, tracks, subtitles, fullscreen, hide-UI mode, keyboard shortcuts, mini-player, music mode with waveform.
3. **Library:** sidebar, Home rows, folder browser, search and sort, playlists, recent and continue-watching.
4. **Settings and onboarding:** all 13 categories wired to mpv options, theme and accent switching, Light theme.
5. **Advanced:** toolbar customizer, video and audio effect panels, network streams, recording, profiles.
6. **Release:** installers (MSI, DMG, AppImage/Flatpak) and CI.
