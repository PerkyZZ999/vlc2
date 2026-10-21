# Roadmap (vertical slices)

Every slice ends with: its acceptance demonstrated, a visual diff for each screen it touches (R-001), a demo to the maintainer, and a local git commit.

## Slice S0 — Toolchain and foundations on the maintainer's machine
- **Acceptance:** the spike plays a real file on the maintainer's GPU with correct colours and hwdec under Wayland; the workspace skeleton builds; the visual-diff tool compares one Figma component with its QML rendering.
- **Requirements:** enables all; R-001 (harness)
- **Validation:** device run log + screenshot; diff report
- **Status:** done (2026-10-12)

## Slice S1 — Player shell plays a file
- **Acceptance:** `vlc2 file.mkv` opens the frameless player (title bar + control bar) matching `Player` 247:445; play/pause, seek, time and duration, volume and mute work.
- **Requirements:** R-010 (file/CLI), R-011, R-012 (part), R-001
- **Status:** done (2026-10-12); demo to the maintainer pending

## Slice S2 — Full player controls
- **Acceptance:** fullscreen, keyboard shortcuts (`Keyboard Shortcuts` screen), hide-UI + auto-hide, audio and subtitle track menus, external subtitles, Current Time/Duration popovers, drag-and-drop, Open network stream dialog.
- **Requirements:** R-010, R-012, R-013 (part), R-015, R-032 (part)
- **Status:** done (2026-10-12) with leftovers in W-027; demo to the maintainer pending

## Slice S3 — Music mode
- **Acceptance:** `Player - Music` frames: art, blurred backdrop, waveform seek bar, ±15 s (Figma draws 15 s skip buttons, so 15 replaces the 10 of R-014).
- **Requirements:** R-014
- **Status:** done (2026-10-12) for 4767:23726; the second frame 4778:25123 is compared too (`PlayerMusic@browser`, W-030); demo to the maintainer pending

## Slice S4 — Library: sidebar, Home, folder browser
- **Acceptance:** add a folder → scanned; Home rows; browser grid and list, sort, view options, search, breadcrumbs, thumbnails, context menus.
- **Requirements:** R-020, R-021
- **Status:** done (2026-10-13) with leftovers in W-045; demo to the maintainer pending

## Slice S5 — Playlists, recent, resume, mini-player
- **Requirements:** R-022, R-016, R-032 (new playlist)
- **Status:** done (2026-10-13) with leftovers in W-051 to W-053; demo to the maintainer pending

## Slice S6 — Settings window
- **Acceptance:** all 13 categories render pixel-perfect; the 8 functional ones persist and apply; search; Advanced Options.
- **Requirements:** R-030
- **Status:** done (2026-10-14) with leftovers in W-061 and W-063: all 13 categories match Figma, values persist, search, Advanced Options, dropdowns for 10 rows, buttons, the equalizer with presets; about 30 settings act on playback, the rest are stored only

## Slice S7 — Theming + onboarding
- **Acceptance:** Light/System themes, 9 accents live; onboarding wizard on first run.
- **Requirements:** R-002, R-031
- **Status:** done (2026-10-14) with leftovers in W-071 and W-072: onboarding on first run with its shortcut set as defaults (D-015), Dark / Light / System and nine accents live, the light theme derived from Figma's one light frame (D-016); The maintainer to look at light

## Slice S8 — Remaining dialogs + subtitle flow
- **Acceptance:** the Add Subtitles to Playlist/Folder 4-step flow; any dialogs not yet done.
- **Requirements:** R-013, R-032
- **Status:** done (2026-10-14) with leftovers in W-027, W-082, W-083: Add Subtitles, Keyboard Shortcuts, app and player menus, queue / bookmarks / chapters, the playback panel and the video / audio / subtitle settings panels; profiles and menu submenus are open

## Slice S9 — MVP hardening
- **Acceptance:** full visual-diff sweep of all MVP screens; fixture corpus without crashes; N-001 performance checks; one-week daily-use trial starts.
- **Requirements:** N-001…N-006, BRIEF success signal
- **Status:** in progress (2026-10-18): three quick-win batches (on-screen feedback, snapshot previews, settings/panel wiring, About and library info sheets, queue sorting in both players); fixture corpus (W-090, 18/18), every MVP screen in the visual cases (60 pass), accessibility and keyboard reach (W-091: Tab order, focus rings, focused controls scroll into view, seek bars and volume move from the keyboard), most settings and panel rows acting, tooltips; performance (N-001, 2026-10-21): quiet 5-minute 4K60 runs for every codec, 0 or 1 dropped frames after the quiet progress save (cd266e6), GPU load measured, the CPU gap to mpv accepted by the maintainer; a desktop entry (`packaging/vlc2.desktop`); open: remaining accessibility/settings/menu items, light-theme review, 1080p120 on the maintainer's 120 Hz screen, pending demos and the one-week daily-use trial with the maintainer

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
