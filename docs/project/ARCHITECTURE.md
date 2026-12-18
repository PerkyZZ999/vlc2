# Architecture

This architecture agrees with the locked decisions D-001…D-007, D-011, D-012 and the assumptions D-008/D-009.

## Overview
VLC2 is a single desktop process. The Rust crates own all state and behavior. QML is a pixel-perfect view layer, built from Figma tokens and components. One C++ Qt Quick item, the video item, draws the mpv video into the scene graph.

```
┌──────────────────────── QML (views only) ────────────────────────┐
│ Screens: Player · Music · Library · Settings · Onboarding · Dlgs │
│ Components: Button, Toggle, Dropdown, SeekBar, Volume, Menu, …   │
│ Theme singleton (tokens, accents, dark/light)   MpvVideoItem (C++)│
└──────────────▲──────────────────────────────────────▲────────────┘
               │ qtbridge #[qobject] properties/slots   │ mpv_handle*
┌──────────────┴──────────── vlc2-app (Rust) ──────────┴────────────┐
│ PlayerBridge · LibraryBridge · SettingsBridge · AppContext        │
│                ← QThreadHandle (cross-thread)                     │
└──────▲────────────────▲──────────────────▲────────────────────────┘
       │                │                  │
  vlc2-core        vlc2-library        vlc2-settings
  (mpv client,     (scanner, SQLite,   (serde/TOML, XDG,
   event thread)    thumbnails)         shortcuts map)
```

## Repository layout
```
VLC2/
  Cargo.toml                 workspace
  crates/
    vlc2-core/               Player: mpv wrapper (libmpv2), commands, property observation, event thread → channel. No Qt.
    vlc2-library/            Folder scanner (walkdir), SQLite store (rusqlite), metadata, thumbnail cache, history/resume, playlists. No Qt.
    vlc2-settings/           Typed settings (serde + TOML), defaults, migrations by version field, keyboard shortcut map. No Qt.
    vlc2-video/              C++ MpvVideoItem + build.rs (qt-build-utils moc, cc). Exposes `register()`.
    vlc2-desktop/            D-Bus (zbus): MPRIS2, sleep and screen inhibition. No Qt.
    vlc2-app/                Binary: qtbridge QObjects, QML loading, CLI args, screenshot mode for visual tests.
                             player.rs (+ player/: audio, events, files), library.rs (+ library/: links, thumbnails), notifier.rs
    vlc2-app/fonts/          bundled Figma fonts (Inter, DM Mono)
    vlc2-app/qml/Vlc2/Ui/    QML module Vlc2.Ui: Main.qml, Theme.qml singleton (Figma tokens, accents, typography), Hotkeys.qml,
                             Stored.qml (settings reads), controls/SliderTrack.qml, dialogs/DialogWindow.qml (dialog windows),
                             primitives/, controls/, player/, library/, settings/, dialogs/, onboarding/, screens/, views/, scenes/, icons/
  design/figma/              Figma export: file.json, PNG renders, SVG components (tools/figma-export.py)
  vendor/qtbridge-runtime/   vendored qtbridge runtime
  packaging/                 vlc2.desktop
  tools/visual-diff/         Rust CLI: compare app screenshot vs Figma reference (ΔE2000, masks) → report
  tools/                     headless.sh (private KWin session), no-portals.env, qmllint.sh, figma-*.py + figma_tree.py, hwdec-check.sh
  tests/visual/              cases.txt (visual cases), figma/ (Figma references), fixtures/ (fake library data matching Figma content)
  tests/                     qml/, app/ (+ flowlib.js), a11y/, mpris/, cli/, corpus/, perf/, soak/ (see AGENTS.md); lib.sh is shared by the GUI scripts
  docs/project/              workflow artifacts; docs/design/STATES.md (D-012)
```

## Components
| Component | Responsibility | Notes |
|---|---|---|
| vlc2-core | Own the `Mpv`; expose typed commands (open, play/pause, seek, volume, tracks, sub-add, speed) and a stream of `PlayerEvent`s (time, duration, pause, tracks, eof, errors) | The event thread runs `wait_event` and observes properties; no GUI-thread polling (lesson from the spike) |
| vlc2-video | Draw frames from the mpv render API into a QQuickFramebufferObject | Lazy render context; emits `ready()`; no ADVANCED_CONTROL; forces the OpenGL backend (D-009) |
| vlc2-library | Index media folders, keep the DB current, provide queries for Home rows, folders, search, recents, playlists | Background thread; a `QThreadHandle` posts the results to Qt |
| vlc2-settings | Load and save settings, profiles and shortcuts | Pure Rust, unit-tested |
| vlc2-app | Bridge QML to Rust, map preferences to mpv options, handle playback requests, window actions, shortcuts and CLI | Only crate that depends on `qtbridge` (risk 1 isolation) |
| QML Theme/Components/Screens | Pixel-perfect views; no business logic | Colors only from Theme tokens (R-001) |

## Data flow
- **User action:** QML calls a slot on PlayerBridge. PlayerBridge calls vlc2-core. vlc2-core sends an mpv command (thread-safe client API).
- **Preferences.** On a settings change, `SettingsEffects.qml` forwards one snapshot from `SettingsBridge` to the library and player bridges. Rust maps the stored rows to options, resets previously applied options that disappeared and applies session overrides. Panel presets store the backing rows in the active profile (D-074).
- **Navigation and queues.** The library and sidebar each own an instance of `LibraryNavigation.qml` for their view history. Rust groups the playlist tree and sorts queue entries by index so duplicate paths stay distinct.
- **Player state.** The mpv thread queues each `PlayerEvent`. All senders for a bridge share one pending wakeup. The Qt callback clears that flag before draining the queue, so a concurrent sender can schedule another turn. The bridge applies events in order, emits QML notifications and publishes a desktop snapshot if needed.
- **Desktop.** MPRIS and sleep inhibition connect to D-Bus on their own threads. Playback ticks update an atomic position in microseconds. Seeks also send a signal. The inhibitor receives changes to the requested state.
- **Video:** the mpv update callback queues `update()` on the video item through the application object, guarded by a `QPointer`, since the threaded render loop may free the renderer after the item. The renderer copies the mpv handle and the window in `synchronize()`. The render thread then calls `mpv_render_context_render` into the FBO.
- **Library:** the scanner thread writes to SQLite with its own connection and reuses one private mpv instance for successful music probes in that scan. It drops the instance on a failed load. A `Notifier` delivers `Scanned` to the bridge. The thumbnail worker sends `Thumbnails` in batches. On the Qt thread, `LibraryBridge::pump_events` raises its `revision`, and the QML bindings that read `revision` run their queries again.

## Trust & boundaries
- **Authn/z:** none (local single-user app).
- **Untrusted input:** FFmpeg/mpv parse media files and URLs. libass parses subtitle files. The project has no custom parsers in C/C++.
- **Data sensitivity:** watch history and library paths. The data stays local, in `~/.local/share/vlc2/library.db`. Settings are in `~/.config/vlc2/settings.toml`.
- **Retention/deletion:** "Clear history" (Privacy settings, Later) deletes the history rows. To reset all data, remove the XDG dirs.
- **External calls:** only streams that the user requests. There is no update lookup until a release channel exists.

## Failure modes
| Failure | Detection | Response / recovery |
|---|---|---|
| mpv fails to open a file | `end-file` event with error | Inline error state in the player (D-012); stay usable |
| Render context creation fails | `mpv_render_context_create` < 0 | Log; show an error state; audio continues |
| Qt Bridge borrow conflict (RefCell panic) | panic | Keep `&mut self` slots short; no re-entrant calls from slots into QML |
| DB corruption or schema mismatch | rusqlite error at open | Back up and rebuild the index (the library is derived data) |
| Settings parse error | serde error | Fall back to defaults; keep the bad file as `.bak`; notify |

## Test strategy
- **Unit:** vlc2-settings (defaults, round trip, migrations), vlc2-library (scanner on temp dirs, queries), vlc2-core (command mapping, and integration with real libmpv using `ao=null` on fixture media).
- **Visual (R-001):** `vlc2 --scene <Scene> --scene-background <hex> --fixtures tests/visual/fixtures --screenshot x.png` renders a scene with fixtures at its Figma size and scale 1.0; `--light` selects the light theme. `tools/visual-diff` compares the screenshot with its Figma reference in `tests/visual/figma/`. Each visual case in `tests/visual/cases.txt` sets its limit: at most 0.5 % (2 cases: 1 %) of unmasked pixels with ΔE00 > 2.3. The Figma references come from `tools/figma-export.py` at native size.
- **Manual:** slice demo on the maintainer's machine, overlay review, state showcase (D-012).
- **Risk-specific:** a 4K HEVC/AV1 test of hardware decoding: the `hwdec-current` property is not `no`, and the dropped-frames counter stays at 0.

## Operability
- **Config:** `settings.toml`. Env overrides for debugging: `VLC2_HWDEC`, `VLC2_AO` and `VLC2_MPV_IPC` (mpv JSON IPC socket path). `VLC2_LOG` sets the `tracing` filter (default `info`). `VLC2_QML_DIR` loads QML from a folder, for live editing.
- **Secrets:** none.
- **Logging:** `tracing` to stderr, plus a file when "Save a log" is on. The app forwards mpv log messages at a mapped level.
- **Rollback:** local git. Each slice gets a commit after its gate passes.

## Alignment to locks
Each locked decision maps to these parts of the architecture:

| Decision | Architecture |
|---|---|
| D-001 | vlc2-core on libmpv2 |
| D-002/D-003 | Only vlc2-app touches qtbridge; C++ only in vlc2-video |
| D-004 | build.rs finds `qmake6` ≥ 6.10, or fails with an explicit error |
| D-005 | Linux only; no Windows code paths yet |
| D-006, D-077 | Local commits and maintainer-approved GitHub pushes |
| D-007 | Theme tokens + visual diff gate |
| D-011 | VLC branding assets |
| D-012 | STATES.md + Theme state tokens |
