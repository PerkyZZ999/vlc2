# Roadmap (vertical slices)

Every slice ends with 4 items. The slice demonstrates its acceptance and has a visual diff for each screen it touches (R-001). Then comes a demo to the maintainer and a local git commit.

## Slice S0 — Toolchain and foundations on the maintainer's machine
- **Acceptance:** the spike plays a real file on the maintainer's GPU with correct colors and hardware decoding (`hwdec`) under Wayland. The workspace skeleton builds. The visual-diff tool compares one Figma component with its QML rendering.
- **Requirements:** enables all; R-001 (harness)
- **Validation:** device run log + screenshot; diff report
- **Status:** done (2026-10-12)

## Slice S1 — Player shell plays a file
- **Acceptance:** `vlc2 file.mkv` opens the frameless player (title bar + control bar) matching `Player` 247:445. Play/pause, seek, time and duration, volume and mute work.
- **Requirements:** R-010 (file/CLI), R-011, R-012 (part), R-001
- **Status:** done (2026-10-12); demo to the maintainer pending

## Slice S2 — Full player controls
- **Acceptance:** fullscreen, keyboard shortcuts (`Keyboard Shortcuts` screen), hide-UI + auto-hide, audio and subtitle track menus, external subtitles, Current Time/Duration popovers, drag-and-drop, Open network stream dialog.
- **Requirements:** R-010, R-012, R-013 (part), R-015, R-032 (part)
- **Status:** done (2026-10-12) with leftovers in W-027; demo to the maintainer pending

## Slice S3 — Music mode
- **Acceptance:** `Player - Music` frames: art, blurred backdrop, waveform seek bar, ±15 s (Figma draws 15 s skip buttons, so 15 replaces the 10 of R-014).
- **Requirements:** R-014
- **Status:** done (2026-10-12) for 4767:23726. The visual case `PlayerMusic@browser` also compares the second frame 4778:25123 (W-030). Demo to the maintainer pending.

## Slice S4 — Library: sidebar, Home, folder browser
- **Acceptance:** add a folder and the app scans it; Home rows; browser grid and list, sort, view options, search, breadcrumbs, thumbnails, context menus.
- **Requirements:** R-020, R-021
- **Status:** done (2026-10-13) with leftovers in W-045; demo to the maintainer pending

## Slice S5 — Playlists, recent, resume, mini-player
- **Requirements:** R-022, R-016, R-032 (new playlist)
- **Status:** done (2026-10-13) with leftovers in W-051 to W-053; demo to the maintainer pending

## Slice S6 — Settings window
- **Acceptance:** all 13 categories render pixel-perfect; the 8 functional ones persist and apply; search; Advanced Options.
- **Requirements:** R-030
- **Status:** done (2026-10-14) with leftovers in W-061 and W-063. All 13 categories match Figma, and values persist. Search, Advanced Options, dropdowns for 10 rows, buttons and the equalizer with presets work. About 30 settings act on playback. The app only stores the other settings.

## Slice S7 — Theming + onboarding
- **Acceptance:** Light/System themes, 9 accents live; onboarding on first run.
- **Requirements:** R-002, R-031
- **Status:** done (2026-10-14) with leftovers in W-071 and W-072. The onboarding shows on first run, with its shortcut set as defaults (D-015). Dark / Light / System and 9 accents switch live. The light theme is derived from Figma's one light frame (D-016). The maintainer reviews the light theme.

## Slice S8 — Remaining dialogs + subtitle flow
- **Acceptance:** the Add Subtitles to Playlist/Folder 4-step flow; the dialogs that are not done yet.
- **Requirements:** R-013, R-032
- **Status:** done (2026-10-14) with leftovers in W-027. Done: Add Subtitles, Keyboard Shortcuts, app and player menus, and queue / bookmarks / chapters. The playback panel and the video / audio / subtitle settings panels are also done. Profiles and the Open Recent submenu followed in W-083, and Add Subtitles in W-082.

## Slice S9 — MVP hardening
- **Acceptance:** full visual-diff sweep of all MVP screens; fixture corpus without crashes; N-001 performance checks; one-week daily-use trial starts.
- **Requirements:** N-001…N-006, BRIEF success signal
- **Status:** in progress (2026-10-18). Done:
  - 3 quick-win batches: on-screen feedback, snapshot previews, settings/panel wiring, About and library info sheets, and queue sorting in both players.
  - Fixture corpus (W-090, 18/18).
  - Every MVP screen in the visual cases (60 pass).
  - Accessibility and keyboard reach (W-091): Tab order and focus rings. Focused controls scroll into view. Seek bars and volume move from the keyboard.
  - Most settings and panel rows act. Tooltips.
  - Performance (N-001, 2026-10-21): quiet 5-minute 4K60 runs for every codec. After the quiet progress save (cd266e6), the runs drop 0 or 1 frames. GPU load is measured. The maintainer accepts the CPU gap to mpv.
  - A desktop entry (`packaging/vlc2.desktop`).
  - Open: remaining accessibility, settings and menu items, the light-theme review, and 1080p120 on the maintainer's 120 Hz screen. Also open: the pending demos and the one-week daily-use trial with the maintainer.

## Traceability
| Requirement | Slice(s) | Validation |
|---|---|---|
| R-001 | S0 harness, every slice | visual diff + overlay |
| R-002 | S7 | visual diff |
| R-010 | S1, S2 | integration + manual |
| R-011 | S1 | visual diff |
| R-012 | S1, S2 | unit + manual |
| R-013 | S2, S8 | integration + manual |
| R-014 | S3 | visual diff + manual |
| R-015 | S2 | visual diff + manual |
| R-016 | S5 | visual diff |
| R-020/R-021 | S4 | visual diff + integration |
| R-022 | S5 | unit + manual |
| R-030 | S6 | visual diff + unit |
| R-031 | S7 | visual diff |
| R-032 | S2, S5, S8 | visual diff |
| N-001…N-006 | S9 (N-001 hwdec also checked in S0) | perf run, trial |
