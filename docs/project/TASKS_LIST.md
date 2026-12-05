# Tasks to production

This file was last aligned with the docs on 2026-12-05. `docs/project/STATE.md` holds the live status. This file lists the remaining work from `STATE.md`, plus `ROADMAP.md`, `REQUIREMENTS.md`, `WORK_ITEMS.md`, `AUDIT_DIMMED.md`, `GAPS_VLC3.md`, `DECISIONS.md` and `VALIDATION.md`.

`WORK_ITEMS.md` and the tables in `AUDIT_DIMMED.md` are the original snapshots. Later decisions closed rows of those snapshots. If a later decision says a row is done, do not treat an old "open" sentence for that row as open.

The work has 3 horizons:

1. **Close the MVP** (slice S9). The player, library, settings, onboarding and dialogs are built. What is left is 1 export, the unfinished rows of section 2, and your acceptance.
2. **Public release** (phase 7). License, rename, packaging and the GitHub publish. Each of these needs you.
3. **Full product after the MVP.** `L-001` to `L-007` and the VLC 3 gaps that still need a Figma frame or a choice from you. These items are not part of the MVP success signal.

Suggested order: finish the export, you review and run the trial, file the upstream crash report, then lock the release decisions. Start `L-001` only after you accept the MVP.

## Where it stands

- Phase 6 Implement, slice S9 (hardening). Phases 7 Release and 8 Observe have not started.
- S0–S8 are done. S1–S4 still owe you a demo. The last automated sweep of S9 (2026-10-23) passed: visual 61/61, corpus 18/18 twice, app flows, QML tests, qmllint, `rust-tc quick` 136/136, `rust-tc doctor`.
- The effect sections, presets and the leftovers in D-068 to D-071 are committed (2026-10-28). The audit of 2026-12-05: clippy is clean and 147 Rust tests pass. The GUI suites have not run since 2026-10-23.
- The MVP success signal (`BRIEF.md`) has 3 parts. Every MVP screen matches Figma. A one-week daily-use trial on your real library has no crash. 4K HEVC/AV1 plays with hardware decoding and no dropped frames.
- Platform for the MVP: Linux x86_64, KDE Plasma, Wayland and X11 (D-005). Windows, then macOS, are `L-006`.

## 1. Close the MVP

### Agent

- [x] **W-015 — finish the Figma export.** Done 2026-12-05: 425 of 425 2× PNGs and 320 of 322 SVGs. Figma returns no SVG for `494:2400` and `2107:6596`, and `design/figma/no-render.json` keeps them. A re-run asks only for the missing files.
- [x] **Visual cases for the panels (2026-12-05).** Bookmarks, Chapters, the playback panel and the video / audio / subtitle settings panels have visual cases. The cases are cropped from the 1× Controls board. The suite has 67 cases.
- [x] **Player effect sections (D-068).** The 7 sections open. The picture rows of Essential, sharpen, the equalizer, the compressor and edge crop apply. Colors, Spatializer and Stereo Widener move the slider and remember it until the app quits. These 3 sections add no filter, because no mpv mapping is agreed.
- [x] **Panel presets (D-068).** "Default Preset" lists Default, saved presets and Save. Save asks for a name. The app stores presets under `player/presets/<panel>`.
- [ ] **Known rows that stay drawn and have no action, until you say otherwise.** "Render" (Local / Filters / Essential) has no meaning in Figma. Subtitle duration factor and subtitle offset have no mpv option. Leave them drawn. Do not invent a mapping.

### You

- [ ] **Light theme (W-072).** Dark / Light / System and the 9 accents already switch live. The light player matches Figma's one light frame (`Player@light`). Every other light screen is derived (`docs/design/STATES.md`, D-016). Review the light screens and say what to change.
- [ ] **Slice demos.** The demos of S1 player shell, S2 full controls, S3 music and S4 library are explicitly pending. The docs accept S5–S8 without a recorded demo. If you still want a demo for S5–S8, walk through them.
- [ ] **N-001 on your 120 Hz screen.** `VALIDATION.md` holds quiet 5-minute 4K60 runs. After the progress-save fix, the runs drop 0 or 1 frame per 5 minutes. D-043 accepts the CPU gap versus mpv, about 5 % of one core. The `rhi-video-item` branch stays unmerged. Still open: `tests/perf/run.sh 300 1080p120-h264` and `tests/perf/run.sh 300 1080p120-av1` on the real 120 Hz display. Then sign N-001 off. The harness itself is 60 Hz.
- [ ] **One-week daily-use trial (N-002).** Use your real video and music library: play, seek, switch tracks, add subtitles, use playlists and resume, with no crash. The trial is the MVP success signal. S9 is not done until the trial has started and finished.
- [ ] **Orca pass (W-091, N-004).** Keyboard reach and AT-SPI (Assistive Technology Service Provider Interface) names are in. `tests/a11y/run.sh` reads the player (131 nodes) and checks that the main controls have names. What is left: you listen with Orca on your desktop.
- [ ] **Desktop integration on the real desktop.** The tests use a private bus. On your Plasma desktop, 2 things are still unchecked. The first is media keys and the media widget (D-063). The second is the Inhibit portal: the portal must keep the screen on and the machine awake (D-067).
- [ ] **X11 (N-005).** The MVP names Wayland and X11. Daily use and the tests in the private KWin session are Wayland. One pass on X11 is still open.
- [ ] **R-001 overlay.** The automated visual diff passes 61/61 at the 0.5 % / ΔE 2.3 bar. The requirement also asks for a manual overlay with no visible offset over 1 px. The overlay review is still yours.
- [ ] **File the upstream report (D-062).** The draft is `docs/upstream/mpv-vaapi-render-api-crash.md`. Zero-copy VA-API (Video Acceleration API) stays the default. You file the report.

### Trial watch list

These items are not tasks until one of them shows up. If one shows up, reopen the matching decision.

- Rapid file switches with zero-copy decoding crash in Intel's media driver (`iHD_drv_video.so`). The crash happens about once in 70–140 switches, while the previous file is still decoding. Copy-back does not crash and costs 43–58 % CPU at 4K60. D-062 accepts the crash. After an mpv or driver fix, re-run `tests/soak/run.sh`.
- A machine with libpipewire installed and no PipeWire server used to stall inside mpv's device probe. If the socket does not answer, the app skips that probe (D-060). Test the fix on a PulseAudio-only system.
- 30 minutes of 4K60 grew RSS by about 7 MB (debug build). Hours-long playback is not measured.
- The app never trims the scrub-thumbnail cache under `~/.cache/vlc2/thumbnails/scrub/` (D-042).

## 2. Leftovers inside features that already ship

These items are small and need no new screen. You can do them during S9 or right after the trial. Each item is a note of unfinished work inside a work item that the roadmap already marked done.

### Library, playlists, history

- [x] Reorder entries inside a playlist (W-052, D-068). The file menu inside a playlist has Move Up and Move Down. The rows have no extra grip, because the list rows are a visual case and Figma draws no grip.
- [x] New-playlist thumbnail well opens a picture picker (library v11, D-068). The dialog has no Export control. "Export Playlist" in the playlist menu already writes an extended M3U.
- [x] The new-playlist file box and the Add dialog of the queue have an app flow (`tests/app/Flows.qml`). A drop and the file dialog both call `add()`. `add()` keeps the order and drops a repeated file. The private KWin session cannot make a real file drag (`QQuickDragEvent`).
- [x] The player and the mini-player each expose "Add to the queue". When the user accepts it, the file joins the queue (the same flow).
- [x] The app writes streams into Recent (D-068), with the same privacy rules as local files.
- [x] The Home Favorites heading opens a Favorites browser in the library's own grid and list (D-069).
- [x] Bookmark rename (D-068). A double-click on a bookmark asks for a new name in the existing name dialog.

### Subtitles and shortcuts

- [ ] Add Subtitles "From OpenSubtitles" is drawn and not connected. The feature needs an API key and an account (W-082). The post-MVP OpenSubtitles row in section 4 is the same item. Do not build it until you want that account.
- [ ] The visual case for the Add Subtitles folder sits just over the visual-diff limit (text antialiasing). The case is left out of the gate.
- [x] The Add Subtitles Browse dialog opens from the folder pill and closing it keeps the folder (`tests/app/Flows.qml`).
- [ ] Drag-and-drop onto the player works and has no automated test. KWin in the private KWin session cannot drag files.
- [ ] Keyboard Shortcuts: global hotkeys have no action. The only search filter is "All Fields" (W-080).
- [x] Profiles: Rename and Delete are on the profile menu (D-068). If only 1 profile is left, Delete is off. A profile switch resets the mpv options that the new profile never stored.

### Settings rows with nothing behind them

- [ ] Interface language has no list (W-063). Real languages are `L-007`.
- [ ] "Rescan plugins" is drawn and has no action.
- [ ] Until Convert, Stream or casting exists, the encoder, casting and streaming dropdowns have nothing to drive them. Leave them until you choose that work.
- [ ] Extensions: the add-ons list says "None installed". The buttons of the list have no action (W-061). Add-ons are `L-004`.
- [ ] Blur under dialogs. Menus and the panels in the player blur. Dialogs are separate windows, so only the compositor can blur them (W-027).

### Designs that are deliberately not built

- [x] Collapsed library sidebar (D-069). The collapsed sidebar is the same 50 px icon rail as the library beside the player. While the sidebar is expanded, the chevron is hidden at rest, so the Figma frame still matches.
- [x] Playlist tree (D-069). Inside an open playlist, View Options gains Tree: entries group under the library's folder rows.
- [ ] Video "waveform" control bar (Controls variant `2139:8124`). No switch exists outside Customize Player, so the video waveform control bar waits for `L-001` (D-061). Music keeps its waveform.

## 3. Public release

This section is phase 7. No item here starts until you accept the MVP. Authority (`STATE.md`): you confirm the MVP boundary, D-010, D-011, the GitHub publish and any release.

- [ ] **Lock the license (Q-3, D-010).** GPL-3.0-or-later is proposed, not decided. `README.md` already says so. Decide before anything goes public. The tree already follows N-006: the dependency set stays GPL-compatible, including the `deny.toml` exceptions.
- [ ] **Rename and rebrand (D-011).** "VLC", the cone and the VideoLAN marks stay for local development only. Before any public build, change the name, the icon, the About text, the MPRIS (Media Player Remote Interfacing Specification) identity and `packaging/vlc2.desktop`. As of 2026-12-05, the MPRIS identity reports "VLC". D-011 points at a `RELEASE.md` blocker. `RELEASE.md` does not exist yet. Write it when you choose the name.
- [ ] **Confirm the MVP boundary.** Decide what ships in the first public build and what stays in section 4.
- [ ] **Packaging.** As of 2026-12-05, `cargo build --release -p vlc2-app` works and QML is in the binary. The user installs the desktop entry by hand (`README.md`). Still open: an installable artifact, its runtime dependencies and the format. The runtime dependencies are Qt ≥ 6.10, libmpv, ffmpeg (recommended for recording and the subtitle timeline), xdg-desktop-portal, a tray and libnotify. A Flatpak package reopens D-036, because the single-instance socket needs a shared runtime directory. You pick the format.
- [ ] **Release freeze (D-013).** The latest-dependency rule stays until a release-stability phase. Freeze versions when you cut the release.
- [ ] **Publish (D-006).** The repository stays local until you say so. The first push goes to `PerkyZZ999/vlc2`, and only with your confirmation. No release happens without the license and the rename.
- [ ] **Update check.** "Check for updates automatically" stays dimmed on purpose. If the app ships as a distro package, the distro updates the app. Build a feed only if the package is not a distro package.
- [ ] **Phase 8 Observe.** After the first public build: crash reports (the VA-API switch crash first), the trial's leftovers, and whether the slow RSS growth levels off.

## 4. Full product after the MVP

This section is the "Later" part of `REQUIREMENTS.md`. Each item must still be pixel-perfect when built. Do not pull these items forward only because the audit listed them. 6 `L-005` items already shipped, and this list does not repeat them: profiles, chapters, bookmarks, favorites, snapshot and record. Picture-in-picture is the part of `L-005` that is still open.

### L-001 — Customize Player

9 frames: `2107:5604`, `2160:6137`, `2160:6564`, `2160:7005`, `2160:7437`, `2160:7869`, `2160:8301`, `2160:8732`, `6587:19923`.

- [ ] Edit mode for the control bar: drag buttons, choose which appear, store the layout per profile.
- [ ] The extra items of the bar from those frames: spacer, divider, speed, skip, stop, repeat, shuffle and record. Also snapshot, picture-in-picture, HDR, zoom, chapters, bookmarks, and the rest of the set.
- [ ] Offer the video waveform control bar from this editor (D-061), not from a switch that Figma does not draw.

### L-002 — video sections Figma does not open

- [x] Geometry, Overlay and Advanced open in the same layout as the other sections (D-070). Geometry is Flip, Rotate, Zoom and Aspect ratio. Overlay is a line of text. Advanced is noise reduction. Wall, puzzle and a logo file stay out, because Figma does not draw them and no filter is agreed for them.

### L-003 — audio sections

The 7 expandable sections in section 1 cover Equalizer, Compressor, Spatializer and Stereo Widener in the player. The settings window already runs those effects (D-051, D-052).

- [ ] Anything in the VLC 3 audio-effect set that those sections still do not expose, once the sections are open and you have compared them.

### L-004 — Privacy, Network, Performance, Recording, Extensions

These categories render. The remaining rows of these categories are inert on purpose.

- [ ] Network browsing: UPnP / DLNA, SMB, SAP, internet radio and podcast directories. Needs a design.
- [ ] Online titles and cover art (MusicBrainz / Cover Art Archive need no key; TMDB for video needs one). Folder artwork from files beside the song is already done (D-054), with no internet fetch.
- [ ] Last.fm scrobbling: API key, login, username, submission URL.
- [ ] Casting (Chromecast / DLNA) and the Recording "Cast quality" row.
- [ ] Encoder, encoding preset and tuning, once Convert or Stream exists. See "Not scheduled" below.
- [ ] Extensions: find, install and remove add-ons. The empty list is already there (W-061). A web or telnet remote opens a network port, so it needs a decision. `BRIEF.md` lists Lua-extension compatibility as a non-goal.

### L-005 — picture-in-picture

- [ ] Picture-in-picture. Picture-in-picture appears as a control-bar item inside Customize Player (`L-001`). Figma has no separate frame for it.

### L-006 — Windows, then macOS

- [ ] Windows build. After the Linux MVP (D-005).
- [ ] macOS build after Windows.
- [ ] Revisit single-instance, the tray, inhibition, MPRIS (Linux-only) and the video item on each platform.

### L-007 — languages

- [ ] Localization beyond English.
- [ ] Give "Interface language" a real list when the translations exist (W-063).

### Other VLC 3 gaps that need a design or a choice

From `GAPS_VLC3.md` section B. Not in the MVP.

- [x] A second subtitle shows with the selected one (D-071). On the subtitle list, the dim check mark at the right of a row sets the second subtitle. The accent check mark stays on the selected track, so the Figma frame is unchanged at rest.
- [ ] Video wall, puzzle, 360° navigation, teletext. No design.
- [ ] OpenSubtitles. The same account requirement applies as for the Add Subtitles row in section 2.

## 5. Not scheduled

These rows stay on screen, dimmed, with a tip that says why (D-037, D-046). These rows are not work.

- Developer mode. Check for updates automatically (until a feed exists; see phase 7).
- Keep window above other windows. Custom skin and skin file.
- Preferred menu language for discs. mpv plays discs without menus (D-056).
- Detect Dolby Surround. Play video as desktop wallpaper.
- Monospace on-screen font. Shadow angle. Text direction.
- Cipher preference. Decoder (hardware decoding already has its own row). Clock jitter and clock reference averaging.
- Show window decorations. Play video inside the main window. The app is one frameless window, as Figma draws it.

Non-goals (`BRIEF.md`): do not build these items unless you reopen the brief.

- Codecs, demuxers or filters of our own. libmpv and FFmpeg do that work.
- libVLC API compatibility, VLC skins, Lua extensions, and VLC's streaming / transcoding output (`sout`).
- Mobile, TV and web.
- UI that is not in Figma. A missing state goes through `docs/design/STATES.md`. A new screen needs you.

The audit lists Convert (Ctrl+R) and Stream as large items with no Figma frame. Convert and Stream overlap the `sout` non-goal. Both items stay off this list until you ask for them and a frame exists.

## 6. Doc drift to fix when the state next changes

These items are not product work. When you next update `STATE.md`, fold these items in, so this list does not repeat them.

- `WORK_ITEMS.md` still has "Left:" notes on items checked done (W-051, W-052, W-053, W-080, W-082, W-083, W-085, W-090). Those leftovers are section 2 of this file.
- `REQUIREMENTS.md` acceptance boxes are still unchecked for work the slices already passed. Do not read them as a second backlog.
