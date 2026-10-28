# Tasks to production

Last aligned with the docs on 2026-10-28. Live status is `docs/project/STATE.md`. This file is the remaining work from there, plus `ROADMAP.md`, `REQUIREMENTS.md`, `WORK_ITEMS.md`, `AUDIT_DIMMED.md`, `GAPS_VLC3.md`, `DECISIONS.md` and `VALIDATION.md`.

`WORK_ITEMS.md` and the tables in `AUDIT_DIMMED.md` are the original snapshots. Later decisions closed a lot of those rows. Do not treat an old "open" sentence as still open when a later decision says it is done.

Three horizons:

1. **Close the MVP** (slice S9). The player, library, settings, onboarding and dialogs are built. What is left is one export, a few unfinished rows, and your acceptance.
2. **Public release** (phase 7). License, rename, packaging and the GitHub publish. Each of these needs you.
3. **Full product after the MVP.** `L-001` to `L-007` and the VLC 3 gaps that still need a Figma frame or a choice from you. They are not part of the MVP success signal.

Suggested order: finish the export, you review and run the trial, file the upstream crash report, then lock the release decisions. Start `L-001` only after the MVP is accepted.

## Where it stands

- Phase 6 Implement, slice S9 (hardening). Phases 7 Release and 8 Observe are not started.
- S0–S8 are done. S1–S4 still owe you a demo. S9's last automated sweep (2026-10-23) passed: visual 61/61, corpus 18/18 twice, app flows, QML tests, qmllint, `rust-tc quick` 136/136, `rust-tc doctor`.
- The effect sections, presets and the leftovers in D-068 are in the working tree and not committed.
- MVP success signal (`BRIEF.md`): every MVP screen matches Figma, a one-week daily-use trial on your real library with no crash, and 4K HEVC/AV1 with hardware decoding and no dropped frames.
- Platform for the MVP: Linux x86_64, KDE Plasma, Wayland and X11 (D-005). Windows, then macOS, are `L-006`.

## 1. Close the MVP

### Agent

- [ ] **W-015 — finish the Figma export.** 2026-10-28: 296 of 322 SVGs and still 100 of 325 2× PNGs. The images endpoint asked for about 280545 s, so the next try is after about 2026-10-31 13:00 UTC. Re-run `tools/figma-export.py` then, not earlier. Chapters, bookmarks, the playback panel and the three settings panels still have no reference renders waiting on the 2× set.
- [x] **Player effect sections (D-068).** The seven sections open. Essential's picture rows, sharpen, the equalizer, the compressor and edge crop apply. Colors, Spatializer and Stereo Widener move and remember the slider for the session; they do not add a filter (no agreed mpv mapping).
- [x] **Panel presets (D-068).** "Default Preset" lists Default, saved presets and Save. Save asks for a name. Stored under `player/presets/<panel>`.
- [ ] **Known rows that stay drawn and do nothing, until you say otherwise.** "Render" (Local / Filters / Essential) has no meaning in Figma. Subtitle duration factor and subtitle offset have no mpv option. Leave them drawn. Do not invent a mapping.

### You

- [ ] **Light theme (W-072).** Dark / Light / System and the nine accents already switch live. The light player matches Figma's one light frame (`Player@light`). Every other light screen is derived (`docs/design/STATES.md`, D-016). Look at them and say what to change.
- [ ] **Slice demos.** S1 player shell, S2 full controls, S3 music, S4 library are explicitly pending. S5–S8 were accepted in the docs without a recorded demo. Walk them if you still want that gate.
- [ ] **N-001 on your 120 Hz screen.** Quiet 5-minute 4K60 runs are in `VALIDATION.md`: after the progress-save fix, 0 or 1 dropped frame per 5 minutes. The CPU gap versus mpv (about 5 % of one core) is accepted (D-043); the `rhi-video-item` branch stays unmerged. Still open: `tests/perf/run.sh 300 1080p120-h264` and `tests/perf/run.sh 300 1080p120-av1` on the real 120 Hz display, then sign N-001 off. The harness itself is 60 Hz.
- [ ] **One-week daily-use trial (N-002).** Your real video and music library: play, seek, switch tracks, add subtitles, playlists, resume, no crash. This is the MVP success signal. S9 is not done until it has started and finished.
- [ ] **Orca pass (W-091, N-004).** Keyboard reach and AT-SPI names are in. `tests/a11y/run.sh` reads the player (131 nodes) and checks the main controls are named. What is left is you listening with Orca on your desktop.
- [ ] **Desktop integration on the real session.** The tests use a private bus. Still unchecked on your Plasma session: media keys and the media widget (D-063), and the Inhibit portal actually keeping the screen on and the machine awake (D-067).
- [ ] **X11 (N-005).** The MVP names Wayland and X11. Daily use and the sealed tests are Wayland. One pass on an X11 session is still open.
- [ ] **R-001 overlay.** Automated visual diff is 61/61 at the 0.5 % / ΔE 2.3 bar. The requirement also asks for a manual overlay (no visible offset over 1 px). That review is still yours.
- [ ] **File the upstream report (D-062).** Draft is `docs/upstream/mpv-vaapi-render-api-crash.md`. Zero-copy VA-API stays the default. You file the report.

### Trial watch list

Not tasks until one of them shows up. Reopen the matching decision if it does.

- Rapid file switches with zero-copy decoding crash in Intel's media driver (`iHD_drv_video.so`, about once in 70–140 switches while the previous file is still decoding). Copy-back does not crash and costs 43–58 % CPU at 4K60. Accepted for now (D-062). Re-run `tests/soak/run.sh` after an mpv or driver fix.
- A machine with libpipewire installed and no PipeWire server used to stall inside mpv's device probe. The app skips that probe when the socket does not answer (D-060). Worth a look on a PulseAudio-only system.
- 30 minutes of 4K60 grew RSS by about 7 MB (debug build). Hours-long sessions are not measured.
- Scrub-thumbnail cache under `~/.cache/vlc2/thumbnails/scrub/` is never trimmed (D-042).

## 2. Leftovers inside features that already ship

Small, no new screen. Safe to do during S9 or just after the trial. Each one is called out as unfinished inside a work item the roadmap already marked done.

### Library, playlists, history

- [x] Reorder entries inside a playlist (W-052, D-068). The file menu inside a playlist has Move Up and Move Down. No extra grip was added: the list rows are a visual case and Figma does not draw one.
- [x] New-playlist thumbnail well opens a picture picker (library v11, D-068). The dialog has no Export control; "Export Playlist" in the playlist menu already writes an extended M3U.
- [x] The new-playlist file box and the queue's Add dialog have a running-app check (`tests/app/Flows.qml`). A drop and the file dialog both call `add()`, which keeps order and drops a repeated file. The sealed session cannot make a real file drag (`QQuickDragEvent`).
- [x] The player and the mini-player each expose "Add to the queue", and accepting it enqueues the file (the same flow).
- [x] Streams are written into Recent (D-068), the same privacy rules as local files.
- [x] The Home Favorites heading opens a Favorites browser in the library's own grid and list (D-069).
- [x] Bookmark rename (D-068). A double-click on a bookmark asks for a new name in the existing name dialog.

### Subtitles and shortcuts

- [ ] Add Subtitles "From OpenSubtitles" is drawn and not connected. Needs an API key and an account (W-082). Same item as the post-MVP online-services row below. Do not build it until you want that account.
- [ ] The Add Subtitles folder case sits just over the visual-diff limit (text antialiasing) and is left out of the gate.
- [x] The Add Subtitles Browse dialog opens from the folder pill and closing it keeps the folder (`tests/app/Flows.qml`).
- [ ] Drag-and-drop onto the player works and has no automated test (kwin in the sealed session cannot drag files).
- [ ] Keyboard Shortcuts: global hotkeys do nothing, and the only search filter is "All Fields" (W-080).
- [x] Profiles: Rename and Delete are on the profile menu (D-068). Delete is off when one profile is left. Switching profiles resets mpv options the new profile never stored.

### Settings rows with nothing behind them

- [ ] Interface language has no list (W-063). Real languages are `L-007`.
- [ ] "Rescan plugins" is drawn and has no action.
- [ ] Encoder, casting and streaming dropdowns have nothing to drive them until Convert, Stream or casting exists. Leave them until that work is chosen.
- [ ] Extensions: the add-ons list says "None installed". Its buttons do nothing (W-061). Add-ons are `L-004`.
- [ ] Blur under dialogs. Menus and the in-player panels blur. Dialogs are separate windows, so only the compositor can blur them (W-027).

### Designs that are deliberately not built

- [x] Collapsed library sidebar (D-069). It becomes the same 50 px icon rail as the library beside the player. The chevron is hidden at rest while expanded, so the Figma frame still matches.
- [x] Playlist tree (D-069). Inside an open playlist, View Options gains Tree: entries group under the library's folder rows.
- [ ] Video "waveform" control bar (Controls variant `2139:8124`). No switch exists outside Customize Player, so it waits for `L-001` (D-061). Music keeps its waveform.

## 3. Public release

Phase 7. Nothing here starts until you say the MVP is accepted. Authority: you confirm the MVP boundary, D-010, D-011, the GitHub publish and any release (`STATE.md`).

- [ ] **Lock the license (Q-3, D-010).** GPL-3.0-or-later is proposed, not decided. `README.md` already says that. Decide before anything public. N-006 (the dependency set stays GPL-compatible) is already how the tree is set up, including the `deny.toml` exceptions.
- [ ] **Rename and rebrand (D-011).** "VLC", the cone and the VideoLAN marks stay for local development only. Before any public build: new name, icon, About text, the MPRIS identity (it currently reports "VLC"), and `packaging/vlc2.desktop`. D-011 points at a `RELEASE.md` blocker. That file does not exist yet. Write it when the name is chosen.
- [ ] **Confirm the MVP boundary.** What ships in the first public build versus what stays in section 4.
- [ ] **Packaging.** Today: `cargo build --release -p vlc2-app` works, QML is in the binary, and the desktop entry is installed by hand (`README.md`). Still open: an installable artifact, its runtime dependencies (Qt ≥ 6.10, libmpv, ffmpeg recommended for recording and the subtitle timeline, xdg-desktop-portal, a tray, libnotify), and the format. Flatpak would reopen D-036 (the single-instance socket needs a shared runtime directory). You pick the format.
- [ ] **Release freeze (D-013).** Latest-dependency rule stays until a release-stability phase. Freeze versions when you cut the release.
- [ ] **Publish (D-006).** Local only until you say so. First push is to `PerkyZZ999/vlc2`, and only with your confirmation. No release without the license and the rename.
- [ ] **Update check.** "Check for updates automatically" stays dimmed on purpose. Distro packages would update the app. A feed is only worth building if the package is not a distro package.
- [ ] **Phase 8 Observe.** After the first public build: crash reports (the VA-API switch crash first), the trial's leftovers, and whether the slow RSS growth levels off.

## 4. Full product after the MVP

`REQUIREMENTS.md` "Later". Still pixel-perfect when built. Do not pull these forward just because the audit listed them. Several `L-005` items already shipped and are not repeated here: profiles, chapters, bookmarks, favorites, snapshot, record. Picture-in-picture is the part still open.

### L-001 — Customize Player

Nine frames: `2107:5604`, `2160:6137`, `2160:6564`, `2160:7005`, `2160:7437`, `2160:7869`, `2160:8301`, `2160:8732`, `6587:19923`.

- [ ] Edit mode for the control bar: drag buttons, choose which appear, store the layout per profile.
- [ ] The bar's extra items from those frames (spacer, divider, speed, skip, stop, repeat, shuffle, record, snapshot, picture-in-picture, HDR, zoom, chapters, bookmarks, and the rest of the set).
- [ ] Offer the video waveform control bar from this editor (D-061), not from a switch that Figma does not draw.

### L-002 — video sections Figma does not open

- [x] Geometry, Overlay and Advanced open in the same layout as the other sections (D-070). Geometry is Flip, Rotate, Zoom and Aspect ratio. Overlay is a line of text. Advanced is noise reduction. Wall, puzzle and a logo file stay out: Figma does not draw them and they have no agreed filter.

### L-003 — audio sections

The seven expandable sections in section 1 cover Equalizer, Compressor, Spatializer and Stereo Widener in the player. Settings already runs those effects (D-051, D-052).

- [ ] Anything in the VLC 3 audio-effect set that those sections still do not expose, once the sections are open and you have compared them.

### L-004 — Privacy, Network, Performance, Recording, Extensions

These categories render. Their remaining rows are inert on purpose.

- [ ] Network browsing: UPnP / DLNA, SMB, SAP, internet radio and podcast directories. Needs a design.
- [ ] Online titles and cover art (MusicBrainz / Cover Art Archive need no key; TMDB for video needs one). Folder artwork from files beside the song is already done (D-054). No internet fetch.
- [ ] Last.fm scrobbling: API key, login, username, submission URL.
- [ ] Casting (Chromecast / DLNA) and the Recording "Cast quality" row.
- [ ] Encoder, encoding preset and tuning, once Convert or Stream exists. See "Not scheduled" below.
- [ ] Extensions: find, install and remove add-ons. The empty list is already there (W-061). A web or telnet remote opens a network port. That is a decision, and `BRIEF.md` lists Lua-extension compatibility as a non-goal.

### L-005 — picture-in-picture

- [ ] Picture-in-picture. It appears as a control-bar item inside Customize Player (`L-001`). No separate frame.

### L-006 — Windows, then macOS

- [ ] Windows build. After the Linux MVP (D-005).
- [ ] macOS build after Windows.
- [ ] Revisit single-instance, the tray, inhibition, MPRIS (Linux-only) and the video item on each platform.

### L-007 — languages

- [ ] Localization beyond English.
- [ ] Give "Interface language" a real list when the translations exist (W-063).

### Other VLC 3 gaps that need a design or a choice

From `GAPS_VLC3.md` section B. Not in the MVP.

- [x] A second subtitle shows with the selected one (D-071). On the subtitle list, the dim check at the right of a row sets it. The accent check stays the selected track, so the Figma frame is unchanged at rest.
- [ ] Video wall, puzzle, 360° navigation, teletext. No design.
- [ ] OpenSubtitles. Same account gate as the Add Subtitles row above.

## 5. Not scheduled

Kept on screen, dimmed, with a tip that says why (D-037, D-046). Not work.

- Developer mode. Check for updates automatically (until a feed exists; see phase 7).
- Keep window above other windows. Custom skin and skin file.
- Preferred menu language for discs. mpv plays discs without menus (D-056).
- Detect Dolby Surround. Play video as desktop wallpaper.
- Monospace on-screen font. Shadow angle. Text direction.
- Cipher preference. Decoder (hardware decoding already has its own row). Clock jitter and clock reference averaging.
- Show window decorations. Play video inside the main window. The app is one frameless window, as Figma draws it.

Non-goals (`BRIEF.md`). Do not build these unless you reopen the brief.

- Codecs, demuxers or filters of our own. libmpv and FFmpeg do that.
- libVLC API compatibility, VLC skins, Lua extensions, and VLC's streaming / transcoding output (`sout`).
- Mobile, TV and web.
- UI that is not in Figma. A missing state goes through `docs/design/STATES.md`. A new screen needs you.

Convert (Ctrl+R) and Stream are in the audit as large items with no Figma frame. They overlap the `sout` non-goal. They stay off this list until you ask for them and there is a frame.

## 6. Doc drift to fix when the state next changes

Not product work. The next person to update `STATE.md` should fold these in so this list does not have to repeat them.

- `STATE.md` "Next action" still narrates decisions that later entries already closed (file-manager behaviour, first-run folder, confirmation dialogs, tray). The 2026-10-23 entries are the ones that count.
- `WORK_ITEMS.md` still has "Left:" notes on items checked done (W-051, W-052, W-053, W-080, W-082, W-083, W-085, W-090). Those leftovers are section 2 of this file.
- `AUDIT_DIMMED.md` "Not dimmed, but still open" still mentions the CPU gap and a Figma retry "after 2026-10-22". The CPU gap is accepted. The export retry date is now 2026-10-26 18:00, and that date has passed.
- `REQUIREMENTS.md` acceptance boxes are still unchecked for work the slices already passed. Do not read them as a second backlog.
