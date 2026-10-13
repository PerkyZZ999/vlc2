# Work items (current slice)

## Current slice
S8 — Remaining dialogs and the subtitle flow. Open from earlier slices: W-061, W-063, W-071, W-072.

## Queue
- [x] W-080 — Keyboard Shortcuts dialog (2437:14832): lists the app's 18 actions (Figma's nine in "Basic" and "Playback", the rest in the same form), search, click a hotkey and press a key to rebind, Save writes them; every shortcut in the app follows at once (`Hotkeys` singleton). DM Mono bundled for the key names. Global hotkeys and the "All Fields" filter are inert
- [x] W-081 — App menu (6062:13354) on the title bar's "more" button: Open File(s), Open Folder, Open Network Stream, Open Recent, Keyboard Shortcuts, Settings act; the rest is dimmed. Ctrl+O and Ctrl+F added. Takes this part out of W-027
- [ ] W-082 — Add Subtitles to Playlist/Folder: the four-step flow (1911:7545, 3336:11929, 1919:8707, 1919:9278)
- [ ] W-083 — Profiles (6648:20666), "Open Recent" as a submenu, the player's right-click menu (6065:13616)
- [x] W-070 — Onboarding (1899:3055, 1902:3670 and its eight accent variants, 1902:6770): welcome page with the media folder, theme and accent page over a live 55 % player, shortcuts page. Shown on the first run (`onboarding_done` in settings.toml; `--no-onboarding` skips it), stores theme and accent as they are picked, adds the folder on Finish. Inter Light is bundled for it
- [ ] W-071 — Onboarding leftovers: the shortcuts page lists Figma's keys (< > for items, V, B, Q, L, Shift+S, Shift+R), which differ from the bindings the app has (N / P) or lacks; the Browse folder dialog is untested; with no videos folder the field starts empty
- [ ] W-072 — Light theme: only the bar, volume track and play button colours come from Figma's one light frame; everything else falls back to dark tokens (needs designs or a go-ahead to derive)
- [x] W-060 — Settings window, look: `tools/figma-settings.py` reads the 19 "Settings - …" frames (332 rows) into `settings/SettingsData.js`; `SettingsWindow` (search box, title, sidebar of 13 categories), `SettingsPage` and `SettingRow` (toggle, dropdown, segments, stacked choices, accent swatches, field, file field, button, slider with Figma's ticks, colour well, dimmed dependent rows, list box, search toolbar, equalizer editor, Advanced Options bar) render them without per-page code. All 19 frames match Figma
- [ ] W-061 — Settings one-offs, behaviour: the equalizer editor only draws (bands do not move, no audio filter behind it), "Open/Close Equalizer" does nothing, the add-ons list is empty and its buttons inert
- [x] W-062 — Settings behaviour, first part: Ctrl+P opens the window; `SettingsBridge` stores one value per row (`[values]` in settings.toml, key `category/section/label`) and saves on change; toggles, segments, accent swatches, fields and sliders edit; the theme (Dark / Light / System) and the accent preset apply at once across the app
- [x] W-064 — Settings that act: `SettingsEffects` sends changed settings to mpv through `PlayerBridge.setOption` (precise seeking, hue / brightness / contrast / saturation / gamma, maximum volume, loudness normalisation, audio delay, subtitles on/off, automatic subtitle files, bold, subtitle delay, ignore ASS styling) at start-up and on every change; volume step, "Hide after" and "Start videos in fullscreen" act in the player
- [ ] W-063 — Settings behaviour, rest: dropdown menus (their option lists are not in Figma), Browse buttons, editable colour wells, search, info tooltips; the remaining functional rows (most of them dropdowns); light-theme and accent companion tokens are derived, not designed (W-006)
- [x] W-050 — Mini-player (970:3091, variants Default and hover): while something plays, the library shows it in its bottom-right corner with the live video (the one video item moves between the player and the mini-player); stop, open the player (button or double-click), previous, play/pause, next, seek. Replaces the "Esc returns to the player" stopgap
- [x] W-051 — Queue in the mini-player (variants 2 and 4): mpv's play queue with the files' lengths (known once played) and their total; double-click jumps, click + "remove" takes an entry out, the grip reorders by dragging, "add" opens a file dialog. Left: the same list as the player's queue panel (W-027), sorting the queue (button inert), the file dialog is untested
- [x] W-052 — Playlists: stored in the library database (entries are paths or URLs); the "Playlists" section lists them and opens one like a folder; `new playlist` dialog (6259:14954) from "+" / "Add item" in that section; playlist context menu (2459:9389: Play, Shuffle, Add to Queue); "Add to Playlist" in the file menu asks which playlist (or makes a new one with the file); a name in "Open network stream" saves the URLs as a playlist. Left: no way to delete, rename or reorder a playlist or remove an entry (Figma shows none: needs the maintainer), the thumbnail box and Export are inert, file dialog and drag-and-drop into the dialog are untested
- [x] W-053 — Recent: the sidebar section lists what was played, newest first (local files; also ones outside the library folders). Left: "Open Recent" in the app menu (W-027), streams are not recorded in the history
- [x] W-040 — `vlc2-library`: folder scanner (walkdir), schema v2, folder listing, search, Home queries, play counting. Still to do here: wire it to the app (scan on a worker thread, record plays and resume positions), durations/titles, live watching with `notify`, thumbnails
- [x] W-041 — Sidebar and library screen (970:2703, 970:4028) with `LibraryBridge`; the app starts in the library when no file is given, the player's sidebar button opens it, the mini-player (W-050) returns to what is playing. Home is wired (W-042); the other sidebar sections all show the folder browser; the collapsed sidebar and the sidebar over the player are not built
- [x] W-042 — Home (6261:15078): Continue Watching, Listen Again, Frequently Visited Folders from the play history; the app opens on Home once there is history; song titles and artists are stored when a file plays. The shelf headings only navigate for folders; "Recent" comes in S5
- [x] W-043 — Folder browser: breadcrumb, back/forward, grid and list view (970:3792), search, item count, play a file with the rest of its folder queued, watch progress and resume, `--add-folder` / "Add item" folder dialog, View Options (858:3290), Sorting Options (856:2215), file context menu (2404:13340, right-click or the row's "more" button) and the folder menu (2139:8935) on the toolbar's "more" button
- [ ] W-045 — Browser leftovers: menu rows without a feature behind them are dimmed and inert (Favorite, Stream, Convert, Add to Playlist, Go to Source, Add Subtitle/Audio Tracks, Properties, Add File, Edit tracks, Info; album/track/disc sort orders need tags in the index); the chosen view and sort order are not saved across restarts (S6 settings); no context menu on folder cards; sidebar sections Videos/Music/Network/Playlists/Recent all show the folder browser; collapsed sidebar and sidebar over the player
- [x] W-044 — Thumbnails: one JPEG frame (or the cover art) per file through a private mpv on a worker thread, cached in `~/.cache/vlc2/thumbnails` under a name that changes with the file. Folder cards keep the placeholder icon (derived design, see STATES.md)

## Done in S2
- [x] W-020 — (the nine Figma defaults plus seek/volume/mute; next/previous/next-program wait for W-026) Keyboard shortcuts from the `Keyboard Shortcuts` screen (2437:14832): shortcut map in `vlc2-settings`, bound in QML
- [x] W-021 — (fullscreen is immersive: frame fills the window, bars float and hide after 3 s; backdrop blur under the bars not done yet) Hide-UI mode + auto-hide of the bars (`Player - hide UI` 3328:11554)
- [x] W-022 — Track panel (Controls 491:1780, variants video/audio/subtitles): track switching, audio output device, external subtitle file via a file dialog. Not wired yet: "Show Preferences" (S6), the edit button, the file dialog itself is untested
- [x] W-023 — Current Time / Duration states (1904:7238, 1905:7312): hover, click-to-edit seek, remaining time
- [x] W-024 — (first dropped URL opens; not yet exercised by a test, kwin-mcp cannot drag files in) Drag-and-drop of files onto the player
- [x] W-025 — (opens with Ctrl+N until the app menu exists; the playlist name is ignored until playlists land in S5; no drop shadow yet) Open network stream dialog (6216:13614)
- [x] W-026 — Previous / next on mpv's own play queue; several CLI arguments or dropped files queue up

## Carried over
- [ ] W-030 — S3 leftovers: compare the second music frame 4778:25123; the "waveform" control-bar variant for video; waveform for streams is skipped silently
- [ ] W-027 — S2 leftovers: backdrop blur + drop shadow for floating bars, panels and dialogs; app menu (`menu` 6062:13354) to reach "Open network stream" without Ctrl+N; playback-settings and playlist/queue buttons (panels in Controls 491:1780: queue, playback, bookmarks, chapters, video/audio/subtitle settings); a drag-and-drop test
- [x] W-006 — Accent presets: the nine colours and the 24 % (blue 30 %) seek-bar tint come from the onboarding frames; the dim tone is still derived (orange's 0.81). Light-theme tokens moved to W-072
- [ ] W-010 — Perf harness (N-001): pinned test media, VLC side-by-side, 4K60 start-up drops (S9)
- [x] W-014 — Text weight: the system Inter 4 was being used instead of the bundled font; fixed by bundling Inter 3.19 as "Vlc2 Inter" (D-014). Remaining text difference: +2…6 % ink
- [ ] W-015 — Re-run `tools/figma-export.py` after the rate limit lifts (~2026-10-17) for SVGs and 2x PNGs

## Done (recent)
- [x] S3 — music mode: cover art (from the file) as a rounded square over its blurred copy with a glow, caption "title - artist", music control bar with ±15 s and a waveform computed from the audio
- [x] S1 — player screen `PlayerScreen` (top bar, control bar, video frame) matches 247:445; frameless window with move/resize/minimize/maximize/fullscreen/close; play/pause, seek, time, volume, mute
- [x] W-007 — `docs/design/STATES.md`
- [x] W-013 — GUI tests run in a private KWin session (`tools/headless.sh`)
- [x] S0 — toolchain, workspace, visual-diff harness, Figma export, zero-copy VA-API
