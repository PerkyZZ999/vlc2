# Requirements

Status: The maintainer **confirmed** these requirements on 2026-10-12 ("Lock as proposed").
DESIGN_INVENTORY.md lists the Figma node IDs.

## Cross-cutting

### R-001 — Pixel-perfect fidelity (hard rule)
- **Description:** each implemented screen and component matches its Figma frame: layout, spacing, sizes, radii, colors, typography, icons, blur and shadow.
- **Priority:** must
- **Acceptance:**
  - [ ] The test renders each screen offscreen at 1920×1080 (dialogs at their frame size), scale 1.0, with fixture data that mirrors the Figma content. Against the Figma PNG export, at most 0.5% of pixels differ by more than ΔE 2.3. The test masks the video and thumbnail regions.
  - [ ] A manual overlay review (50% opacity) shows no visible offset over 1 px.
  - [ ] Colors come only from the token table. QML has no hard-coded hex values outside `Theme`.
- **Validation method:** automated visual-diff test per screen, plus manual overlay review.

### R-002 — Theming
- **Description:** Dark, Light and System themes, plus 9 accent presets, switch live without a restart.
- **Acceptance:**
  - [ ] Each theme/accent combination re-renders all open views.
  - [ ] Light screens pass R-001 against `Player - Light` and the light variants.
- **Validation method:** visual diff + manual.

## MVP — Player

### R-010 — Open and play media
- **Acceptance:**
  - [ ] Open through the file dialog, drag-and-drop, CLI argument and "Open network stream" (URL).
  - [ ] All formats that the system libmpv supports play.
  - [ ] Corrupt or unsupported files show an error, never a crash.
- **Validation method:** integration test with a fixture corpus + manual.

### R-011 — Player window and control bar (`Player` frames)
- **Acceptance:**
  - [ ] Frameless window with a custom title bar: logo, menu, sidebar toggle, breadcrumb, centered title, minimize/maximize/fullscreen/close.
  - [ ] Control bar with prev, play/pause, next, current time, seek bar, duration, volume meter and mute, audio, subtitles, settings, playlist.
  - [ ] Current Time and Duration popovers per their component frames.
- **Validation method:** visual diff + manual.

### R-012 — Playback control
- **Acceptance:**
  - [ ] Seek is accurate to ±1 frame on keyframe-rich files.
  - [ ] Volume 0–100%+, as the design allows.
  - [ ] Fullscreen.
  - [ ] The shortcuts in the `Keyboard Shortcuts` screen work.
- **Validation method:** unit tests on the core + manual.

### R-013 — Tracks and subtitles
- **Acceptance:**
  - [ ] Switch audio and subtitle tracks.
  - [ ] Load an external subtitle.
  - [ ] The "Add Subtitles to Playlist/Folder" flow (4 frames) works end to end.
- **Validation method:** integration + manual.

### R-014 — Music mode (`Player - Music`)
- **Acceptance:**
  - [ ] Album art with a blurred backdrop.
  - [ ] Title and artist.
  - [ ] Waveform seek bar computed from the audio.
  - [ ] ±10 s buttons.
- **Validation method:** visual diff + manual.

### R-015 — Hide-UI mode and auto-hide
- **Acceptance:**
  - [ ] Matches `Player - hide UI`.
  - [ ] The controls hide automatically after inactivity and return when the mouse moves.
- **Validation method:** visual diff + manual.

### R-016 — Mini-player
- **Acceptance:**
  - [ ] The floating mini-player from the library screens and the `Miniplayer` component.
  - [ ] The mini-player keeps playing while the user browses.
- **Validation method:** visual diff + manual.

## MVP — Library

### R-020 — Sidebar and Home
- **Acceptance:**
  - [ ] Sidebar with Home, Videos, Music, Network, Playlists, Recent, Add item.
  - [ ] Home has the rows Continue Watching, Listen Again and Frequently Visited Folders.
- **Validation method:** visual diff + manual.

### R-021 — Folder browser
- **Acceptance:**
  - [ ] Breadcrumb and back/forward.
  - [ ] Grid and list views.
  - [ ] Sort options and view options menus.
  - [ ] Search.
  - [ ] Item count.
  - [ ] The app generates and caches thumbnails.
  - [ ] Context menus (file, folder, playlist, right-click).
- **Validation method:** visual diff + integration (scanner).

### R-022 — Playlists, queue and recent
- **Acceptance:**
  - [ ] Create a playlist (`new playlist` dialog).
  - [ ] Add and remove items.
  - [ ] The playlist panel in the player.
  - [ ] Recent list.
  - [ ] The app stores the resume position per file.
- **Validation method:** unit (store) + manual.

## MVP — Settings, onboarding, dialogs

### R-030 — Settings window
- **Acceptance:**
  - [ ] All 13 categories render per Figma, including search and "Advanced Options".
  - [ ] Functional in the MVP: General, Interface, Playback, Video, Audio, Subtitles, Controls, Library.
  - [ ] Privacy, Network, Performance, Recording and Extensions render. Their options stay inert (shown disabled) until "Later".
- **Validation method:** visual diff + unit (settings persistence).

### R-031 — Onboarding (first run)
- **Acceptance:**
  - [ ] The 11 onboarding frames as a wizard (theme, accent, …).
  - [ ] The choices persist.
  - [ ] The onboarding shows only on the first run.
- **Validation method:** visual diff + manual.

### R-032 — Dialogs
- **Acceptance:**
  - [ ] Open network stream, Keyboard Shortcuts, new playlist, Add Subtitles (R-013).
- **Validation method:** visual diff + manual.

## Non-functional (MVP)
- **N-001 Performance (target: match or beat VLC):** on the Arc B580 of the maintainer. The maintainer asked for this update on 2026-10-12.
  - 1080p at 120 fps and 4K (2160p) at 60 fps (H.264/HEVC/AV1/VP9), with hwdec.
  - Zero dropped or delayed frames over a 5-minute run (mpv `frame-drop-count`/`vo-delayed-frame-count` = 0).
  - The UI renders at the display refresh rate with the overlays visible.
  - Cold start to an interactive window in under 1.5 s.
  - CPU and GPU use at or below VLC 3.x on the same files, measured side by side.
- **N-002 Reliability:** no crash across the fixture corpus or a one-week daily-use trial.
- **N-003 Privacy:** no network access except streams that the user requests and the opt-in update lookup (`check_updates`).
- **N-004 Accessibility:** every control is keyboard-reachable and has an accessible name.
- **N-005 Platform:** Linux x86_64, KDE Plasma Wayland and X11.
- **N-006 Licensing:** the dependency set stays GPL-compatible.

## Later (post-MVP, still pixel-perfect when built)
- L-001 Customize-player toolbar editor (9 frames)
- L-002 Video panels: Essential, Crop, Colors, HDR options
- L-003 Audio panels: Equalizer + presets, Compressor, Spatializer, Stereo Widener, Visualizer
- L-004 Functional Privacy, Network (SMB/UPnP browse), Performance, Recording, Extensions settings
- L-005 Profiles, chapters, bookmarks, favorites, snapshot, record, PiP
- L-006 Windows build, then macOS
- L-007 Localization beyond English

## Non-goals
See BRIEF.md.
