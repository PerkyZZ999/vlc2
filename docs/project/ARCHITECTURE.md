# Architecture

Consistent with locks D-001…D-007, D-011, D-012 and assumptions D-008/D-009.

## Overview
A single desktop process. The Rust crates own every piece of state and behaviour; QML is a pixel-perfect view layer built from Figma tokens and components; one C++ Qt Quick item draws mpv's video into the scene graph.

```
┌──────────────────────── QML (views only) ────────────────────────┐
│ Screens: Player · Music · Library · Settings · Onboarding · Dlgs │
│ Components: Button, Toggle, Dropdown, SeekBar, Volume, Menu, …   │
│ Theme singleton (tokens, accents, dark/light)   MpvVideoItem (C++)│
└──────────────▲──────────────────────────────────────▲────────────┘
               │ qtbridge #[qobject] properties/slots   │ mpv_handle*
┌──────────────┴──────────── vlc2-app (Rust) ──────────┴────────────┐
│ PlayerBridge · LibraryModels (QListModel) · SettingsBridge ·      │
│ ThemeBridge · ShortcutsBridge  ← QmlMethodInvoker (cross-thread)  │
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
    vlc2-library/            Folder scanner (walkdir + notify), SQLite store (rusqlite), metadata, thumbnail cache, history/resume, playlists. No Qt.
    vlc2-settings/           Typed settings (serde + TOML), defaults, migrations by version field, keyboard shortcut map. No Qt.
    vlc2-video/              C++ MpvVideoItem + build.rs (qt-build-utils moc, cc). Exposes `register()`.
    vlc2-app/                Binary: qtbridge QObjects, QML loading, CLI args, screenshot mode for visual tests.
  qml/Vlc2/
    Theme/                   Theme.qml singleton: Figma tokens for Dark/Light, accent presets, typography, radii, spacing, effects
    Components/              One QML file per Figma component (Button, Toggle, Dropdown, Values, SettingCategory, ContextMenu, …)
    Screens/                 Player/, Library/, Settings/, Onboarding/, Dialogs/
  assets/                    fonts/ (bundled Figma fonts), icons/ (SVG exported from Figma)
  tools/visual-diff/         Rust CLI: compare app screenshot vs Figma reference (ΔE2000, masks) → report
  tests/visual/              reference/<node-id>.png (Figma exports), masks/, fixtures/ (fake library data matching Figma content)
  docs/project/              workflow artifacts; docs/design/STATES.md (D-012)
  spikes/                    disposable experiments
```

## Components
| Component | Responsibility | Notes |
|---|---|---|
| vlc2-core | Own the `Mpv`; expose typed commands (open, play/pause, seek, volume, tracks, sub-add, speed) and a stream of `PlayerEvent`s (time, duration, pause, tracks, eof, errors) | Event thread runs `wait_event` and observes properties; no GUI-thread polling (spike learning) |
| vlc2-video | Draw frames from the mpv render API into a QQuickFramebufferObject | Lazy render context; emits `ready()`; no ADVANCED_CONTROL; OpenGL backend forced (D-009) |
| vlc2-library | Index media folders, keep the DB current, provide queries for Home rows, folders, search, recents, playlists | Background thread; results posted to Qt through QmlMethodInvoker |
| vlc2-settings | Load and save settings; map settings to mpv options | Pure Rust, unit-tested |
| vlc2-app | Bridge everything to QML; window and shortcuts; CLI | Only crate that depends on `qtbridge` (risk 1 isolation) |
| QML Theme/Components/Screens | Pixel-perfect views; no business logic | Colors only from Theme tokens (R-001) |

## Data flow
- **User action:** QML calls a slot on PlayerBridge, which calls vlc2-core, which sends an mpv command (thread-safe client API).
- **Playback state:** the mpv event thread turns events into `PlayerEvent`s and calls `invoke_method!(invoker, "applyEvent", …)`. On the Qt thread, the bridge updates properties and emits notify signals, and QML rebinds.
- **Video:** mpv's update callback fires `frameReady` (queued), then `update()` on the item, then the render thread calls `mpv_render_context_render` into the FBO.
- **Library:** the scanner thread writes to SQLite, then calls `invoke_method!` with "libraryChanged", and the QListModel reloads the affected rows.

## Trust & boundaries
- **Authn/z:** none (local single-user app).
- **Untrusted input:** media files and URLs are parsed by FFmpeg/mpv; subtitle files by libass. No custom parsers in C/C++.
- **Data sensitivity:** watch history and library paths. Local only, in `~/.local/share/vlc2/library.db`; settings in `~/.config/vlc2/settings.toml`.
- **Retention/deletion:** "Clear history" (Privacy settings, Later) deletes the history rows. Removing the XDG dirs resets everything.
- **External calls:** only user-requested streams; the update check stays off until a release channel exists.

## Failure modes
| Failure | Detection | Response / recovery |
|---|---|---|
| mpv fails to open a file | `end-file` event with error | Inline error state in the player (D-012); stay usable |
| Render context creation fails | `mpv_render_context_create` < 0 | Log; show an error state; audio continues |
| Qt Bridge borrow conflict (RefCell panic) | panic | Keep `&mut self` slots short; no re-entrant calls from slots into QML |
| DB corruption or schema mismatch | rusqlite error at open | Back up and rebuild the index (the library is derived data) |
| Settings parse error | serde error | Fall back to defaults; keep the bad file as `.bak`; notify |

## Test strategy
- **Unit:** vlc2-settings (defaults, round trip, migrations), vlc2-library (scanner on temp dirs, queries), vlc2-core (command mapping; integration with real libmpv using `ao=null` on fixture media).
- **Visual (R-001):** `vlc2-app --screenshot <screen> --theme <dark|light> --out x.png` renders a screen with fixtures at its Figma size and scale 1.0. `tools/visual-diff` compares it with `tests/visual/reference/<node>.png`. Pass: ≤ 0.5% of unmasked pixels with ΔE2000 > 2.3. References are exported from Figma with the MCP `get_screenshot` at native size.
- **Manual:** slice demo on the maintainer's machine; overlay review; state showcase (D-012).
- **Risk-specific:** a 4K HEVC/AV1 hwdec check (`hwdec-current` property is not `no`, and the dropped-frames counter stays at 0).

## Operability
- **Config:** `settings.toml`. Env overrides for debugging (`VLC2_MSG`, `VLC2_HWDEC`, `VLC2_AO`, `VLC2_MPV_IPC` = mpv JSON IPC socket path).
- **Secrets:** none.
- **Logging:** `tracing` to stderr, plus a file when "Save a log" is on; mpv log messages are forwarded at a mapped level.
- **Rollback:** local git; each slice is committed after its gate passes.

## Alignment to locks
- D-001 → vlc2-core on libmpv2. D-002/D-003 → only vlc2-app touches qtbridge; C++ only in vlc2-video. D-004 → build.rs finds `qmake6` ≥ 6.10 and fails clearly otherwise. D-005 → Linux only; no Windows code paths yet. D-006 → local git only. D-007 → Theme tokens + visual diff gate. D-011 → VLC branding assets. D-012 → STATES.md + Theme state tokens.
