# Validation evidence

### 2026-10-12 — Intake
- **Phase:** 0
- **Result:** pass
- **Evidence:** `<repo>` was empty, as the device folder tools listed it. The GitHub repository was empty at intake. The intake created the artifact root `docs/project/`. Profile: product.
- **Waiver:** none
- **Follow-up:** none

### 2026-10-12 — Spike: Qt Bridge + MpvVideoItem + libmpv
- **Phase:** 2 (Discovery)
- **Result:** pass with conditions
- **Evidence (observed in the cloud sandbox: Ubuntu 24.04, Qt 6.12.0 + mpv 0.41 from conda-forge, Xvfb + Mesa llvmpipe):**
  - `cargo build` succeeded: `qtbridge` 0.3.0, `libmpv2` 6, `qt-build-utils` 0.10 (moc), `cc` for the C++ item.
  - QML reached a Rust `#[qobject(Singleton)]` `Player`. Its properties updated from mpv `time-pos`/`duration` (for example `6.3 / 8.0`).
  - The C++ `MpvVideoItem` rendered mpv frames. The spike registered it with `qmlRegisterType` before `QApp::new()`. An FBO read-back pixel at (100,100) was `ffff1800`, the red bar of `testsrc2`. The QML label was composited on top.
  - The spike found and fixed 3 issues:
    1. If media loads before the render context exists, mpv gives "No render context set". The item now emits `ready()`, and media loads after it.
    2. `MPV_RENDER_PARAM_ADVANCED_CONTROL` together with GUI-thread property reads froze playback. The spike removed it, and the production design uses mpv events.
    3. `QQuickWindow::resetOpenGLState` does not exist in Qt 6. The spike replaced it with `beginExternalCommands`/`endExternalCommands`.
  - Not proven in the sandbox: color correctness and consistency. With mpv's default `rgba16f` FBO, llvmpipe rendered black in about half the runs. With `fbo-format=rgba8`, every run showed video, but with wrong colors. Standalone `mpv --vo=gpu` was also black under this Xvfb. The spike attributes the fault to the software GL stack, not the integration. That attribution is inferred, not proven.
- **Waiver:** none
- **Follow-up:** slice S0: rebuild the spike on the maintainer's device (real GPU, system Qt and mpv). Confirm correct colors, hwdec and Wayland behavior.

### 2026-10-12 — Idea / Discovery / Spec / Decision-lock gates
- **Phase:** 1–4
- **Result:** pass
- **Evidence:** the maintainer replied "Lock as proposed" (decision card + thread message, 2026-10-12 21:05 UTC). The reply confirms the brief direction, the MVP boundary in REQUIREMENTS.md, and D-001/D-004/D-005. Q-1 became D-012, and Q-2 became D-011.
- **Waiver:** D-010 (license) stays proposed. Owner: The maintainer. D-010 does not affect local development. Revisit D-010 before going public.

### 2026-10-12 — Architecture gate
- **Phase:** 5
- **Result:** pass
- **Evidence:** ARCHITECTURE.md matches the locks (alignment section). ROADMAP.md defines S0–S9 with acceptance criteria. Its traceability table covers R-001…R-032 and N-001…N-006. WORK_ITEMS.md seeds S0. D-004 (Qt ≥ 6.10 on the device) stays unverified until W-001.
- **Follow-up:** S0 W-001.

### 2026-10-12 — S0 W-001…W-003 on the maintainer's machine
- **Phase:** 6 (slice S0)
- **Result:** pass (W-001, W-002, W-003)
- **Evidence (observed on device, CachyOS, kernel 7.2.9, KDE Wayland):**
  - Toolchain:
    - rustc/cargo 1.98.1.
    - Qt 6.12.0 (qt6-base 6.12.0-2.1, qt6-declarative 6.12.0-1.1) with QtCore, QtQml and QtQuick private headers. D-004 is satisfied.
    - g++ 16.2.1 (clang 23.1.1 also present).
    - mpv 0.41.0-6.1 (libmpv pkg-config 2.5.0), installed by the maintainer.
    - GPU Intel Arc B580 (`xe`), Mesa 26.2.4, OpenGL 4.6 core.
  - Spike `cargo build` OK (1m 44s). One fix was necessary: libmpv refuses to start under a non-C `LC_NUMERIC`, and Qt applies `en_CA.UTF-8`. Commit `c41a0ca` added `std::setlocale(LC_NUMERIC, "C")`.
  - Colors are correct on the real GPU. A generated RGBW bar clip showed the bars in order. The FBO probe gave `pixel(100,100)=fffc0000` (red) on every sample. The real file (h264 1920×640@60) showed natural colors, with the QML label on top.
  - hwdec: `Using hardware decoding (vaapi-copy)`, `VO: [libmpv] 1920x640 nv12`. Direct `h264-vaapi` failed with `Could not create device`, so W-008 follows up. This driver does not support Vulkan decode (`VK_KHR_video_decode_queue` missing).
  - No deadlock: the position advanced steadily to about 11.3 s over a 12 s run, with hwdec on and off. `VLC2_HWDEC=no` gives software decode, yuv420p.
  - Git: `master` with `5973cfe` (docs + spike) and `c41a0ca` (locale fix). No remote, nothing pushed (D-006).
- **Waiver:** none
- **Follow-up:** W-008 (zero-copy Video Acceleration API, VA-API) before judging the N-001 4K target. W-009 (locale guard in production code).

### 2026-10-12 — Product loop: N-001 tightened
- **Phase:** 6 to 3 (spec change, no lock affected)
- **Result:** applied
- **Evidence:** the maintainer: "similar or even better performance than the real VLC … 120fps at 1080p, 60fps at 4K". N-001 now sets 1080p120 / 2160p60 with zero drops, plus a side-by-side comparison with VLC.
  - Blast radius: W-008 (zero-copy VA-API) becomes a must. A new W-010 adds a perf harness. S9 adds the VLC comparison.
  - D-001/D-009 stay unchanged. If the GL FBO path cannot reach the target, reopen D-009 (QQuickRhiItem/Vulkan).

## 2026-10-12 — S0 W-004/W-005 (cloud sandbox, Qt 6.12 + mpv 0.41 from conda-forge, Xvfb + llvmpipe)
- `cargo test --workspace`: 14 tests pass (core 3, settings 4, library 2, visual-diff 5). `cargo clippy --workspace --all-targets`: clean.
- `vlc2 av://lavfi:testsrc…`: mpv events (time-pos, title, volume) reach the `PlayerBridge` QML singleton through `QmlMethodInvoker` and then `pumpEvents`.
- Visual-diff rule (R-001):
  - The tool computes per-pixel CIEDE2000 after a σ=1.0 px Gaussian blur on both images.
  - A pixel fails above a ΔE00 (CIEDE2000 color difference) of 2.3.
  - Each visual case fails above its ratio: default 0.5 %, text-bearing components 1 %.
- Rationale, measured on Toggle: Qt's and Figma's text rasterizers differ in stem coverage. Unblurred text never matches (≈50–70 px). σ=1.0 removes that difference (ON 21 px, OFF 0 px). A 1 px text shift still fails (110–150 px). Shapes alone pass unblurred (ON 6 px, OFF 0 px).
- Renderer choices from the same measurements:
  - `RoundRect` (Qt Quick Shapes, curve renderer) instead of `Rectangle` (16 to 6 corner pixels).
  - `Text.CurveRendering` (best of Curve/Qt/Native).
  - `UiText` adds Figma's line-box centering: font height rounded, glyphs centered (+0.24 px at Inter 12).
- Toggle ON: PASS 21/2176 (0.97 %, limit 1 %), max ΔE00 5.5. Toggle OFF: PASS 0/2176. Figma references: crops of the 536:1014 component-set render (`tests/visual/figma/`).

### 2026-10-12 — S0 on the maintainer's machine (W-008, W-011, W-012, W-013)
- **Phase:** 6 (slice S0)
- **Result:** pass, with one open item (4K60 start-up drops)
- **Evidence (observed on device):**
  - Bundle: 45/45 files match the manifest. `cargo build --workspace` OK. `cargo test --workspace`: 14 pass. Clippy clean.
  - Visual diff: the cloud build failed ToggleOn on the real GPU (39/2176 px). Qt's GPU text is ~14 % heavier than Figma's, and its baseline is fractional.
    - Fix in `UiText`: the baseline snaps to a whole pixel, and glyphs are drawn at 4x and box-filtered.
    - Result: ToggleOn 0/2176 (max ΔE00 2.11), ToggleOff 0/2176 (max 1.62). A seeded 1 px label shift fails (154 and 101 px).
  - Figma export: `file.json` with vector paths (42 MB), 425 1x PNGs, 88 image fills, 100/425 2x PNGs.
    - SVG and the remaining 2x renders: HTTP 429, Retry-After 398,827 s.
    - Variables: HTTP 403 (Enterprise-only; the file has none).
  - hwdec (`tools/hwdec-check.sh`, 60 Hz): `hwdec-current=vaapi` (nv12) on 1080p H.264, 1080p HEVC and 2160p60 HEVC.
    - Dropped frames: 0, 0–1, and 4, all in the first ~1.6 s. Decoder drops 0. Delayed frames 0.
    - The 4K clip is test-videos.co.uk's Jellyfish 1080p HEVC, upscaled with ffmpeg. The site has no 4K.
  - GUI tests now run in a private KWin session (`kwin_wayland --virtual`, `tools/headless.sh`). The results match the desktop (toggles 0 px, vaapi).
- **Waiver:** none
- **Follow-up:** 4K60 start-up drops against N-001 (W-010).

### 2026-10-12 — Slice S1: player shell plays a file
- **Phase:** 6 (slice S1)
- **Result:** pass
- **Evidence (observed on device, in private KWin sessions; nothing shown on the desktop):**
  - Visual (R-001): scene `Player` against Figma 247:445 at 1920x1080, whole frame, no masks. The Figma picture stands in for the video.
    - 1237 of 2,073,600 px over ΔE00 2.3 (0.060 %, limit 0.5 %), max ΔE00 12.4.
    - All remaining differences are on text (W-014). Toggles still 0 px.
  - Icons: `tools/figma-icons.py` turns the 203 drawable variants of the Figma Icon set into outline data. The tool merges strokes and clips inside-strokes with QPainterPath. The icons are drawn at 4x and box-filtered.
  - Text rules measured on this frame:
    - Line box = font height, rounded.
    - The baseline snaps to a whole pixel.
    - A box on a fractional position is drawn from the whole pixel above/left.
  - Function (kwin-mcp session, `jellyfish_1080_h264.mp4`, state read back through mpv IPC):
    - The play button pauses (`pause=true`) and shows the play icon.
    - A click on the volume wedge sets `volume=41.4`.
    - The speaker button sets `mute=true`.
    - The fullscreen button fills the 1920x1080 screen and switches its icon.
    - A drag of the seek handle to 87 % lands at 9.38 s of 10.01 s, and playback continues.
    - `hwdec-current=vaapi`.
  - Bug found and fixed: a seek from the UI thread froze playback. A synchronous mpv command waits for a frame that the blocked UI thread must schedule. mpv commands now run on their own thread in `vlc2-core`. New test: `seek_moves_position`.
  - `cargo test --workspace`: 15 pass. Clippy clean.
- **Waiver:** none
- **Follow-up:** W-014 text weight. Previous/next, menus and shortcuts belong to S2.

### 2026-10-12 — Slice S2, part 1: shortcuts, hide-UI, drag-and-drop
- **Phase:** 6 (slice S2)
- **Result:** pass for W-020 and W-021. W-024 implemented but untested.
- **Evidence (private KWin sessions):**
  - Visual: scene `PlayerHidden` against Figma 3328:11554: 0 of 2,073,600 px over ΔE00 2.3 (max 1.22). `Player` unchanged at 0.060 %.
  - kwin-mcp run:
    - `F` enters fullscreen with floating bars. 4.5 s later the bars are gone. A pointer move brings them back.
    - `Space` sets `pause=true`. `M` sets `mute=true`. `Down` sets `volume=95`.
    - `Left` seeks back. `Esc` leaves fullscreen.
  - `vlc2-settings`: `[shortcuts]` table with defaults. New test: `shortcuts_default_to_figma_and_can_be_overridden`. `cargo test --workspace`: 16 pass.
- **Waiver:** none
- **Follow-up:** backdrop blur under the floating bars (95 % opaque, so barely visible). A drop test.

### 2026-10-12 — Slice S2, part 2: time labels, queue
- **Phase:** 6 (slice S2)
- **Result:** pass for W-023 and W-026
- **Evidence (private KWin sessions):**
  - Current Time: click, type `0:07`, Enter. mpv `time-pos` becomes 7.27, and playback continues. Duration: a click shows `-00:00:02` (time left).
  - Queue: `vlc2 a.mp4 b.mp4` gives mpv `playlist-count=2`, with the first file playing.
    - New test `queue_next_and_previous`. The test fails when `next` becomes a no-op.
    - `cargo test --workspace`: 17 pass. Clippy clean. All 4 visual cases pass.
- **Waiver:** the hover/edit states of the time labels have no visual case yet.
- **Follow-up:** S2 still needs W-022 (audio/subtitle menus, external subtitles) and W-025 (Open network stream dialog).

### 2026-10-12 — Slice S2, part 3: Open network stream dialog; bundled font was not being used
- **Phase:** 6 (slice S2)
- **Result:** pass for W-025. W-014 largely resolved.
- **Evidence (private KWin sessions):**
  - Visual: scene `OpenNetworkStream` against Figma 6216:13614: 1115 of 661,288 px (0.169 %, limit 0.5 %), max ΔE00 10.9. The disabled Save button reproduces Figma's luminosity blend.
  - Function (kwin-mcp):
    - `Ctrl+N` opens the dialog over the player, and the URL box takes the keyboard.
    - Save is disabled while the box is empty.
    - Save with a path loads the path (mpv `path` = the typed file, `video-format=hevc`, playing).
  - Root cause of the heavy text (W-014): this machine has Inter 4 installed as "Inter", and Qt used it instead of the bundled files. D-014 bundles Inter 3.19 under its own family name. Results:
    - Player: 0.060 % to 0.038 % (798 px, max ΔE00 12.4 to 6.9).
    - Toggle: max ΔE00 2.11 to 1.27.
  - `cargo test --workspace`: 18 pass (new: `unpacks_and_repairs_fonts`). Clippy clean. 5 visual cases pass.
- **Waiver:** dialog drop shadow and backdrop blur not implemented.
- **Follow-up:** W-022 (track menus) is the last S2 item.

### 2026-10-12 — Slice S2, part 4: track panel
- **Phase:** 6 (slice S2)
- **Result:** pass for W-022. S2 acceptance met, except the items in W-027.
- **Evidence (private KWin sessions):**
  - Visual: `TracksSubtitles` against the subtitles variant of Controls 491:1780: 772 of 209,600 px (0.368 %, limit 0.5 %). `TracksAudio`: 862 px (0.411 %). The differences are text ink only.
  - Function (kwin-mcp, `tests/media/tracks.mkv` with 2 audio + 2 subtitle tracks):
    - The subtitles button opens the panel and turns orange.
    - The panel lists None / English (checked) / Japanese, and the video shows "English line".
    - A click on Japanese sets mpv `sid=2`. None sets `sid=no`.
    - Audio tab, then Japanese, sets `aid=2`.
    - The panel lists the output devices of this machine.
    - Playback keeps running, and the panel stays open.
  - Bug found and fixed: presses on the panel and the floating bars fell through to the video and toggled pause.
  - `vlc2-core`: new tests `external_subtitle_is_listed_selected_and_can_be_turned_off`, `language_codes_become_names`. `cargo test --workspace`: 20 pass. Clippy clean. 7 visual cases pass.
- **Waiver:** the "add subtitle" file dialog was not exercised (portal dialog in a private KWin session). The core test covers `sub-add` itself.
- **Follow-up:** W-027, then S3.

### 2026-10-12 — Slice S3: music mode
- **Phase:** 6 (slice S3)
- **Result:** pass
- **Evidence (private KWin sessions):**
  - Visual: scene `PlayerMusic` against Figma 4767:23726 at 1920x1080, whole frame, no masks.
    - 4555 of 2,073,600 px over ΔE00 2.3 (0.220 %, limit 0.5 %).
    - The control bar (±15 s icons with their "15", 244 waveform bars, handle) matches to a few pixels.
    - The rest is the backdrop blur and glow approximation.
  - Function (kwin-mcp, `tests/media/song.mp3`: 40 s tone with a loudness envelope, embedded cover, title/artist tags):
    - The app switches to the music layout by itself.
    - The app shows the cover from the file over its blurred copy, and the caption "untangle - juxtopposed".
    - The waveform follows the envelope.
    - "+15" moved `time-pos` from about 11 s to 26.5 s.
    - No scratch file stays behind.
  - `vlc2-core`: `waveform()` decodes through a private mpv (`ao=pcm`, 4 kHz mono) and returns normalized peaks.
    - Tests: `peaks_follow_the_envelope`, `decodes_a_quiet_then_loud_tone`, `missing_file_has_no_waveform`.
    - `cargo test --workspace`: 23 pass. Clippy clean. 8 visual cases pass.
  - Icon text: the Figma vector export does not contain the "15" in the skip icons. `tools/figma-icons.py` sets the "15" from the bundled font.
- **Waiver (lifted):** W-030 later compared the second music frame (4778:25123) as `PlayerMusic@browser`.
- **Follow-up:** W-030, then S4.

### 2026-10-12 — Slice S4, part 1: library index (W-040)
- **Phase:** 6 (slice S4)
- **Result:** pass (backend only; no UI yet)
- **Evidence:** `vlc2-library` tests on temporary folder trees: `scan_indexes_media_and_lists_folders`, `rescan_adds_new_files_and_drops_deleted_ones`, `search_matches_file_names_only`, `home_rows_follow_playback_history`, `media_kind_comes_from_the_extension`.
  - Each seeded bug fails a test: deleted files not dropped, and wrong order of frequent folders.
  - `cargo test --workspace`: 28 pass. Clippy clean.
- **Waiver:** not wired into the app. Only `reopening_keeps_schema_version` exercises the schema v1 to v2 migration.
- **Follow-up:** W-041…W-043.

### 2026-10-13 — Slice S4, part 2: library screen and navigation (W-041, part of W-043)
- **Phase:** 6 (slice S4)
- **Result:** pass for what is built. S4 is not complete.
- **Evidence (private KWin sessions):**
  - Visual: scene `Library` against Figma 970:2703: 5747 of 1,174,821 unmasked px (0.489 %, limit 0.5 %). `LibraryPlain` against 970:4028: 5937 px (0.460 %).
    - Masked: the inside of each thumbnail (picture resampling). The tool compares a 4 px rim, the corners and the progress bars.
    - Also masked in the first visual case: the mini-player (S5).
    - Both visual cases are close to the limit. The remaining differences are label text and the left end of the progress bars.
  - Function (kwin-mcp, isolated home, `vlc2 --add-folder` on a folder with Shows/S01/{e1,e2}.mp4 and Music/song.mp3):
    - The scan logs `added: 3`.
    - The library opens on "Library" with the folder.
    - Double-clicks walk Library ▸ vlc2-lib ▸ Shows ▸ S01, with the breadcrumb and "2 items".
    - A double-click on e1.mp4 switches to the player and plays it, with e2 queued (mpv `playlist-count=2`).
    - The database row for e1 gets `play_count=1`, the position and the duration.
    - The player's sidebar button returns to the library.
    - Typing "song" in Search lists song.mp3 from the whole library.
  - Text placement: the agent tried the unsnapped sub-pixel rule that the library labels suggested. Every visual case got worse, so the snapping rule stays.
  - `cargo test --workspace`: 28 pass. Clippy clean. 10 visual cases pass.
- **Waiver:** resume-on-reopen and the folder dialog were not exercised.
- **Follow-up:** W-042 Home, the rest of W-043, W-044 thumbnails.

### 2026-10-13 — Slice S4, part 3: thumbnails (W-044)
- **Phase:** 6 (slice S4)
- **Result:** pass
- **Evidence:**
  - `vlc2-core::thumbnail` tests: a 1280x720 source gives a JPEG whose header says 320x180, with no scratch files left. Audio without cover art and a missing file give none.
  - `vlc2-app` tests: FNV-1a reference vectors. The cache name is stable per file and changes with the path and the content.
  - kwin-mcp (isolated home): a search for "." lists the 3 library files with their pictures (2 video frames, the mp3's cover art). 3 files appear in `.cache/vlc2/thumbnails`.
  - `cargo test --workspace`: 32 pass. Clippy clean. 10 visual cases pass.
- **Waiver:** none
- **Follow-up:** the app never removes old cache files. For very long folders, the app makes thumbnails in listing order, not visible-first.

## Slice S4, part 4: Home (2026-10-13)
- `tests/visual/run.sh`: 11 visual cases pass. New: `Home` against 6261:15078, 0.316 % (limit 0.5 %; picture interiors masked as in `Library`). Library 0.488 %, LibraryPlain 0.460 %.
- `cargo test --workspace`: 32 pass. Clippy clean. A seeded bug (title and artist swapped in `set_tags`) fails `home_rows_follow_playback_history`.
- Isolated kwin-mcp session with `--add-folder`:
  - The agent played `Music/song.mp3` from the folder browser and returned to the library.
  - Home showed the song under "Listen Again" with its cover, title and artist. Home showed its folder under "Frequently Visited Folders".
  - A double-click on the folder card opened it in the folder browser.
- Not covered:
  - "Continue Watching" in the interactive run. Only the library unit test and the visual case cover it.
  - Text rows on fractional pixels are still slightly off Figma. Rounding the absolute baseline made Library fail at 1.8 %, so the rule stays.

## Slice S4, part 5: list view and menus (2026-10-13)
- `tests/visual/run.sh`: 15 visual cases pass. New:
  - `LibraryList` against 970:3792: 0.122 % (mini-player and the 32 px pictures masked).
  - `ViewOptions` against 858:3290: 0.167 %.
  - `SortOptions` against 856:2215: 0.464 %.
  - `FileMenu` against 2404:13340: 0.447 %.
- Text: the agent swept the vertical glyph offset against the file-menu Figma reference (-0.25 … +0.75 px).
  - The minimum was near -0.1 px (0.704 % to 0.452 %).
  - The offset applies to every text as `UiText.figmaLift`.
  - 13 of the 14 other visual cases improved or stayed equal. Home went from 0.316 % to 0.355 %.
  - The offset is a measured constant, not an explained rule.
- The app draws icons into a texture 2 px larger than their box, so the dot of `sort-active` is no longer cut off.
- `cargo test --workspace`: 34 pass. Clippy clean.
  - Seeded bugs: oldest-first reversed; `mark_watched` not resetting the position; a new play not clearing the mark.
  - These bugs fail `sort_orders` and `marking_as_watched_fills_the_progress_until_played_again`.
- Isolated kwin-mcp session:
  - View Options switched the grid to a list.
  - A right-click on a row opened the file menu, moved up to fit the window.
  - "Mark as Watched" dimmed the row and filled its bar.
  - Sorting Options (scrolls inside a 720 px window), then "Unwatched First", put the unwatched file first and lit the sort dot.
- Not covered: the interactive run did not click "Add to Queue", "Show in File Explorer", "Resync" or the folder menu. Menus have no backdrop blur yet (W-027).

## Slice S5, part 1: mini-player (2026-10-13)
- `tests/visual/run.sh`: 16 visual cases pass. New: `MiniPlayer` against the Default variant of 970:3091, 0.093 %.
  - `Library` (0.449 %) and `LibraryList` (0.123 %) now compare the mini-player and its shadow too.
  - Only the inside of its picture is masked.
- Isolated kwin-mcp session, 2 files on the command line:
  - The sidebar button showed the library, with the video running in the mini-player.
  - Hover showed the controls over the dimmed picture, and the seek handle (as Variant3).
  - "next" switched mpv to the second file. "play/pause" paused it. The agent read both back over mpv IPC.
  - "open" returned to the player, with the video back in its frame.
- Regression found and fixed on the way: an imperative move of the video item orphaned it during start-up, and nothing played. Its parent is now a binding. Verified by a start with a file and a read of `idle-active = false` over IPC.
- Not covered:
  - Stop, seek and double-click on the mini-player.
  - Music (cover art) in the mini-player.
  - The hover variant has no visual case, because its Figma frame sits on a fractional pixel.

## Slice S5, part 2: queue (2026-10-13)
- `tests/visual/run.sh`: 17 visual cases pass. New: `MiniPlayerQueue` against Variant2 of 970:3091, 0.362 %.
  - Masked: the total length. Figma's mock says "2h 3m" over rows that add up to 1h 35m.
  - The component is 689.69 px tall in Figma. Ours is 690.
- `cargo test --workspace`: 35 pass. Clippy clean.
  - New core test `queue_lists_jumps_moves_and_removes`. The test fails with the seeded bug "move target not adjusted for mpv's insert-before index".
  - `resume_position_round_trip` covers `Library::duration`.
- Isolated kwin-mcp session with 3 queued files:
  - The queue button opened the list, with the current entry in the accent color.
  - A double-click on the third entry made mpv play it.
  - A selection of the second entry and a press on "remove" took it out of mpv's playlist.
  - A drag of the second entry's grip above the first swapped them. The agent read all of these back over mpv IPC.
  - Lengths and the total appeared for played files.
- Found on the way: a double-click on a queue row also opened the player. The mini-player's double-click handler covered the whole panel. The handler is now limited to the picture.
- Not covered: the "add" file dialog. A queue longer than the list (scrolling). Once, the queue did not take a double-click right after it opened.

## Slice S5, part 3: playlists (2026-10-13)
- `tests/visual/run.sh`: 18 visual cases pass. New: `NewPlaylist` against 6259:14954, 0.281 %.
  - The 2 px dashed ring of the file box is masked.
  - Unmasked, the result is 0.60 to 0.74 %, depending on the dash phase. Figma's phase differs per side.
- `cargo test --workspace`: 36 pass. Clippy clean. New `playlists_keep_their_entries_in_order`. The test fails with the seeded bug "append reuses the last position".
- Isolated kwin-mcp session:
  - "Playlists", then "+", opened the dialog with the name focused.
  - Typing a name and Enter saved it, and the card appeared.
  - In a folder, right-click, then "Add to Playlist", listed the playlist and "New Playlist". A click on the playlist added the file.
  - The opened playlist showed the file with its thumbnail under the crumb "Playlists ▸ Jellies".
- Not covered: play, shuffle or queue a playlist from its menu. The picker's "New Playlist" path. Saving a network stream as a playlist. The file dialog, and dropping files into the dialog.

## Slice S5, part 4: recent (2026-10-13)
- `cargo test --workspace`: 37 pass (new `recent_lists_played_files_newest_first`). Clippy clean. 18 visual cases pass.
- Isolated kwin-mcp session with a video and a song on the command line (no library folder):
  - After "next", the library's "Recent" section listed the song first and the video second.
  - The mini-player showed the song's cover, title, folder and artist.
- Not covered: in that run, thumbnails had not arrived within 2.5 s, so the cards showed the kind icons. A seeded bug (ascending order) fails the new test.

## Slice S6, part 1: settings pages, look only (2026-10-13)
- `tests/visual/run.sh Settings@`: 16 of the 19 settings frames pass, 0.185 % to 0.438 % (limit 0.5 %). They render from generated data, without per-page code.
- The 3 others are commented out in `cases.txt` (W-061):
  - Audio 3073:15879 (2.36 %: "EQ" preset control, visualizer picker).
  - Audio 3180:17398 (equalizer editor, also drawn scrolled; 36.9 %).
  - Extensions 6575:17137 (1.41 %: add-ons list).
- Each frame shows only the top 795 px of its page. Rows further down exist in the data (and render), but have no Figma reference to compare with. Collapsed and expanded frames of a page mostly show the same visible part.
- Nothing is wired. Controls show Figma's mock values. The app cannot open the window yet (W-062). This slice has no unit tests yet.
- Incident: to clear a stuck run of these scenes, the agent ran `pkill -x kwin_wayland`. The command also killed the maintainer's desktop compositor. Stuck runs now stop by PID only. The per-scene timeout in `run.sh` is 20 s (was 60 s).

## Slice S6, part 2: settings store, theme and accent (2026-10-13)
- `cargo test --workspace`: 38 pass. New: `row_values_keep_their_type`; removal of `untagged` from `Value` fails it. Clippy clean. 34 visual cases pass.
- Isolated kwin-mcp session (own HOME):
  - Ctrl+P opened the window.
  - The blue accent recolored the app at once (sidebar, switches, selected segment).
  - The agent set a switch and "System".
  - `settings.toml` then held `general/appearance/accent-color = 5.0`, `general/appearance/theme = 2.0` and the switch as `true`.
- Not covered:
  - A restart that shows the values come back.
  - The Light option (the agent clicked only System).
  - Sliders and fields in the live window.
  - `SettingsBridge` has no unit test. Its logic is the JSON-to-value mapping.
- Derived, not designed: accent presets other than orange get their dim and dark companions by scaling (0.81 and 0.26, orange's own ratios). The logo follows the accent.

## Slice S6, part 3: remaining settings pages (2026-10-13)
- `tests/visual/run.sh`: 37 visual cases pass, among them all 19 settings frames (0.105 % to 0.431 %). The 3 parked visual cases are back. New pieces:
  - List box and search toolbar (Extensions 0.160 %).
  - Stacked options, and Figma's own tick positions on sliders (Audio 0.193 %).
  - Equalizer editor (Audio, scrolled frame, 0.105 %).
- The generator now reports no unrecognized control in any frame.
- These pieces are still look only (W-061). This part has no new unit tests.

## Slice S6, part 4: settings that act (2026-10-13)
- `cargo test --workspace`: 39 pass. New core test: `options_reach_mpv_and_bad_ones_are_ignored`.
  - Its first version (volume above `volume-max`) still passed with the option setter disabled.
  - The agent rewrote it on `mute` and `volume`. The new version fails with that seeded bug.
- Restart: a settings file held Light and the green accent. The app started light with green accents (isolated session, `XDG_CONFIG_HOME` pointing at the file).
- mpv: a settings file held hue 0.75, subtitles off, audio delay "0.5", subtitle delay 0.6 and precise seeking off.
  - 2 seconds after start, mpv reported `hue 50`, `sub-visibility false`, `audio-delay 0.5`, `sub-delay 1.0`, `hr-seek false`.
  - `saturation` (not in the file) stayed 0.
- Not covered:
  - A change of one of these values in the open window while a file plays (same `apply()` path, not exercised).
  - Volume step, "Hide after" and "Start videos in fullscreen".
  - Whether the -100…100 mapping of the picture sliders feels right.
- Seeks no longer force `+exact`. They follow `hr-seek`, which is on unless the setting turns it off.
- The light theme is visibly unfinished (the library sidebar stays dark): S7.

## Slice S7, part 1: onboarding (2026-10-13)
- `tests/visual/run.sh`: 48 visual cases pass. New: 11 onboarding visual cases, 0.091 % to 0.186 % (welcome 0.145 %).
  - Masks, both for Figma inconsistencies: the Back button in the 8 non-orange theme frames (only the orange frame has it).
  - Also masked: the caption of the gray frame (set in Regular there, Light elsewhere).
- Text: the welcome paragraph ended 1 px short on its 595 px lines (0.570 %, failing).
  - A probe showed that Qt's word spaces are about 0.05 px narrower than Figma's. Word spacing +0.05: 0.145 %. +0.1: 0.328 %. Letter spacing and kerning were not the cause.
  - The offset applies to every text as `UiText.figmaSpace`. 37 of 48 visual cases improved, 7 got slightly worse (largest +77 px on PlayerMusic), and no result changed.
  - Like `figmaLift`, the offset is measured, not explained.
- `cargo test --workspace`: 39 pass. Clippy clean. The agent removed the unused typed `theme` / `accent` settings fields, because the window's values are the one source. Old files with those keys still load.
- Isolated kwin-mcp session, fresh HOME:
  - The welcome page came up over the library. Next.
  - Green recolored the preview, the buttons and the app behind at once. Next.
  - Finish closed the onboarding. `settings.toml` then had `onboarding_done = true` and the accent value 3.
- Not covered: the Light and System tiles, Back, the Browse dialog. Also not covered: adding the chosen folder, and that a second start skips the pages. A fresh HOME has no videos folder, so the onboarding added none.

## Slice S8, part 1: Keyboard Shortcuts dialog and app menu (2026-10-13)
- `tests/visual/run.sh`: 50 visual cases pass. New: `KeyboardShortcuts` against 2437:14832, 0.092 %. `AppMenu` against 6062:13354, 0.318 %.
- `cargo test --workspace`: 40 pass (new `every_shortcut_can_be_read_and_rebound`). Clippy clean.
- Isolated kwin-mcp session with a 40 s song playing:
  - The "more" button opened the app menu. "Keyboard Shortcuts" opened the dialog.
  - A click on the Play / pause hotkey, a press on K, then Save, wrote `play_pause = "K"`.
  - Afterwards, Space left playback running, and K paused it (mpv `pause` read over IPC).
- 2 earlier attempts at this run were invalid and do not count. One ran against a clip that had already ended (mpv stays paused at the end). One clicked before the dialog had opened.
- Not covered:
  - Search in the dialog, recording modifier combinations or Escape, Cancel.
  - Open File(s) / Open Folder (file dialogs).
  - "Open Recent" from the menu.
- A seeded bug ("mute" rebinding the volume-down slot) fails the new test.
- Derived: the dialog lists 9 more actions than Figma's frame, in 2 extra sections.

## Slice S8, part 2: Add Subtitles (2026-10-13)
- Visual: `AddSubtitles@file` 0.185 % and `AddSubtitles@online` 0.104 % pass.
  - `AddSubtitles@folder` is at 0.502 % (limit 0.5 %). The suite leaves it out, without a mask.
  - About 3800 of its 4212 differing pixels are the top rows of the 30 file names. A sweep showed that the text position is right (±0.15 px doubles the count).
  - The dashed links match Figma's rule: a whole number of ~16 px periods per line, and half a dash at both ends.
  - Each dash is 55 % of the period, on a pixel boundary.
- `cargo test --workspace`: 43 pass. Clippy clean.
  - New: `subtitles_match_videos_by_name`, `attached_subtitles_are_replaced_as_a_set`, `databases_of_every_earlier_version_open`.
  - The external-subtitle core test now also adds the same file twice. The test fails with the seeded bug "always sub-add".
- Caught before commit: the new migration was inserted before the playlists migration, which would have broken every existing database. The order is fixed, and the new migration test pins it.
- Isolated kwin-mcp session on a folder with e1.mp4, e2.mp4, e1.srt, e1_Spanish.srt, e2.en.srt:
  - The folder dialog paired e1.mp4 with e1.srt, and e2.mp4 with e2.en.srt. Save stored both rows.
  - The file dialog for e1.mp4 showed e1.srt ticked, and e1_Spanish.srt. A tick on e1_Spanish.srt and Save stored both in order.
- Playback, verified over mpv IPC: e1.mp4 then had e1.srt once, and e1_Spanish.srt selected.
  - A first version listed e1.srt twice, because mpv had loaded it by itself.
  - The player now selects an already loaded file instead of adding it again. The player applies attachments when the file has finished opening.
- Not covered: Browse (folder dialog), Cancel, a folder with no matches. Also files with 2 or more candidates in folder mode: the app takes the first match, and the user cannot choose yet.

## Slice S8, part 3: player right-click menu (2026-10-13)
- `tests/visual/run.sh`: 53 visual cases pass. New: `PlayerMenu` against 6065:13616, 0.233 %.
- Isolated kwin-mcp session with a song:
  - A right-click beside the cover art opened the menu ("Pause" while playing, the shortcut labels from the settings).
  - "Hide UI" removed both bars, and the cover centered again.
  - Esc brought the bars back.
- Found on the way: handlers declared inside `PlayerView` land in the video area (the screen's default property). The first version reacted only on the cover art. The screen itself now takes the right-click.
- Not covered: the other rows of the menu, Ctrl+\ and Ctrl+Q as keys, the menu over a video.

## Slice S8, part 4: queue panel of the player (2026-10-13)
- `tests/visual/run.sh`: 54 visual cases pass. New: `QueuePanel` against the `Queue` panel of the Controls board (variant queue), 0.258 %.
  - The mock total is masked, as in `MiniPlayerQueue`.
  - `MiniPlayerQueue` still passes (0.342 %) after the list was generalized.
- `cargo test --workspace`: 43 pass.
  - The queue test now also shuffles 8 entries (same set, a different order, the playing entry kept) and unshuffles back. The test fails when unshuffle is disabled.
  - A shuffle that leaves all 8 entries in place by chance (1 in 40 320) would fail the test wrongly.
- Isolated kwin-mcp session with 3 queued files:
  - The playlist button opened the panel and lit up.
  - "repeat" set mpv `loop-playlist` to `inf`.
  - A double-click on the third entry played it. The agent read both values over IPC.
  - "shuffle" reordered the list, with the playing entry still marked.
- Not covered: remove, drag and "+" in this panel (same code as the mini-player's list). Turning repeat and shuffle off again. A row selected before a shuffle stays highlighted by position.

## Settings dropdowns (2026-10-13)
- 54 visual cases and 43 unit tests pass. Clippy clean. The closed dropdowns are unchanged (`Settings@999:5047` 0.168 %).
- Isolated kwin-mcp session: Settings, Audio, "Replay gain" opened a list (Off ticked, Track, Album). Track closed the list, the row showed Track, and mpv reported `replaygain = track`.
- Headless start with a seeded `settings.toml` (Repeat All, Deinterlacing On, Aspect ratio 4:3, Format JPEG, Replay gain Album):
  - mpv reported `loop-file = no`, `loop-playlist = inf`, `deinterlace = yes`, `video-aspect-override = 1.333`, `screenshot-format = jpg`, `replaygain = album`.
- Not covered:
  - The agent clicked only the replay gain list.
  - The open list has no Figma reference, because Figma draws dropdowns closed. Its look follows the app's other menus.
  - The list has no keyboard navigation.

## Settings Browse buttons (2026-10-13)
- 19 settings visual cases pass unchanged.
- Isolated kwin-mcp session:
  - Browse on General > Log file opened a file picker titled "Log file".
  - Browse on Recording > Save recordings to opened a folder picker. A selected folder wrote its path to `recording/recording/save-recordings-to` in the session's `settings.toml`.
- Not covered: accepting a file in the file picker. The agent did not read `screenshot-dir` back from mpv. The picker is Qt's own dialog, not a Figma design.

## Equalizer behavior (2026-10-13)
- `cargo test --workspace`: 44 pass. New: `audio_filters_chain_normalisation_and_the_changed_bands`; flat bands kept in the chain fail it. Clippy clean. 54 visual cases pass.
- One run of the suite printed 2 FAILED lines. 5 later runs did not reproduce them. The failing test was not identified.
- Headless start with a seeded `settings.toml` (Equalizer and Normalize loudness on, preamp 0.6, 60 Hz 0.75, 16 KHz 0.25):
  - mpv's `af` was `loudnorm` plus `lavfi [volume=4.0dB, equalizer f=60 g=10.0, equalizer f=16000 g=-10.0]`.
- Isolated kwin-mcp session:
  - "Open Equalizer" showed the band editor, and the rows below moved down.
  - A drag of the 60 Hz thumb up 80 px showed 9.9 dB and stored `audio/effects/equalizer/60-hz = 0.748`.
- Not covered: the agent did not click the Equalizer switch live (seeded instead). How it sounds. Figma's 12.0 dB preamp is drawn, but counts as 0 until moved.
- Seen while testing: wheel events from the test tool scroll the settings page erratically. 5 ticks moved 3 px, and one 120 px smooth event went to the end. A real mouse did not reproduce it. Verify by hand.
- QML errors show in the test session only with `QT_FORCE_STDERR_LOGGING=1`.

## Onboarding shortcut set (2026-10-13)
- 44 unit tests pass. They cover the shortcut defaults and the 27 actions, and `cycle_track` in the subtitle test.
  - The subtitle test fails when the command cycles another property.
- Clippy clean. 54 visual cases pass.
- Isolated kwin-mcp sessions, mpv read over IPC:
  - V and B moved `sid` and `aid` from 1 to 2.
  - `>` and `<` moved `playlist-pos` 0, 1, then 0.
  - `.` paused, and `,` stepped back one frame (5.067 to 5.033 s).
  - Q opened the queue panel.
  - L switched to the library and back, and M still muted afterwards.
  - Shift+S wrote a 1260x625 PNG of the picture to the folder set in settings.
- mpv's own `screenshot` fails here ("Input image format vaapi not supported by libswscale"), so the app grabs the video item.
- Not covered: snapshot as JPEG / WebP. The pictures-folder default (the test set a folder). Rebinding the new actions in the dialog.
- Test-tool note: `keyboard_key` with `period` / `shift+comma` does not reach the app as those characters. `keyboard_type` does.

## Derived light theme (2026-10-13)
- 54 visual cases pass: the dark renders are unchanged.
- The agent looked at `--light` renders of Library, LibraryList, Home, Player, Settings 999:5047, AppMenu, KeyboardShortcuts and QueuePanel. No dark panels or unreadable text are left.
- Not covered:
  - No Figma reference to compare against (derived). Contrast ratios not measured.
  - Switching the theme in the live window was not tested again after this change.
  - The agent did not look at onboarding, Add Subtitles, New Playlist and the track panels in light.

## Equalizer presets, dropdown placement (2026-10-13)
- 54 visual cases pass. Clippy clean.
- Isolated kwin-mcp session: a click switched the Equalizer on, and the agent selected the preset "Club".
  - mpv's `af` became `lavfi [equalizer 310 Hz +8.0, 600 Hz +5.6, 1 kHz +5.6, 3 kHz +5.6, 6 kHz +3.2]`, the Club row of the table.
  - This run also covers the switch, which the equalizer entry above had only seeded.
- A dropdown opened near the bottom of the window (19 presets) ran past its edge. With `margins`, the dropdown now moves up and shows 8 rows, scrollable (screenshot verified).
- Wheel scrolling of the settings page is correct with wheel-click units: 40 units moved 24 px, and 300 moved 180 px. The earlier jumps came from the tool's "smooth" events. The open loop in STATE.md is closed.
- The 17 preset rows match VLC's `modules/audio_filter/equalizer_presets.h` value for value.
- Not covered: presets other than Club in the live window. No automated test for `Equalizer.js` (no QML test harness yet).

## Videos / Music sections, remembered view (2026-10-14)
- `cargo test --workspace`: 44 pass. The scan test now asks for one kind, and removal of the filter fails it. Clippy clean. 54 visual cases pass.
- Isolated kwin-mcp session with a library of `Shows/a.mp4`, `Music/song.mp3`, `top.mp4`:
  - Music listed `lib`, and inside it only `Music`.
  - Videos listed `Shows` and `top.mp4`.
  - The first crumb was the section's name.
  - List View wrote `library/view/list = true` to settings.toml.
- Not covered: a new start that shows the list view come back. A root folder without media of the kind (the same filter hides it). Search still looks through both kinds.

## Backdrop blur under the player's panels (2026-10-14)
- 54 visual cases pass. The scenes have no video under their panels, so they are unchanged.
- Isolated kwin-mcp session, 1080p clip playing:
  - The queue panel and, in fullscreen, both bars showed a smooth blurred picture under their 95 % fill.
  - No artifacts at the rounded corners.
  - mpv reported 0 dropped and 0 delayed frames.
- Not covered: comparison with a Figma frame (no frame shows a panel over real video). 4K60 cost of the blur (W-010). The shadow is barely visible on a dark picture and was not measured.

## Settings search (2026-10-14)
- 19 settings visual cases pass unchanged.
- Isolated kwin-mcp session: typing "volume" showed "Search Results" with the heading Audio and its 3 volume rows, controls in place. A click on Video cleared the box and showed the Video page.
- Not covered: a search without matches. A value change from the results. A match on anything but the label.

## Settings buttons, picture sliders (2026-10-14)
- `cargo test --workspace`: 44 pass (`clear_history` is part of the recent-files test). Clippy clean. 54 visual cases pass.
- Isolated kwin-mcp session with seeded picture values (brightness 0.75, gamma 0.5417, saturation 0.1):
  - mpv started with brightness 50, gamma 50, saturation -69. Each slider is neutral at Figma's thumb position.
  - "Reset" on the Video page brought all 3 to 0.
- Found on the way: Qt's JS engine parses `f?.()` but does not call `f`. Because of this, the first version of the button handler did nothing.
- Same kind of session:
  - "Clear" on the Privacy page took the played entries in the test library from 3 to 0.
  - "Reset" under General > Advanced Options emptied `[values]` in settings.toml.
- Not covered: the agent did not click Open configurations folder, Reset all shortcuts and Edit Keyboard Shortcuts.
- After "Reset all settings", mpv keeps the options it already has until the next start.
- "Reset all settings" and "Clear history now" act at once, without a confirmation, because Figma shows none.

## Light theme, second look (2026-10-14)
- The agent looked at `--light` renders of the 3 onboarding pages, Add Subtitles, New Playlist, Open Network Stream, both track panels and the player menu.
  - Only New Playlist had dark leftovers (its 2 "add" marks). A `markBack` token fixed them.
  - The dark New Playlist visual case still passes (0.177 %).
- The agent looked into native-resolution snapshots and left them:
  - mpv cannot read VA-API frames for its own screenshot through the render API.
  - A grab at another size would need the picture's rectangle inside the item.

## Chapters tab (2026-10-14)
- `cargo test --workspace`: 45 pass. Clippy clean. 54 visual cases pass.
  - New: `chapters_are_listed_and_can_be_jumped_to`, on an EDL of 2 titled parts. A jump to the wrong index fails it.
- Isolated kwin-mcp session with a clip that carries 3 chapters:
  - The tab listed Winter / Spring / Summer with 00:00:00, 00:00:03, 00:00:06 at Figma's positions.
  - Positions in the panel: number at 24, title at 68, time right-aligned at 380.
  - A click on Summer moved mpv to chapter 2 at 6.97 s.
  - The chapter that plays has the brighter title.
- Not covered: the hover and current-row looks are derived (Figma shows neither).
- Core tests: `seek_moves_position` and `queue_lists_jumps_moves_and_removes` each timed out once, both times in the first run after a rebuild. 14 later runs passed. Noted in STATE.md.

## Bookmarks tab (2026-10-14)
- `cargo test --workspace`: 46 pass. New: `bookmarks_are_kept_per_file_in_playing_order`. The migration test covers v7. Clippy clean. 54 visual cases pass.
- Isolated kwin-mcp session:
  - "+" twice, 2 seconds apart, listed "chapters.mkv 1 00:00:04:003" and "chapters.mkv 2 00:00:06:106".
  - Both rows appeared under "2 Bookmarks", at Figma's positions.
  - A click on the first moved mpv to 4.004 s.
  - "-" then left only the second in the database.
- Not covered: bookmarks for streams. The selected-row look is derived.

## Playback panel (2026-10-14)
- 54 visual cases pass. Clippy clean.
- Isolated kwin-mcp session:
  - The gear button opened the panel, laid out as in Figma.
  - A drag of the speed thumb to the 1.5 mark showed "1.5x", and mpv reported `speed = 1.5`.
  - The Reverse switch set `play-direction = backward`, and the position ran from 5.00 s down to 4.44 s.
- Not covered:
  - The sleep timer firing (set, not waited for).
  - Reverse playback was slower than 1.5x in that second, and nobody judged its smoothness.
  - The app does not keep speed and reverse across files or restarts.
  - The sleep-timer options are ours (Figma shows only "Off").

## Video / audio / subtitle settings panels (2026-10-14)
- 46 unit tests and 54 visual cases pass. Clippy clean.
- The 3 panels have a scene (`SettingsPanel@video|audio|subtitle`). The agent compared their renders by eye with the Figma node data (positions, texts, selected segment, slider thumbs).
- Isolated kwin-mcp session on a clip with 2 audio and 2 subtitle tracks:
  - Gear, then the Subtitles tab, showed the panel over the video with its footer pinned.
  - A drag of the delay thumb to three quarters set mpv's `sub-delay` to 5.0.
  - Video, "Horizontal" mirrored the picture (watermark reversed, subtitle text not), with `vf = hflip` and `hwdec-current = vaapi-copy`.
- Before the fix, `hflip` failed on VA-API frames ("failed to configure the filter graph"). For this reason, the app switches to copying decode while a flip is on.
- Not covered: the audio delay slider (same code path as the subtitle slider), vertical flip, and that a return to "None" restores `vaapi`. Also the track / language fields after a track switch, and the cost of copying decode at 4K.

## More rows of the player's settings panels (2026-10-14)
- 46 unit tests and 54 visual cases pass. Clippy clean.
- Isolated kwin-mcp session:
  - A tap on the Rotate field showed "90 deg", turned the picture (subtitle upright) and set `video-rotate = 90`.
  - The Zoom dropdown listed 4 sizes, and "2:1 Double" set `video-zoom = 1`.
- Not covered live: aspect ratio, subtitle font size, outline thickness, background opacity, embedded format (same table and code path, `PlayerView.panelRows`). How the subtitle options look on ASS subtitles.
- The "Embedded Sub Format" switch starts on, but Figma draws it off. mpv keeps embedded styling by default.

## Slice S9: fixture corpus (2026-10-14)
- `tests/corpus/run.sh`: 18 of 18 as expected.
  - Played: av1.mkv, h264-aac.mp4, hevc-10bit.mkv, hevc-opus.mkv, mpeg2.ts, odd-size.mp4 (322x242, 4:4:4).
  - Also played: "spaces and ünïcode.mp4", tone.flac / mp3 / ogg / wav, video-only.mp4, vp9-vorbis.webm.
  - Left idle without a crash: empty.mkv, noise.mkv, text.mp4, truncated.mp4, missing.mp4.
- The script has both outcomes among its expectations. A wrong classification of either kind shows as WRONG.
- Not covered: what the window shows for a file that fails (the script reads only mpv's state). The files are 3 seconds long and synthetic.

## Message for an unplayable file (2026-10-14)
- Found with the corpus: a file that failed left an empty black player. Now the video frame shows "This file cannot be played" with the name and mpv's reason.
- Isolated kwin-mcp session with `text.mp4` (a text file): the message read "text.mp4: Unrecognized file format". 54 visual cases pass.
- Not covered: the message for a missing file or a stream that fails. The message in music mode. That the message clears on the next file (the bridge clears `error` on open).

## Slice S9: performance (N-001), first harness run (2026-10-14)
`tests/perf/run.sh`: release build, private KWin session on the real GPU (Arc B580). That session's screen is virtual at 60 Hz. The harness measures 20 s per clip after a 2 s settle. Synthetic clips are 30 s of `testsrc2` with noise.

| clip | decoder | fps | dropped | delayed | decoder drops | CPU (one core) | to first frame |
|---|---|---|---|---|---|---|---|
| 2160p60 AV1 / H.264 / HEVC / VP9 (synthetic) | vaapi | 60 | 0 | 0 | 0 | 15-17 % | 0.74-0.95 s |
| jellyfish 2160p60 HEVC (real) | vaapi | 60 | 0 | 0 | 0 | 19-22 % | 0.81-0.84 s |
| jellyfish 1080p30 H.264 / HEVC | vaapi | 30 | 0 | 0 | 0 | 12 % | 0.72-0.78 s |
| 1080p120 AV1 / H.264 / HEVC / VP9 | vaapi | 120 | ~1200 in 20 s | 0 | 0 | 16-17 % | 0.65-1.11 s |

- 4K60 meets N-001 in this run: no dropped or delayed frames, and hardware decoding for all 4 codecs.
  - A first run without the settle period counted 3-11 drops per synthetic 4K clip, all in the first 2 seconds.
  - The second run had no drops at start either. One counter went from 1 to 0, so mpv's counter is not strictly monotonic.
- 1080p120 cannot be judged here. The virtual screen shows 60 frames a second, so the display drops half the frames by design. The decoder kept up (0 decoder drops). A run on the maintainer's 120 Hz+ screen is necessary.
- Start-up (launch to first frame) is 0.65-1.11 s, under the 1.5 s of N-001.
- VLC side by side: VLC 3.0.24, same private KWin session, `vlc -I cli --loop`, its `stats` after the same time.
  - VLC's counters restart with each loop, so they cover the last pass only.
  - jellyfish 1080p30 H.264 / HEVC: 0 frames lost for both players.
  - jellyfish 2160p60 HEVC: VLC showed 50 frames and lost 58 in its last pass. VLC2 dropped none over the whole run.
- Not covered:
  - 5-minute runs. N-001 says 5 minutes, and this run is 20 s per clip.
  - GPU load, and the UI frame rate with overlays open.
  - VLC on the maintainer's real desktop, where it may do better than in a private KWin session.

## Playlist rename, delete, remove entry (2026-10-14, D-018)
- `cargo test --workspace`: 46 pass. Clippy clean. 54 visual cases pass.
  - The playlist test now removes entries by index, renames, and adds after a gap. Removal of the wrong index fails it.
- Private kwin-mcp session with a seeded 3-entry playlist:
  - Rename opened the dialog with the old name. "Summer mix" + Enter stored it, and the breadcrumb showed it.
  - "Remove from Playlist" on the second entry left top.mp4 and song.mp3.
  - Delete removed the playlist and its entries from the database.
- Noted: Rename and Delete use the single-tone `edit` and `close` icons, because no two-tone versions exist. Delete acts at once, like the other menu actions.

## Profiles and the Open Recent submenu (2026-10-14)
- `cargo test --workspace`: 47 pass. Clippy clean. 54 visual cases pass.
  - New: `profiles_keep_their_own_values`. It covers switching, unknown names, new from current values, duplicate and blank names, save and load.
- Isolated kwin-mcp session:
  - "Profile (Movies)" opened the submenu at Figma's place (x + 386, level with the row).
  - The submenu listed Movies (ticked), Music, Shows, Work and New.
  - Music wrote `profile = "Music"` and kept Movies under `[profiles.Movies]`.
- Not covered:
  - New. The name dialog is the playlist rename dialog, verified there.
  - The Open Recent submenu is built, but was not opened live.
  - Figma shows the app menu open under its submenu. Here the app menu closes.

## The library beside the player (2026-10-14)
- New visual case `PlayerBrowser` against Figma "Player" 187:328 (Playlists open beside the player): 0.152 % (limit 0.5 %). 55 visual cases pass.
- Found on the way:
  - Header tool icons are FG-A3, and the arrows FG-A2. Back stays bright even at the top.
  - List icons are the 24 px icons, centered in Figma's 32 px boxes.
  - The title bar's sidebar button shows `sidebar-active` while the library is open.
- Private kwin-mcp session with a seeded library:
  - The sidebar button slid the library beside the player in over the playing video, with the picture blurred under it.
  - Videos listed Add and `lib`.
  - `lib` showed Shows and top.mp4 with its thumbnail, and "Videos ▸ lib".
  - A click on top.mp4 played it.
- Not covered: the Music, Network, Recent and Playlists sections live (Playlists is the scene). Its menus (more, sort, view, search are inert). The slide animation. The light theme (next).

## R-002: light player against Figma (2026-10-14)
- `Player@light` is back in the visual cases. It passes against "Player - Light" 2425:13624 at 0.267 % (limit 0.5 %), no masks. The visual case shows:
  - The frameless light player (D-022), with bars at 75 % (`Theme.barOverlay`).
  - The library beside it on S01, with the 15 episode rows (list-view fixtures).
  - Watched rows in the darker gray, with their progress line.
- 56 visual cases pass. The dark visual cases are unchanged.
- Remaining differences in that visual case: the mock's dimmed previous / next / settings buttons, thumbnails, text edges.

## Second music frame (2026-10-14)
- New visual case `PlayerMusic@browser` against "Player - Music" 4778:25123: 0.243 % (limit 0.5 %). 57 visual cases pass.
  - The frame shows music playing, and the library open on "... ▸ Songs ▸ My Songs" with Add and 3 songs.

## Library beside the player: sort and search (2026-10-14)
- 57 visual cases pass. Clippy clean.
- Private kwin-mcp session with a seeded library:
  - The search icon opened the box with the keyboard in it. "top" listed top.mp4 with its thumbnail.
  - The sort icon opened 6 orders, with Title A-Z ticked.
- Found on the way: the box did not take the keyboard until the app focused it explicitly on open. Typed letters went to the player's shortcuts, and "m" muted.

## Accessibility, first pass (2026-10-14)
- Static audit: the agent looked at every QML file with more click handlers than accessible names, and added names and roles (see W-091).
- 57 visual cases pass unchanged, because focus rings show only with keyboard focus. 47 unit tests. Clippy clean.
- Isolated kwin-mcp session: Ctrl+P, then Tab 3 times, put the ring on "Interface" in the settings sidebar. Return opened Interface Settings.
- Not covered: a screen reader (no Assistive Technology Service Provider Interface (AT-SPI) client run).
- Also not covered: Tab order across the whole window, and the other places that got `KeyTarget`.

## Keyboard, second pass (2026-10-14)
- 57 visual cases pass. Clippy clean.
- Isolated kwin-mcp session:
  - The gear opened the playback panel. Shift+Tab put focus on the speed slider.
  - Right twice set mpv's speed to 1.1 and did not seek (position 4.37 s). The player's Right shortcut did not fire.
- Found on the way: window-level shortcuts took the arrow keys and Space before the focused control. `KeyTarget` now accepts the shortcut override for them.

## Correction: the perf harness under-counted drops (2026-10-14)
- mpv restarts `frame-drop-count` (and the other counters) each time a looping clip starts over. The harness read the counter once at the end.
  - So the first 5-minute runs of that day covered only the last pass of the 30 s clip. That entry is removed.
  - The "counter went from 1 to 0" was a loop restart.
  - Their "1 drop in 18 000" results were void.
- `tests/perf/run.sh` now polls the counters 4 times a second and adds them up across loops.
  - `VLC2_PERF_PLAYER=mpv` plays the same clips in plain mpv as a baseline.
  - `VLC2_PERF_OPTIONS` sets mpv options.
  - `VLC2_PERF_VLC=0` skips VLC.
- First corrected 5-minute numbers (2160p60, vaapi): AV1 0 dropped (2 at start), H.264 46 dropped.
- Plain mpv and VLC2 both dropped 0 in a 60 s HEVC run.
- N-001 is therefore not met for H.264 4K60 yet. At the maintainer's request, the rest of the runs wait for the end of S9.

## Keyboard, third pass: arrows in menus and lists (2026-10-14)
- 57 visual cases and 47 unit tests pass. Clippy clean.
- Isolated kwin-mcp session:
  - Tab to the app-menu button, and Return opened the menu. Before this change, icon buttons answered only Space, so Return did nothing.
  - Down ×4 went Open File(s), Open Folder, Open Network Stream, then skipped the 3 dimmed rows to Open Recent.
  - Down, Right opened the Profile submenu at its place. Down ×2 ringed Music.
  - In the library sidebar, Down, Down, Up went Home, Videos, Music, Videos.
  - In Settings > General, the Log details list opened. Down ×2 ringed Warnings, and Return stored `"Warnings"` in settings.toml.
- Found on the way: the thumbnail icons had a raw color instead of a token. The player scenes logged "Unable to assign [undefined] to QColor". Fixed in `tools/figma-icons.py`, see dc93df0.
- Not covered: walking lists longer than their view, because the app does not scroll the focused row into view. Left to close a submenu. A screen reader.

## Compact Home beside the player (2026-10-14, D-023)
- New visual case `PlayerBrowserHome` against the `sidebar` variant "home" 1106:5633: 0.273 % (limit 0.5 %). The rest is text edges and the thumbnails. 58 visual cases pass.
- `cargo test --workspace` passes. Clippy clean.
  - New: `frequent_playlists_and_artists_follow_plays`. A reversal of either ordering fails it.
  - The pause test now opens a second file after a pause. The test fails without the fix below.
- Private kwin-mcp session with a seeded library (a video in progress, a tagged song played twice, a playlist that holds the song):
  - Home listed jellyfish and a.mp4 with progress lines, "untangle - juxtopposed", 3 folders, Coolest Songs and juxtopposed, "3 items".
  - The artist row played the song.
  - The playlist row opened Playlists ▸ Coolest Songs.
- Found on the way: a file opened after the last one ended (or while paused) stayed paused at 0:00. An open of a file now clears the pause (`Command::Open`), as in VLC.
- Not covered: the agent did not click the heading chevrons live. The list jumps back to the top when the library changes (a play updates the history).

## Browser menus beside the player; clicks through menus (2026-10-14)
- 58 visual cases pass. The Library visual cases are unchanged after the folder menu moved to `library/FolderMenu`. Tests and clippy clean.
- Private kwin-mcp session, seeded library, in Videos ▸ lib:
  - "more" opened the folder menu (Add File, Edit Audio Tracks and Info dimmed).
  - Edit Subtitle Tracks opened Add Subtitles on lib.
  - "view" showed Grid View dimmed and List View ticked.
- Found on the way: a click on a menu row also reached the list row under it.
  - The click on Edit Subtitle Tracks opened the Shows folder beneath. Earlier, it played top.mp4.
  - Menu rows took only a passive grab, so the press went on down. Modal popups did not stop it.
  - Rows of menus and dropdown lists now take the press for themselves (`ReleaseWithinBounds`). The menu body swallows presses between rows.
  - After the fix, the same click left the list alone.
- Not covered: the same verification in the full library and the settings dropdowns (same components).

## Mini-player corners (2026-10-14, D-024)
- New visual case `LibraryList@right` against 970:3308 (list view, add button, mini-player bottom-right): 0.125 %.
  - Limit 0.5 %. Same masks as `LibraryList`, with the picture mask moved.
  - 59 visual cases pass. Tests and clippy clean.
- Private kwin-mcp session, with a video playing:
  - L showed the library with the mini-player bottom-right.
  - A drag of its picture to the left snapped it to the bottom-left corner and wrote `"library/mini-player/left" = true`.
  - A drag back snapped it right and wrote `false`.
  - The drag did not toggle playback.
- Not covered: a restart that reads the stored side back (read through the same `stored()` as grid / list). A drag while the queue is open.

## Fourteen more settings dropdowns (2026-10-14)
- Each list is the app's own, because Figma draws the lists closed. Each list starts from the value Figma shows.
- `settings/SettingsEffects.qml` maps the lists to mpv. One row can now set 2 or more options:
  - Position in the window sets `video-align-x` and `-y`.
  - The 2 subtitle-loading rows decide `sub-auto` together.
- Private KWin session with a settings file that holds a non-default value for each row. Over mpv's IPC socket, the player had:
  - `sub-scale` 1.25, `sub-outline-size` 5, `sub-shadow-offset` 4, `sub-back-color` #FF000000, `sub-align-y` top.
  - `slang` fr,fra,fre, `alang` ja,jpn, `sub-codepage` Windows-1252, `sub-auto` all.
  - `panscan` 1, `video-align-x` -1, `hwdec` no, `vd-lavc-skiploopfilter` all, `cache-secs` 120.
- The agent verified all option names against `mpv --list-options` (0.41).
- 59 visual cases pass (the closed dropdowns are unchanged).
- Not covered: the look of these subtitles on screen. Hardware decoding switched off mid-file.

## Mouse actions and auto-hide from the settings (2026-10-14)
- Private kwin-mcp session, defaults: 2 wheel notches up over the video raised mpv's volume. A long touchpad-style scroll took it from 100 to 200.
- Settings `scroll-wheel = "Seek"`, `single-click-on-the-video = "Nothing"` and `auto-hide-the-controls = "Always"`:
  - A scroll down sought back to 0, with the volume left at 100.
  - 2 clicks on the video left `pause` as it was.
  - The windowed player used the floating bars over the full-size picture and hid them after 3 s.
- A WheelHandler on the video item received no wheel events here. A MouseArea without buttons does (kept, with a comment). 59 visual cases pass. Clippy clean.
- Tests: `cargo test --workspace` passed 3 runs in a row. The suite failed twice in `vlc2-core` (queue test, 10 s wait) when run soon after a KWin session stopped. This failure is the known flake.
- Testing note: in the test compositor, a click on the title bar starts a window move that keeps the pointer. A scroll right after launch is lost. Wait for the window first.
- Not covered: a real mouse wheel's step size (5 % or 5 s per notch by design), horizontal scrolling, "Never" in fullscreen.

## Audio output device from the settings (2026-10-14)
- Private KWin session, settings file with `output-device = "HDA Intel PCH Digital Stereo (HDMI)"`:
  - mpv's `audio-device` became `pipewire/alsa_output.pci-0000_0a_00.0.hdmi-stereo` (the PipeWire entry).
  - mpv lists the same device under PipeWire and Pulse with one description, so the list keeps the first.
  - The Audio page showed the device in the row.
  - The open list showed System default, mpv's devices, and the tick on the stored device.
- The app sets the device again only when it differs from mpv's selected device, because a set makes mpv list the devices again.
- Not covered: a switch while a file with sound plays (the test clips are silent). A device that disappears.

## Speaker setup, video quality, quit at the end (2026-10-15)
- Settings file with speaker setup 5.1 and preferred video quality 720p: mpv had `audio-channels` 5.1 and `ytdl-format` `bestvideo[height<=?720]+bestaudio/best[height<=?720]`.
- `vlc2_core` now reports `eof-reached` as `PlayerEvent::Ended`. With keep-open, the last file stays on its last frame.
  - New test: `the_last_file_reports_its_end`. An end, then a seek back, clears the flag. A map to the wrong property fails the test.
  - The bridge exposes the flag as `ended`.
- Private KWin session with "When playback finishes" = Quit and the 10 s jellyfish clip: the app exited with status 0 after 11 s.
- 59 visual cases, tests and clippy pass.
- Not covered: Quit with 2 or more files queued. By mpv's design, `eof-reached` is set only on the last file. Also the video quality with a real stream (no network in tests).

## Window fitted to the video (2026-10-15)
- `vlc2_core` reports the picture's size as shown (mpv `dwidth` / `dheight`, `PlayerEvent::VideoSize`).
  - New test: `reports_the_size_of_the_picture` (320x240 lavfi source).
  - The bridge exposes `videoWidth` / `videoHeight` with their own change signal.
- Private kwin-mcp session, "Resize window to fit video" = When a video starts:
  - A 640x360 clip first gave a 660x455 window with the picture at exactly 640x360.
  - But the control bar was cramped (times over the seek bar), because the size bypassed the window's 960x660 minimum. The app now clamps the size to that minimum.
  - A 1600x900 clip gave a 1560x878 picture (90 % of the 1080 px screen height, aspect kept).
- Limit: Wayland does not let an app move its window. A window that grows from where it stands can run past the screen's edge. The 1600x900 clip showed this, because the window's top-left stayed put.
- 59 visual cases, tests and clippy pass.

## Fullscreen screen and hide delay (2026-10-15, D-025)
- Private kwin-mcp session: "Open fullscreen on" listed Current screen and Virtual-0 (Qt's screen names). With Virtual-0 selected, F went fullscreen on it.
- With "Auto-hide the controls" = Always:
  - "Hide after" at 1 s showed the bars 0.3 s after a pointer move, and had hidden them by 1.8 s.
  - At 10 s, the bars were still shown after 5 s.
- 59 visual cases, tests and clippy pass.
- Not covered: 2 screens (the test compositor has one output). The untouched 3 s delay (unchanged code path).

## Interface switches: title, fullscreen controls, window size (2026-10-15)
- Private kwin-mcp session with the stored size 1100x700 and "Show the file name in the title bar" off:
  - The window opened at 1100x700, with "VLC Media Player" as its title while long.mp4 played.
  - The agent widened the window to 1200 by its edge and closed it with its X. The app stored 1200 x 700, and the process exited.
- "Show controls in fullscreen" off: F went fullscreen without the bars, and pointer moves did not bring them back.
- Found on the way: the settings values have no array type. The app rejects a file that holds an array whole (kept as `settings.toml.bak`) and uses the defaults. So the app stores the size as 2 numbers.
- 59 visual cases, tests and clippy pass.

## A batch of Playback, Audio, Subtitles, Performance, Network and Controls rows (2026-10-15)
- Private KWin session, one non-default value per row. mpv had:
  - `aid` no, `shuffle` yes, `keep-open` always (stop after each item), `framedrop` no, `vd-lavc-threads` 4.
  - `sub-font` DejaVu Serif, `sub-color` #CCFFFFFF (80 % text opacity), `http-proxy` set.
  - `speed` 2.0 (slider at its end). The slider runs 0.25x to 2x, and Figma's thumb is 1x.
- The app sends the default speed once when playback starts. Later settings changes do not undo a speed picked in the player.
- kwin-mcp session with short skip "30 s" and reversed scrolling: Right moved from 3.8 s to 34 s. A scroll up lowered the volume.
- Found on the way: Main.qml already wires "Volume step" and "Hide after" to the player.
  - A second binding for the hide delay, which the agent had added in PlayerView, was dead (Main's binding wins). The agent removed it.
  - D-025 now says where the hide delay is wired.
- 59 visual cases, tests and clippy pass.

## Audio effects (2026-10-15)
- `vlc2_core::audio_filters` now takes `AudioEffects`: normalise, night mode, compressor, stereo widening, karaoke, chorus, pitch in semitones, two-pass equalizer.
- New tests:
  - `audio_effects_join_the_chain_in_order`: order of the chain, two-pass doubles the bands, pitch +/-12 = scale 2 / 0.5.
  - `mpv_accepts_the_full_effects_chain`: a sine plays through every effect at once. A chain with an unknown filter fails it.
- Night mode uses a strong `acompressor`, because this FFmpeg has no `dynaudnorm`.
- Private KWin session with karaoke, stereo widening and pitch +3: mpv's `af` was a lavfi graph `pan=stereo|c0=c0-c1|c1=c1-c0,stereowiden` and `rubberband=pitch-scale=1.1892`.
- 59 visual cases, tests and clippy pass.
- Not covered: listening to the result (the tests are silent), spatial audio.

## Library rows: hidden files, opening folders (2026-10-15)
- `Library::scan` takes `hidden`. New test: `hidden_files_and_folders_are_indexed_only_on_request`.
  - The scan leaves out a dot file, a file in a dot folder and a dot file in a normal folder.
  - The scan includes them on request, and forgets them again when the setting is turned off.
- The default follows Figma's switch (off), so scans no longer index hidden files.
- Private KWin session: `--add-folder` on a folder with `open/a.mp4`, `.secret/b.mp4` and `.c.mp4` indexed only `open/a.mp4`.
- With "When opening a folder" = Only this folder, mpv had `directory-mode` ignore.
- Pause when the window is minimized is not built. On Wayland, the app gets no notice when its window is minimized.
- 59 visual cases, corpus, tests and clippy pass.

## Blur under menus (2026-10-15)
- `OptionMenu` draws Figma's "bg blur + shadow" with `Backdrop` over the window's content. The content is the views. Popups live in the overlay, outside it.
- Found on the way: in a popup, the backdrop drew nothing.
  - Its hidden capture item had no size of its own, and a popup's background starts at 0x0. So the capture stayed empty.
  - The panels never showed the fault, because the app creates them at their size.
  - The capture item now takes the backdrop's size.
- Private kwin-mcp session: the player menu over a test picture showed only smooth color under it. Before the fix, the picture's edges showed sharp through the menu's translucent fill.
- 59 visual cases (including the panels' backdrops) pass. Tests and clippy clean.

## Snapshots at the video's size (2026-10-15)
- mpv's `screenshot-to-file` fails under VA-API through the render API, also with `screenshot-sw` (verified over IPC).
- `vlc2_core::frame(url, seconds, target)` decodes the frame in software in a private mpv (the thumbnail code, generalized).
  - New test: `frame_is_full_size_and_taken_where_asked`.
  - The test covers a 640x360 PNG, a different picture for a different time, a JPEG for `.JPG`, and no scratch files left.
- Private kwin-mcp session: Shift+S on the 1080p jellyfish clip in a 1280x720 window wrote a 1920x1080 PNG.
  - The PNG shows the frame on screen and went to the snapshot folder.
- 59 visual cases, tests and clippy pass.
- Not covered: the full-size snapshot has no subtitles (the window grab has them). A stream falls back to the grab by design.

## Add Subtitles: the pills' lists (2026-10-15)
- Figma's `target` (1959:5325) and `origin` (1963:5465) lists open over their pill, with the current value on it.
  - Size: 209 px wide, rows of 48 px, inset 2, radius 6.
  - `OptionList` / `OptionMenu` now take an inset and a radius. The menus keep 4 and 10, and their visual cases are unchanged.
- Private kwin-mcp session with a seeded library:
  - "Add Subtitle Tracks" on top.mp4 opened the dialog on To This File.
  - Its pill showed To This File ticked on the pill, To This Folder, and To This Playlist dimmed.
  - To This Folder switched the dialog to the folder and listed top.mp4.
  - The origin pill showed From Computer ticked, and From OpenSubtitles and From Link dimmed.
- The folder visual case stays out of the visual run: 0.510 % (limit 0.5 %). The cause is antialiasing at the top of the 30 file names (identical at 4x zoom).
- 59 visual cases, tests and clippy pass.

## Focused controls scroll into view (2026-10-15)
- Each window calls `Reveal.reveal(activeFocusItem)` when focus moves. The nearest Flickable or list scrolls, so the control shows with 8 px around it.
- A first try put this call in `KeyTarget` only. That try missed the switches, sliders and buttons, which take focus themselves.
- Private kwin-mcp session, Interface Settings:
  - Shift+Tab from the sidebar went to the last rows ("Popup duration", "Show the playlist as a tree"). The page scrolled down to them.
  - 14 more Shift+Tab presses reached "Browse" on the skin row, and the page scrolled back up.
- 59 visual cases and clippy pass. In the full test run, the known core flake right after a kwin-mcp session failed once and passed when run again.
- Not covered: Home shelf headings by keyboard on a filled library (built, not run).

## More settings reach mpv (2026-10-15)
- Private kwin-mcp session with a settings.toml that sets the new rows. The session played a generated MKV with 2 audio and 2 subtitle tracks. Over mpv's IPC socket:
  - `vid` no (and back to auto), `ordered-chapters` no, `audio-spdif` ac3,eac3,dts,dts-hd,truehd, `replaygain-preamp` 4.5, `tls-verify` no.
  - `log-file` set to vlc2.log next to settings.toml. mpv wrote the file.
  - `osd-level` 3, plus `osc` no and `sub-gray` yes from the command-line options row.
  - Audio and subtitle track 2 selected, and selected again after a second load of the file.
  - `video-unscaled` was yes with "Scale video to the window" off. The 640x360 picture showed at its own size, with subtitle 2 on screen.
- 59 visual cases pass.

## Settings that change the app's behavior (2026-10-16)
- New unit test: `numbered_snapshots_follow_the_highest_number`.
  - The test ignores other prefixes, extensions and non-numbers. The app does not hand out a number twice. A missing folder starts at 00001.
  - Seeded bugs made the test fail: `last` instead of `last + 1`, and ignoring the last number handed out.
- Private kwin-mcp session, settings.toml with the new rows, opening tracks.mkv and small.mp4. Over mpv's IPC socket:
  - The first file was paused at 0 s.
  - The volume was 130. The box says 200 %, and mpv's maximum is 130 until that row is set.
  - The queue held 2 entries.
- 3 quick Shift+S presses wrote shot-00001.png to shot-00003.png. A first try without the remembered number wrote one file 3 times, because the app writes the frame after it selects the name.
- With "never remember" set to "Secret, TRACKS", the library database got no row for tracks.mkv. small.mp4, played next, got one with its progress.
- In fullscreen, the bars showed at 30 % opacity.
- 59 visual cases, the workspace tests and clippy pass.
- Not covered: "Add to the playlist instead of replacing it" was not run in the GUI. The code path is the same `enqueue` that the queue already uses.

## Recording (2026-10-16)
- New core test: `a_span_is_copied_with_every_stream`.
  - The source is a 10 s file with a keyframe every 0.4 s.
  - The test cuts it from 2 s to 5 s (3.6 s with packet padding), with video and audio.
  - A stop before the start gives the span between. A missing source fails and leaves no file.
  - A seeded bug (no `-t`, so the copy runs to the end) made it fail.
- `every_shortcut_can_be_read_and_rebound` now counts 28 actions. `shortcuts_default_to_figma…` verifies Shift+R.
- Found on the way: mpv's `stream-record` on an MKV source logged invalid, non-increasing timestamps.
  - Its file was 1.7 s for about 10 s of playback.
  - A `dump-cache` copy of a range came out 20 s long.
  - These faults led to D-026.
- Private kwin-mcp session with a generated 60 s MKV: Shift+R at about 8.5 s, and Shift+R again about 13 s later.
  - The file in the recordings folder holds video and audio, 13.6 s long.
  - Its first frame shows 00:00:08 (the keyframe before the start).
- Earlier run: with recording on, the Record row of the player menu showed the active (accent) record icon and "Shift + R". A click on it stopped the recording.
- When the file ended during a recording, the recording stopped with it.
- 59 visual cases, workspace tests and clippy pass.
- Not covered: recording a network stream (no stream in the private KWin session).

## Folder card menu, Go to Source, Export Playlist (2026-10-16)
- New tests:
  - `m3u_lists_length_title_and_path` (library). A seeded bug (lengths cut, not rounded) made it fail.
  - `file_urls_become_paths` (app). A seeded bug (`%XX` not decoded) made it fail.
- Found on the way: `file://` URLs from QML dialogs reached Rust with `%20` and other escapes left in.
  - So a library folder with a space in its name, picked in the folder dialog, would be stored under a path that does not exist.
  - `paths::local_path` now decodes them for adding folders, adding subtitle files and exporting.
- Private kwin-mcp session with a library folder "My Media" (with "Sub Folder") and a playlist "Road Trip":
  - A right-click on the folder card opened Figma's folder menu. Edit Subtitle Tracks opened Add Subtitles on ".../t5 / My Media".
  - Export Playlist on the playlist card opened a save dialog in the (isolated) Music folder. Typing "Road Trip" wrote "Road Trip.m3u8" with both entries.
  - Inside the playlist, Go to Source on tracks.mkv opened Videos › My Media › Sub Folder. A first try stayed in Playlists. `activate` now leaves the Playlists section too.
- 59 visual cases, workspace tests and clippy pass. The known core flake failed once right after the kwin-mcp session and passed when run again.

## Network section (2026-10-16)
- New library test: `playlists_of_urls_are_streams`.
  - A playlist of URLs (https, rtsp, udp) is a stream playlist. A mixed or an empty playlist is not.
  - `latest_streams` lists stream playlists newest first and honors its limit.
  - A seeded bug (an empty playlist counted as streams) made it fail.
- New visual case `PlayerBrowserNetwork` against the `sidebar` variant "network" 858:5294: 0.254 % (limit 0.5 %).
  - With the playlist icon in place of the streaming icon, the result is 0.390 % (max ΔE00 31.5), still under the limit.
  - So the visual case guards the layout, not the icon.
- Private kwin-mcp session, library with "Road Trip" (local files) and the URL playlists "Podcasts" and "Radio":
  - Network showed Podcasts and Radio with the streaming icon ("2 items").
  - "+" opened Open Network Stream.
  - Playlists showed only Road Trip.
  - Network › Radio listed live.aac and other.mp3.
- 60 visual cases, workspace tests and clippy pass.
- Not covered: the agent did not look at the Latest Streams shelf beside the player in the GUI.

## Player panels: audio filters, stereo mode, HDR (2026-10-16)
- Core test `audio_effects_join_the_chain_in_order` extended: each stereo mode's `pan` filter, placed first in the chain. A seeded bug (pan placed last) made it fail. `mpv_accepts_the_full_effects_chain` now runs with Mono too.
- Private kwin-mcp session playing a 60 s MKV, mpv's IPC socket:
  - Audio panel: Stereo mode Reverse put `pan=stereo|c0=c1|c1=c0` in `af` and stored "Reverse".
  - Stereo Widener on, and pitch at three quarters (6.0 semitones, the caption followed), gave `…stereowiden,rubberband=pitch-scale=1.4142`. The app stored both as the rows of the settings window.
  - Equalizer "Classical" added its 4 bands and stored the preset and the band levels.
  - Video panel: HDR Off set `target-colorspace-hint` to no. mpv also accepts auto and yes.
- Found on the way: a scroll of the audio panel past its end dropped mpv's volume from 100 to 25. The wheel fell through to the video. After `OverVideo`, the same scroll left the volume at 100.
- Not a bug: some kwin-mcp screenshots swap red and blue. The orange accent then shows as #1879D3, and the colors of the test picture flip between frames.
- 60 visual cases, workspace tests and clippy pass.

## Subtitle colors (2026-10-16)
- Private kwin-mcp session, settings.toml with text #FF0000 at 50 %, outline #00FF00, background Translucent in #0000FF.
  - Over IPC: `sub-color` #7FFF0000, `sub-outline-color` #FF00FF00, `sub-back-color` #7F0000FF, `sub-border-style` background-box.
  - The subtitle on screen showed these colors.
- The color fields of the subtitle panel showed the stored values with matching swatches.
  - A tap on Text Color opened the color dialog on #FF0000. #ffff00 + OK stored "#FFFF00" and set `sub-color` #7FFFFF00 (opacity kept).
  - The background opacity caption read "50 %", right-aligned with the other captions.
  - A drag of that slider to 0 stored background "None". mpv switched back to outline-and-shadow with the shadow color.
- In the settings window, the color wells showed the stored colors. The outline color well opened the dialog on #00FF00, titled "Outline color".
- 60 visual cases pass, and the settings frames with color wells are unchanged. Workspace tests pass (the known core flake once, then passing). Clippy passes.

## The flaky queue test (2026-10-16)
- `queue_lists_jumps_moves_and_removes` failed now and then right after kwin-mcp sessions. Under full CPU load, it failed 1 in 10.
  - A log of every event showed that the jump to entry 3 never happened.
  - The jump arrived while mpv was still starting the first file, and mpv drops a jump made then.
  - `playlist-play-index` instead of a set of `playlist-pos` failed the same way (4 in 20).
  - People cannot jump that fast after they open a file, so the player is unchanged.
  - The test now waits for the first file to load before the jump: 0 failures in 25 runs under full load.
- In one workspace run, about 50 busy processes from the agent's load loops were still running. `the_last_file_reports_its_end` timed out once in that run.
- With one busy process per CPU, `the_last_file_reports_its_end` and the queue test passed 10 out of 10 each. Idle runs pass.

## Four more settings dropdowns (2026-10-16)
- Private kwin-mcp session with the 4 rows set in settings.toml. Over IPC: `audio-resample-filter-size` 32, `deband` yes with 2 passes, `video-sync` display-resample, `index` recreate. The file played.
- In the settings window, Video post-processing showed Medium and its list (Off, Low, Medium ticked, High). Off set `deband` to no.
- 60 visual cases and the workspace tests pass.

## Crop (2026-10-17)
- New core tests:
  - `crop_keeps_the_centre_at_the_shown_aspect`: 1080p to 2.35:1 and 4:3, already 16:9, and an anamorphic 720x576 DVD frame to 4:3.
  - `crop_follows_the_next_file_and_comes_off`: in mpv, 640x360 cropped to 4:3 shows 480x360. A 320x180 file opened next shows 240x180. No crop shows 320x180 again.
  - A seeded bug (no recrop when the picture changes) made the second test fail.
- Private kwin-mcp session, settings.toml with crop 2.35:1:
  - The 640x360 file came up as 640x272 (`video-crop` 640x272), letterboxed.
  - Video panel Crop 4:3 gave 480x360. "Default" went back to 640x272.
- 60 visual cases, workspace tests and clippy pass.

## Subtitle speed and size values (2026-10-17)
- Private kwin-mcp session:
  - The speed slider of the subtitle panel started in the middle at "1.000 fps".
  - Three quarters set `sub-speed` 1.42, and the field read "1.420 fps".
  - Size Values, then Pixels, set `sub-scale-by-window` to no, and the subtitle grew in the small window.
- With the settings row "Size values" on Pixels in settings.toml, mpv started with `sub-scale-by-window` no.
- 60 visual cases and workspace tests pass.

## Audio tracks (2026-10-17)
- Library:
  - Attachments are a kind (subtitle or audio). Migration v8 adds `audio_tracks`.
  - The migration test attaches both kinds from every older version.
  - `attached_files_are_replaced_as_a_set_per_kind` keeps the kinds apart and verifies which files each kind accepts. `.ac3`, `.dts`, `.eac3` now count as audio.
- Core: `an_audio_file_joins_the_tracks_once`. The same file added twice is listed once. A seeded bug without that guard failed it.
- Private kwin-mcp session, library folder with movie.mp4 and movie.French.mka:
  - The "Add Audio Tracks" item of the file menu opened the dialog titled "Add Audio Tracks". The dialog listed movie.French.mka with the audio icon.
  - After a tick and Save, the app stored the file in `audio_tracks`.
  - movie.mp4 then listed 3 tracks. The third was the French file (external), and the movie's own audio stayed selected.
- 60 visual cases pass (AddSubtitles visual cases unchanged). Workspace tests and clippy pass.

## Settings tooltips (2026-10-17)
- Every row with an info icon has a text, and every text belongs to such a row (149, verified by script against SettingsData.js).
- Private kwin-mcp session:
  - The pointer rested on the icon after "Save a log". A wrapped box under the icon showed "Write what the player does to a log file, to help find problems."
  - "Load subtitles from these folders" = "subs, Subtitles; /tmp/extra" gave `sub-file-paths` subs:Subtitles:/tmp/extra.
- Found on the way: `UiText` has `wrap`, not `wrapMode`. The wrong name stopped the whole window from loading. Only QT_FORCE_STDERR_LOGGING=1 showed the error.
- 60 visual cases (tooltips hidden) and workspace tests pass.

## Properties & Metadata (2026-10-17)
- New tests:
  - Core `video_and_sound_are_described`, on an MKV made with ffmpeg: container mkv, 4 s, H.264 320x240 at 25 fps, AAC stereo 48 kHz tagged French.
  - A missing file gives nothing. A seeded bug with width and height swapped failed the test.
  - Library: `media_item` in `resume_position_round_trip`.
- Private kwin-mcp session: the "Properties & Metadata" item of the file menu on tracks.mkv showed "Reading the file…" briefly. Then the dialog showed, with scrolling inside it:
  - File (tracks.mkv, its folder, 2.3 MB, modified).
  - Media (0:20, MKV, never played).
  - Video (H264 · 640 × 360 · 25 fps).
  - Audio 1 and 2 (AAC · mono · 44.1 kHz).
  - Subtitles 1 and 2 (SUBRIP).
- 60 visual cases, workspace tests and clippy pass.

## Performance pass, first changes (2026-10-17)
- Baseline, 120 s of 2160p60 H.264 in the private KWin session (VA-API):
  - VLC2 dropped 2 frames, 14 % CPU, first frame 0.96 s.
  - Plain mpv (`VLC2_PERF_PLAYER=mpv`) dropped 0, 7 % CPU, 0.61 s.
- The video item now calls `mpv_render_context_report_swap` on every `frameSwapped`, so mpv times frames to what the screen shows. Result: 120 s, 0 dropped, 0 delayed, 15 % CPU.
- mpv reports the position every frame. The core now passes about 20 a second while playing (`Position`). Result: 13 % CPU.
  - Seeks, and changes while paused, always pass.
  - Test: `the_position_is_thinned_while_playing_only`. A seeded bug that ignores pause fails it.
- Per thread over 20 s of 4K60 (from /proc): Qt GUI thread 4.1 %, Qt render thread 3.5 %, mpv's threads under 0.5 % each.
- 60 visual cases, workspace tests and clippy pass. Next: 5-minute runs of the 4 4K60 codecs side by side with VLC.

## Hover, tooltips, one-click folders, Breeze errors (2026-10-18, D-030)
- The maintainer's first run on his desktop printed 10 `org/kde/breeze/impl/ButtonBackground.qml:19: TypeError`.
  - The agent reproduced it in a private KWin session with his `kdeglobals` and `QT_QPA_PLATFORMTHEME=kde`.
  - Qt's color picker took the Breeze style (broken icons, "Can…" cut off).
  - With `QT_QUICK_CONTROLS_STYLE=Basic` set at start, the same dialog draws plain, with OK / Cancel whole.
- Private kwin-mcp session with a nested test library:
  - One click on a folder card opened it.
  - A double-click on "Movies" opened Movies, not the "Nested" folder that then sat under the pointer.
  - A file card showed the play button on hover and played on one click.
  - The hovered sort button showed "Sort" below it.
  - In the player, "Playback settings" appeared above its button at the bottom edge of the window.
  - The log had no QML warnings.
- 60 visual cases pass (rest states unchanged). Clippy clean.
- `cargo test --workspace` passes, with `the_kde_factor_scales_animations` and `missing_or_odd_factors_keep_the_normal_speed`. A read of every group instead of `[KDE]` fails both.
- Not covered: the agent did not look at the hover colors of the light theme. Screen readers.

## Slice S9: 5-minute runs with VLC's CPU (2026-10-18)
- VLC 3 now draws through Xwayland in the harness, because the private KWin session has no window module VLC can use. The harness measures its CPU over the same span.
- 2160p60, 300 s each, hardware decoding:
  - HEVC 0 dropped / 0 delayed, VP9 0 / 0, real HEVC footage 0 / 0.
  - AV1 15 dropped, H.264 82 dropped.
  - The AV1 and H.264 runs overlapped the agent's GUI tests in another private KWin session (a second video on the same GPU). Run them again on a quiet machine before judging.
- CPU (share of one core): VLC2 11-18 % on 4K60, 7 % on 1080p30. VLC 3-5 % and 2-3 %.
  - Qt's scene-graph timing (`qt.scenegraph.time.renderloop`) gives polish, sync and render under 1 ms per frame.
  - The rest of each frame is the swap that waits for vsync, so the extra CPU is not in the QML scene.
  - VLC's AV1 runs used 150-200 % CPU (software decoding).
- 1080p120 cannot be judged here. KWin's virtual output runs at 60 Hz (no refresh option in kwin 6.8), so both players show only every second frame.
  - VLC2 counted ~17 900 of ~36 000 frames dropped. VLC "lost" similar shares.
  - 1080p120, GPU load and the 120 Hz verification need the maintainer's real screen.
- VLC's "frames displayed" counter restarts on each loop, so its totals are not comparable. Only its CPU is comparable.

## Polish, second pass: menus, panels, rows, settings controls (2026-10-18, D-030)
- Private kwin-mcp session:
  - The subtitle panel was half visible 50 ms after the click, and whole by 600 ms.
  - A hovered track row got its backing.
  - A click on Audio slid the underline (mid-way at 60 ms, settled by 500 ms).
  - In the settings scene, the hovered "Pixels" segment went from #191919 to #222222, and the "Font size" dropdown did the same. With the pointer away, both were back at #191919.
  - No QML warnings in the log.
- 60 visual cases pass. Every animation runs in 0 ms for screenshots, so rest states are unchanged.
- Not covered: the light theme, the onboarding and dialog windows. Their buttons use IconButton / TextButton, so they inherit the states.
- Third pass:
  - A hover on the seek bar showed "00:00:04" in a bubble above the pointer.
  - Rows of the library beside the player got their backing on hover.
  - After a click on "Toggle sidebar", its tooltip stayed away. Before the fix, it appeared once the button was released.
  - Shelf headings lift and nudge their chevron. Breadcrumbs lift.
  - 60 visual cases pass. Log clean.

## Quick wins, first batch (2026-10-18, AUDIT_DIMMED.md)
- Private kwin-mcp session with `tracks.mkv`:
  - "tracks.mkv" showed at the top left as the video started.
  - `v` showed "Subtitles: Japanese", and Up showed "Volume 105 %".
  - The text was in Inter after mpv got the bundled fonts (`osd-fonts-dir`). Log clean.
- New QML unit tests (`tests/qml/run.sh`, Qt 6's qmltestrunner, offscreen): 7 pass.
  - They cover ratio parsing and joining, the dropdown lists with custom ratios, the clock format, and the double-click guard.
  - Seeded bugs (no de-duplication in `withRatios`, a guard that always allows) fail 2 of them.
- `cargo test --workspace` and clippy clean. 60 visual cases pass.
- Not covered: the time-shift buffer with a live stream. Monitor pixel aspect on a non-square-pixel screen.

## Quick wins, second batch (2026-10-18)
- Private kwin-mcp session, snapshots into a scratch folder:
  - Shift+S wrote `vlc2-00001.png` at the video's size. The app showed "Snapshot saved" and the picture in the top-right corner, gone by 3.2 s.
  - With "Same as window", the app wrote `vlc2-00002.png` at 1260x625 (the video area) through the restored `grabSnapshot`.
  - Before, that path threw, because db78eed had deleted the function. Log clean.
- Unit tests:
  - `the_field_text_is_the_niceness_within_0_to_19` and `anything_else_is_normal_priority`. A level below 0 fails the first.
  - The loudness target joins `audio_filters_chain_normalisation_and_the_changed_bands` (`loudnorm=I=-16`). Out-of-range targets, and a target without normalization, add nothing.
  - `the_mixer_shows_the_app_as_vlc`.
- `cargo test --workspace`, clippy, 7 QML tests and 60 visual cases pass.
- Not covered: whether KWin raises the window or only flashes the task. The media role as PipeWire sees it.

## Quick wins, third batch and continuation audit (2026-10-18, D-031)
- The agent continued the inherited uncommitted batch (About, folder/playlist information and queue sorting) and kept its changes.
  - The agent found and fixed 2 missing connections: mini-player sorting, and folder Info in the library beside the player.
  - Both queues now share `QueueSortMenu`.
  - File properties, About, folder Info and playlist Properties share `InfoDialog`.
  - The app renders metadata as plain text.
- These gates pass: `cargo build --workspace --locked`, `cargo test --workspace --locked` (72 tests), `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `tests/qml/run.sh` (13 tests including setup/cleanup), and `git diff --check`.
- New coverage:
  - Root-folder counts. The root itself is excluded. Unindexed history and an empty folder argument are excluded.
  - Recursive counts, natural queue ordering, stable equal keys.
  - Unknown durations, duplicate paths and move replay.
- `tests/visual/run.sh`: all 60 Figma comparisons pass, including QueuePanel at 0.259 %.
  - The derived information sheets have no Figma reference. The agent reviewed their screenshots separately.
  - The later `UiText.textFormat` alias keeps the existing default. Only the new sheets opt into plain text.
- Real app in a private KWin session with `tools/headless.sh`, isolated XDG directories and a temporary QML harness (`/tmp/vlc2-continuation-check`):
  - 3 local videos named Ep 10 / Ep 2 / Ep 1 sorted naturally in the full queue.
  - The sort signal of the mini-player opened its menu and sorted descending.
  - In both cases, the file that was already playing stayed selected.
  - Shift+F1 opened About with app 0.1.0 and the runtime mpv / FFmpeg / Qt versions.
  - Folder menu Info worked in both library views and showed 3 videos.
  - Playlist Properties showed 2 entries in saved order.
  - After the shared-dialog refactor, the existing file Properties action still opened its sheet with the filename and the probed Video stream.
  - Harness actions invoked the actual menu signals and action handlers, not coordinate clicks.
  - Log: `/tmp/vlc2-continuation-app.log`. Captures: `tests/visual/out/continuation-{about,folder-info,playlist-info}.png` (ignored artifacts).
- Formatting: `cargo fmt --all -- --check` reports existing drift in files that include the untouched motion.rs, paths.rs, clip.rs and probe.rs. The agent formatted the new folder-summary code and left unrelated formatting out of this batch.
- Tooling:
  - The expected codebase-memory MCP tools were unavailable.
  - The first build of the available graph timed out after 300 s, so the agent verified architecture and impact directly in source.
  - KWin-MCP startup also timed out before it launched the app. The agent stopped its stalled private startup. The working headless harness of the repository supplied the GUI evidence above.
- Still open: physical mouse interaction with the new menu rows, screen-reader behavior, long/remote playlists and the light-theme review.
- This batch does not accept S9 or N-001. These items remain: new quiet performance runs, GPU load, visible overlays, the real 120 Hz screen, pending demos and the maintainer's one-week trial.

## Keyboard seek bars and volume (2026-10-18, W-091)
- Focused seek bars (the player's, the music waveform and the mini-player's) move by the short skip on Left and Right. Up and Down stay the volume shortcuts.
- The volume meter moves by the volume step on all 4 arrows. The meter starts from the real level, while the wedge draws empty for mute.
- QML tests: `tests/qml/run.sh`, 16 passed, including `SliderKeys::test_steps_and_stays_inside`. A step past either end stays on the end. A zero step stays put.
- Visual: `tests/visual/run.sh Player`. The 11 player and mini-player scenes pass. Rest pixels are unchanged. The focus ring shows only after Tab.
- Private kwin-mcp session, isolated home, `jellyfish_1080_h264.mp4`, mpv IPC:
  - Right with nothing focused sought from 1.00 s to 9.98 s and left the volume at 100.
  - The agent did not complete a Tab to the meter. The private compositor has no virtual-keyboard protocol for `wtype`, and the agent left the walk of the tab order one key at a time.
  - The meter uses the same `KeyTarget` path as the other sliders.
- Not covered: a screen reader. The agent did not drive the focused meter and seek bar key by key.

## Diagnostics: minor warnings and log format (2026-10-18)
- "Show minor warnings" off, which is how Figma draws the switch, sets mpv `msg-level` to `all=error`. On sets `all=warn`. Untouched, the player still starts at `all=warn` until the app applies the settings.
- "Log format" opens with Plain text and JSON.
  - Plain text stays mpv's `log-file`.
  - JSON appends one object per line (`prefix`, `level`, `text`). JSON clears mpv's log file, so the 2 formats do not both write.
  - Saving a log must still be on.
- `cargo test -p vlc2-core --lib a_json_log`: the line is one JSON object. A private player at `all=info` wrote a line while a tone played. Clippy is clean for `vlc2-core` and `vlc2-app`.
- Not covered: the agent did not open the settings window itself. The info tips in `SettingsHelp.js` still say these rows are not available. The row shows the new sentence instead.

## Add Subtitles: From Link and To This Playlist (2026-10-18)
- "To This Playlist" is available when the file is in a playlist, or when the dialog opened from a playlist's menu.
  - The option lists the local videos of that playlist.
  - Each video gets the matching subtitle or audio file in the chosen folder. "To This Folder" pairs files the same way.
  - "To This File" and "To This Folder" stay available after a switch.
- "From Link ..." asks for an http or https address. The app downloads it with curl (30 s, 20 MB) into the cache, then attaches it.
  - A single file always receives it.
  - A folder or playlist receives it only where the name matches, and keeps subtitles that were already attached.
  - The same dialog reports anything else: a `file://` link, a video URL, a failed download, no name match. The address stays, so the user can try it again.
- Tests:
  - `playlists_keep_their_entries_in_order` now also verifies the newest playlist that contains a file.
  - `a_subtitle_link_must_be_http_and_a_subtitle_name` rejects `file://`, a video URL and a link with no file name.
  - `a_subtitle_link_is_saved_in_the_cache` serves `Episode.srt` on a local port and verifies the saved bytes.
  - Clippy is clean for `vlc2-app` and `vlc2-library`.
- Not covered: the agent did not open the dialog in a session. OpenSubtitles stays dimmed.

## Start in compact mode (2026-10-18)
- With the switch off, the window keeps the remembered size, or 1280×720 when no size is remembered.
- With the switch on, the app sets the window once to 960×660 after it opens. 960×660 is its minimum, where the control bar still fits.
  - A drag to a larger size stays until the next launch.
  - "Resize window to fit video" can still grow the window when a video starts.
- QML tests: `WindowSize::test_compact_opens_at_the_minimum` and `test_otherwise_the_remembered_size_stays`. A compact flag that returned the remembered size would fail the first. `tests/qml/run.sh`: 20 passed.
- Not covered: the agent did not open the window with the switch on. The info text in `SettingsHelp.js` still says the row is not available. The row shows the new sentence.

## `Use the media library` (2026-10-18)
- The switch is on until the user turns it off, as Figma draws it.
- Off:
  - Home is left out of the library sidebar and the library beside the player. Add stays.
  - The app does not open on Home.
  - Add Folder, Resync and `add_folder` do not scan.
  - Playlists and Network can still be added.
- On again: the app scans the folders already in the index. What was indexed before stays.
- QML tests: `LibrarySections::test_home_stays_while_the_library_is_on` and `test_home_hides_when_the_library_is_off`. A hidden Add would fail the second. `tests/qml/run.sh`: 24 passed. Clippy is clean for `vlc2-app`.
- Not covered: the agent did not flip the switch in a running window. The info text in `SettingsHelp.js` still says the row is not available. The row shows the new sentence.

## Add File (2026-10-18)
- Add File in the folder menu, in the library and beside the player, opens a file dialog.
  - The app indexes each chosen media file under the root `vlc2:files`. The root shows as Files in Videos or Music when it holds that kind.
  - A file already in a scanned folder stays there. The app ignores a file that is not media.
  - A rescan of a folder does not remove files that live outside it. The app does not scan the loose root itself as a directory.
  - With the library off, Add File dims with Add Folder.
- `a_loose_file_keeps_out_of_scanned_folders`:
  - A file inside the scanned tree stays in that folder.
  - `song.mp3` outside it is the only entry under Files.
  - `notes.txt` is refused.
  - A later scan of the tree still leaves the song.
- `LibrarySections::test_the_loose_root_is_called_files`. Clippy is clean for `vlc2-library` and `vlc2-app`. QML tests: 25 passed.
- Not covered: the agent did not open the file dialog.

## Browser Grid View (2026-10-18)
- Figma draws only the list beside the player. Grid View places the library's cards in 2 columns of 160 px, 17 px apart, in that 337 px list.
  - Home headings stay full width above their cards and still open the section.
  - List View remains the default.
  - The app keeps the selection (`library/browser/grid`), and the icon of the view button follows it.
  - Artists use the artist icon and open on one click, like folders.
- `BrowserGrid` tests: rows without headings are one group and keep their indexes. A heading starts a group. `tests/qml/run.sh`: 29 passed.
- `tests/visual/run.sh PlayerBrowser`: the list scenes still pass (PlayerBrowser 0.151 %, Home 0.271 %, Network 0.254 %).
- Not covered: the agent did not look at the grid in a session, or in the light theme.


## Stereo Mode Test and slider verification (2026-10-19, D-032 / W-027 / W-091)
- The agent continued from clean commit `72ee813`, whose next action was Stereo Mode Test.
  - The earlier work was already committed: keyboard, link/playlist subtitles, diagnostics, compact startup, library switch, Add File and the grid beside the player.
  - The agent reimplemented none of that work.
- The Test button of the audio panel now starts a separate audio-only libmpv worker after queued output/filter changes.
  - The worker uses the configured driver/device, speaker layout, filters, volume limit, volume and mute.
  - The main file, queue, pause and position stay intact.
  - The button disables during playback, and repeated requests do not overlap.
  - Output failures return through the bridge to the existing on-screen message path.
  - No dependency or generated asset was added.
- Core regression tests, all 3 pass:
  - `the_tones_follow_the_selected_stereo_mode` captures actual raw stereo PCM. It verifies left-then-right samples in Stereo, swapped channels in Reverse, equal channels in Mono and silence while muted.
  - `testing_keeps_the_queue_pause_and_position_and_does_not_block_commands` verifies state preservation, concurrent control commands and overlap rejection.
  - `an_unavailable_output_reports_failure` exercises an unavailable audio driver.
- A temporary QML harness loaded the real app, isolated its XDG directories and ran through `tools/headless.sh` with `VLC2_AO=null`.
  - Return on the focused Test button started the worker and disabled the button. One successful completion restored the button.
  - A repeated request produced no extra test.
  - The paused file and position stayed unchanged.
  - Screenshot: `tests/visual/out/speaker-test-panel.png`. Log: `/tmp/vlc2-stereo-check.log`. Temporary harness: `/tmp/vlc2-stereo-check/`.
- During the W-091 verification, a pointer move over the paused seek bar reproduced an unintended seek. `MouseArea.onPositionChanged` fired during hover.
  - A `pressed` requirement there fixes it and keeps the time bubble.
  - In the final run, hover left the position at 3 s.
  - Right on the focused bar sought to 5 s with a configured 2 s short skip.
  - Right on the focused volume meter changed the real level from 100 to 105, while mute stayed on and the position stayed at 5 s.
  - The focused-slider verification gap of the earlier implementation is closed for these cases.
- On open, the settings panel briefly supplied an empty kind before its binding settled, and the log showed undefined panel fields.
  - Its model now falls back to the video defaults during that transition.
  - The final app log has no QML binding/type warnings. The host portal registration warning of the private KWin session and the CUDA lookup remain.
- Gates: workspace build, 80 Rust tests, 29 QML tests, strict workspace/all-targets/all-features Clippy and `git diff --check` pass.
- All 60 Figma comparisons pass. After the hover fix, the 11 Player-filter visual cases pass again. The agent also reviewed the new panel behavior in its screenshot. The panel has no new Figma layout.
- Limits:
  - Automated audio validation used captured PCM/null output, not a listening test on the maintainer's physical speakers.
  - Not completed: a screen reader pass, real 120 Hz/GPU performance acceptance, light-theme acceptance, a daily-use trial.
  - Next: the remaining GUI verification gaps in the recent subtitle and library-beside-the-player features, before the final performance pass.

## Running-app checks: links, grid, Add File, library switch and compact start (2026-10-20, D-033)
- `python tests/app/run.py` now runs 2 isolated flow files, each twice (second run = restart), in a private KWin session with `VLC2_AO=null`.
- `Flows.qml` covers:
  - Playlist subtitle matching, responsive and delayed link downloads, candidate refresh, and Save that keeps existing tracks.
  - HTTP 404 then retry, cancellation, audio links.
  - Grid View geometry (2 160 px columns, 177 px apart), and Return that plays a card.
  - Dark/light captures and grid/theme persistence.
- The geometry test failed once on the first tick after a view switch, because the layout had not settled. The test now waits for the layout, and the run passed 3 of 3 afterwards.
- `Settings.qml` covers:
  - Add File puts a file outside the scanned folders under Files, and leaves a file inside one alone.
  - With the `library/metadata-artwork/use-the-media-library` row off, Home disappears, Add File dims and adding does nothing.
  - Start in compact mode does not resize the open window. The next launch opens at 960 x 660, with the library still off.
  - With the library on again, Home comes back.
- No app bug was found. Screenshots: `tests/visual/out/settings-{add-file,library-off,compact-start,library-on}.png`.
- Gates: workspace build, 81 Rust tests, 29 QML tests, strict Clippy, `git diff --check` and both app flow files (6 PASS lines) pass.
- Not covered:
  - The native file chooser itself. The app flow calls `LibraryBridge.addFile` as its accept handler does.
  - The Settings window switches by pointer.
  - Home with play history after the library returns.
  - Window placement in a real compositor.

## Show Statistics (2026-10-20)
- The Show Statistics switch of the playback panel shows mpv's built-in stats overlay over the picture (`Player::show_statistics`, `script-binding stats/display-stats-toggle`).
  - The core remembers what it shows, so a repeated on or off does not flip the overlay.
  - The overlay stays up for the next files until the user switches it off.
  - No dependency or new UI: the row is Figma's, and the overlay is mpv's own.
- Core test `statistics_show_and_hide_once_each` watches the forced key section of the stats script (`input_forced_stats` in `input-bindings`). Without the repeat guard, the test fails.
- Running app (`tests/app/Settings.qml`): a click on the switch turns it on. `run.py` requires that the player captures with the overlay off and on differ. Screenshots: `tests/visual/out/settings-statistics-{off,on}.png`.
- Gates: 82 Rust tests, 29 QML tests, strict Clippy, app flows pass. `cargo fmt --all --check` reports differences that already exist at HEAD (not touched here).

## Write to the system log (2026-10-20, D-034)
- The 4 developer-option rows act:
  - Write to the system log also sends the app's `tracing` messages to syslog (the journal). The level is info and above, or debug and above with Include debug messages.
  - System log identity names the messages (empty: `vlc2`).
  - System log facility picks User, Daemon or Local 0-7.
- The app reads the rows at start, like Process priority. The help tips say that a restart applies a change.
- No new dependency: `libc` `openlog`/`syslog` behind a small `tracing` layer (`crates/vlc2-app/src/syslog.rs`). mpv's own messages still go to its log file only.
- Unit tests: `off_unless_the_switch_is_on`, `identity_facility_and_debug_follow_the_rows`, `events_become_one_line_with_their_priority` (warn/info pass, debug filtered at info).
- Running app: `tests/app/Settings.qml` turns the rows on with a per-run identity and Local 3. On the restart, `run.py` waits for the `vlc2::library: scanned ...` line of the rescan under that identity in `journalctl`. Seen with `SYSLOG_FACILITY=19` (local3).
- Gates: 85 Rust tests, 29 QML tests, strict Clippy, `git diff --check`, app flows pass.

## Show a popup when the track changes (2026-10-20, D-035)
- The dropdown of the row offers Never, When minimized (Figma's value, the default) and Always, the options of VLC 3.
  - When a file loads and the option applies, `PlayerBridge.notifyTrack` runs `notify-send --app-name=VLC --icon=vlc --expire-time=4000 -- <title or file name> [artist]`. A thread reaps the process.
  - Without `notify-send`, the app logs a warning and does nothing else.
- Unit test: `the_notification_names_the_title_or_the_file`.
- Running app: `run.py` puts a recording `notify-send` first on `PATH`.
  - Files played while the option was "When minimized" (window not minimized) produced no notification.
  - After a switch to Always, an open of `Episode.mkv` produced exactly one notification, with its name.
- Not covered: the "When minimized" case with a really minimized window, and how the notification service of the desktop shows it.
- Gates: 86 Rust tests, 29 QML tests, strict Clippy, `git diff --check`, app flows pass.

## Only allow one VLC window (2026-10-20, D-036)
- With the row on, the first window listens on `$XDG_RUNTIME_DIR/vlc2-<hash of the settings path>.sock`.
  - A later launch connects, sends its files and URLs (paths made absolute) one per line, and exits before Qt starts.
  - The window plays them through the usual `play`, so "Add to the playlist instead of replacing it" applies. Then the window raises itself.
  - A launch without files only raises the window.
  - The app replaces a socket left by a window that is gone.
  - The app reads the row at start, as the help tip says.
- Unit tests: `a_second_launch_hands_its_files_over` (also replaces a stale socket file), `paths_become_absolute_and_urls_stay`, `off_by_default`.
- Running app: `tests/app/Settings.qml` turns the row on. During the restart run, `run.py`:
  1. Waits for the new socket.
  2. Launches `vlc2 loose/Other.mkv` without a display, so a failed hand-over cannot open a window on the desktop.
  3. Requires exit code 0.
  4. Requires the first window to play `Other.mkv` in the player.
- Result: passed.
- Gates: 89 Rust tests, 29 QML tests, strict Clippy, `git diff --check`, app flows pass.
- Open: "Apply to files opened from the file manager" needs a `.desktop` entry. The repository does not have one yet (packaging is open).

## Dropped rows dimmed with a reason (2026-10-20, D-037)
- The "Drop" rows of the audit stay in Settings at 50 % and do not react. Their info tip ends "Not available: <why>" (Wayland, mpv or VLC 3 limits).
- 15 rows:
  - "check for updates", developer mode, custom skin and skin file, keep window above.
  - Preferred menu language (until Open Disc), desktop wallpaper, Dolby Surround, shadow angle, text direction.
  - Monospace font, cipher preference, decoder, clock jitter and clock reference averaging.
- Figma comparison scenes keep Figma's undimmed look.
- QML test `tst_settingsdrops.qml` (3 tests):
  - Every drop says why.
  - Every drop is still a row with an info icon.
  - Working rows are not dropped.
  - 2 tests fail without the change.
- Running app: `tests/app/Settings.qml` opens Settings on Interface.
  - "Keep window above other windows" is at 0.5, with its control disabled and its tip naming Wayland.
  - "Start in compact mode" is unchanged.
  - Screenshot: `tests/visual/out/settings-dropped-row.png`.
- Gates: `cargo fmt --all --check` clean, 89 Rust tests, 34 QML tests, strict Clippy, `git diff --check`, app flows (6 PASS) and all 19 `tests/visual/run.sh Settings` visual cases pass.

## Log details (2026-10-20, D-038)
- The core now writes the log file itself in both formats, from mpv's log messages.
  - Plain text is `[level][prefix] text` per line. JSON is one object per line.
  - Log details picks the level that the core asks mpv for: Errors only (`error`, Figma's value), Warnings (`warn`) or Everything (`debug`).
  - The app no longer uses mpv's own `log-file` option. So the log no longer records at `-v -v`, whatever the row says.
  - The terminal's level ("Show minor warnings") stays separate.
  - A change applies at once.
- Core test `log_details_choose_how_much_is_kept`: the same playback plus a missing file at each level.
  - Everything has debug lines.
  - Errors only has only error/fatal lines, and still the failed open.
  - Warnings has nothing below warn.
  - `a_json_log_records_playback` follows the new API.
- Running app: `run.py` reads `vlc2.log` in the isolated settings folder.
  - Both `Flows.qml` runs (default) hold only error/fatal lines.
  - The `Settings.qml` restart, after a switch to Everything, holds debug lines.
- Gates: `cargo fmt --all --check` clean, 90 Rust tests, 34 QML tests, strict Clippy, `git diff --check`, app flows (6 PASS). No screenshot, because nothing on screen changes.

## Deinterlacing method (2026-10-20, D-039)
- Method offers Automatic (Figma's value: mpv picks `bwdif` or the hardware deinterlacer), Bwdif, Yadif and Yadif (2x).
  - A chosen method turns mpv's `deinterlace` off and puts the FFmpeg filter first in `vf`, before the flip of the video panel.
  - Deinterlacing Automatic limits the filter to frames marked interlaced (`deint=interlaced`). On applies it to every frame. Off removes it.
  - While any filter is on, hardware decoding copies frames back, as for the flip.
- Unit tests: `a_deinterlacing_method_replaces_mpvs_choice` and `the_flip_follows_the_deinterlacer`.
- Running app: `tests/app/Settings.qml` selects Yadif before it plays `Episode.mkv`. `run.py` asks the app's mpv for `vf` over JSON IPC (`VLC2_MPV_IPC`) and saw `lavfi-yadif`. Screenshot: `tests/visual/out/settings-deinterlacing.png`.
- Not covered: picture quality on real interlaced footage (the corpus has none).
- Gates: fmt clean, 92 Rust tests, 34 QML tests, strict Clippy, `git diff --check`, app flows (6 PASS).

## Album, track and disc sorting (2026-10-20, D-040)
- The 8 Album / Track Number / Disc Number rows of the library are active.
  - `vlc2_core::probe` reads artist, album, track and disc tags (any key case).
  - A folder scan then reads the songs not read yet and stores them (library schema v9).
- Unit tests: `track_numbers_drop_their_total`, `music_tags_are_read` (core), `album_track_and_disc_orders`, `music_tags_are_read_once` (library).
- Running app: `run.py` makes 4 tagged/untagged MP3s.
  - `tests/app/Settings.qml` adds the folder and verifies the album, track and disc-desc orders from `LibraryBridge.folder`.
  - The flow shows Music sorted by album. Screenshot: `tests/visual/out/settings-album-order.png`.
- Gates: fmt clean, 96 Rust tests, QML tests pass, strict Clippy, `git diff --check`, app flows (6 PASS).

## Show thumbnail while scrubbing (2026-10-20, D-042)
- When the pointer points at or drags the seek bar of a local video, the app shows the picture of that place above the time. The setting turns it off.
- Unit tests:
  - Core: `scrub_frames_are_small_and_follow_the_time`, on a real MPEG-4 file (lavfi sources do not seek).
  - App: `places_cover_the_bar_and_stay_before_the_end`, `pictures_are_kept_per_file_version`, `the_worker_makes_the_newest_wanted_picture`.
- Running app: `tests/app/Settings.qml` moves the pointer to 60 % of the bar while `Episode.mkv` plays.
  - The flow waits for `PlayerBridge.scrubPicture` (`…/060.jpg`).
  - The flow verifies that the bubble shows the picture at 160 x 90, and that the switch hides it.
  - Screenshot: `tests/visual/out/settings-scrub-thumbnail.png`.
- Not covered: the picture that changes during a real drag. The test clip is one color, and the core test covers different times.
- Gates: fmt clean, 100 Rust tests, 34 QML tests, strict Clippy, `git diff --check`, app flows (6 PASS).

## Pause when another app uses audio (2026-10-20, D-041)
- With the row on, 2 s of sound from another app pause playback once.
  - System and notification sounds, and shorter sounds, do not.
  - Playback never resumes by itself.
  - The row shows off by default, but Figma draws it on.
- Unit tests: `reads_pactl_json`, `pauses_once_after_two_seconds_of_another_app`, `short_sounds_system_sounds_and_own_streams_do_not_count` (app). QML: `SettingsDefaults`.
- Running app: `run.py` puts a fake `pactl` on `PATH`. Its streams follow a timeline: a 4 s `event` sound, a 1.2 s song, then 3 s of music from another app.
  - `tests/app/Settings.qml` plays `Long.mkv` and turns the row on.
  - Playback continued through the first 2 sounds, paused about 2 s into the music, and stayed paused after the music ended.
  - With the 2 s rule removed, the test fails ("still playing at 6.3 s").
  - Screenshot: `tests/visual/out/settings-paused-for-other-app.png`.
- Not covered: a real PipeWire session with real apps. The test does not make sound on the machine.
- Gates: fmt clean, 103 Rust tests, 37 QML tests, strict Clippy, `git diff --check`, app flows (6 PASS).

## Slice S9: performance (N-001), 5-minute 4K60 runs on a quiet GPU (2026-10-21)
- **Method:**
  - `tests/perf/run.sh 300 <clip>`. 143cef9 adds GPU engine load from DRM fdinfo, and per-thread CPU.
  - One run at a time under systemd-run (8G cap), no other GPU work, desktop otherwise idle (load ~1.5).
  - Synthetic 3840x2160 60 fps clips, looped, VA-API decoding in all players.
  - CPU is % of one core. GPU is the share of the process in render (rcs+ccs) and video (vcs+vecs) engine time.
- **Results:**

| Clip | Player | Runs | CPU % | GPU render % | GPU video % | Dropped (of ~18 000) |
|---|---|---|---|---|---|---|
| H.264 | VLC2 | 2 | 11, 11 | 6.6, 6.9 | 21.7, 21.7 | 43, 0 |
| H.264 | mpv | 2 | 5, 6 | 9.1, 9.1 | 21.6, 21.6 | 0, 0 |
| H.264 | VLC | 2 | 4, 4 | 0.6, 0.6 | 21.5, 21.5 | counter unusable (43 displayed reported) |
| AV1 | VLC2 | 1 (2nd row lost) | 10 | 7.5 | 25.2 | 47 |
| AV1 | mpv | 2 | 6, 5 | 10.3, 10.6 | 25.2, 25.1 | 0, 0 |
| AV1 | VLC | 1 | 238 | 6.6 | 0.0 | 1 664 lost of 2 124 (software decode, cannot keep up) |

- Variance between repeats is ≤1 point CPU and ≤0.3 points GPU. Drops vary (0 against 43 for VLC2 H.264).
- **Findings:**
  - VLC2 uses about twice mpv's CPU (10-11 % against 5-6 %), at lower GPU render load.
  - Thread breakdown: VLC2 main thread 4.6-4.7 %, QSGRenderThread 3.1-3.2 %. mpv's vo thread 2.9-3.2 %, main 0.4-1.8 %.
  - The extra cost is the scene-graph sync that the Qt main thread does for every video frame (QQuickFramebufferObject path). Decoding is not the cause, because zero-copy VA-API is in use.
  - VLC2 occasionally drops one burst of ~45 frames per 5 min. mpv drops none.
- **Tried and reverted:** a throttle of position notifications to QML at 10 Hz. CPU 11 to 10 (H.264), 10 to 10 (AV1), main thread unchanged (4.7 %). The change is within noise, so the agent did not keep it.
- **Not met:** zero drops over 5 minutes (VLC2 H.264 run 1 and AV1). N-001 stays unaccepted. 1080p120 on the real 120 Hz screen is not covered.

## Slice S9: performance (N-001), drops fixed and QQuickRhiItem trial (2026-10-21)
- **Drops:** a per-change counter log (ab4b4ba) showed that the ~45 drops per 5 minutes were one drop every 5 s, not bursts.
  - The 5 s progress save bumped the library revision. The bump made QML query recent/home/roots/queue again on the main thread.
  - cd266e6 saves quietly while playing, and refreshes once when playback pauses or stops.
- **Results (VLC2, 300 s, 2160p60, VLC comparison off):**

| Build | Clip | CPU % | GPU render / video % | Dropped (after start) |
|---|---|---|---|---|
| before fix (af6fc07) | H.264 | 10 | 6.5 / 21.7 | 46 |
| before fix | AV1 (extra repeat) | 10 | 7.5 / 25.2 | 47 |
| with fix (cd266e6) | H.264 | 10 | 6.5 / 21.9 | 0 |
| with fix | AV1 | 9 | 7.6 / 25.3 | 1 (at 9 s) |
| rhi-video-item (039c0f1) | H.264 | 10 | 6.5 / 21.9 | 0 (10 at start) |
| rhi-video-item | AV1 | 10 | 7.7 / 25.3 | 0 (3 at start) |

- Checks with the fix and on the branch: fmt, clippy, cargo test 103/103, QML 37/37, app flows, all 60 visual scenes PASS.
- The agent did not check the video orientation of the branch against a real frame, because the visual scenes do not draw real video.
- Not merged (D-043). Still open: the ~2x CPU against mpv (main-thread scene sync), one stray AV1 drop, 1080p120 on the real screen.
- Only the perf counter log tests the quiet save. The existing app flows do not cover it.

## Playback panel: Audio Visualizer and subtitle timeline (2026-10-23)
- **Audio Visualizer (D-058):** app flow stages 37–39 choose "Scope" in the list of the panel and check the stored setting.
  - The stages capture the open list (`flows-audio-visualizer.png`).
  - The Flows.qml run had grown past its 65 s bound (exit 124 with every stage passed).
  - The bound is 120 s now, and a failure names its exit code.
- **Subtitle timeline (D-059):**
  - `cues` unit tests cover text and bitmap packets, zero durations, local-only, and a real MKV through ffprobe. They fail on seeded bugs: no clearing-packet rule, no sort, zero durations kept.
  - `tst_subtimeline` (zoom, paging, panning, shown cues) fails on 4 seeded bugs.
  - Visual case `ControlsSubTimeline` against 3744:12361: PASS 0.338 %. Figma's played part stops 17 px before the handle, so that part is masked.
  - App flow, with a two-minute MKV that has 2 embedded cues: the switch on gives `[1.0,2.5,4.0,5.0]` and the first minute with both marks. "+" zooms to 30 s, and ">" moves by 15 s.
  - Off clears the cues and the bar (`flows-subtitle-timeline.png`, light theme).
- Not covered: PGS and external subtitle files in the running app. The parser handles them, but the app flow uses an embedded SRT.

## Fixture corpus and a startup stall in the private KWin sessions (2026-10-23)
- **Symptom:** since c666f48 sealed the sessions, `tests/corpus/run.sh` failed 1–4 different files per run.
  - Audio-only files could not open a sound output, because the corpus did not set `VLC2_AO=null`.
  - About 1 launch in 30 never answered on mpv's IPC socket.
- **Cause (gdb, every thread):**
  - mpv's core thread sat in `pw_thread_loop_stop`. That function belongs to mpv's PipeWire output, which probes devices for the observed `audio-device-list`.
  - The PipeWire loop thread stayed in `epoll_wait`.
  - Every other mpv call, ours included, waited on the core.
  - The private KWin session has no PipeWire server.
- **Fix:** with a fixed output (`VLC2_AO`, for example in the tests), the player does not observe the device list. `a_fixed_output_lists_no_devices` fails without the fix. The corpus plays into `null` and reports the last position on a failure.
- **After:** 60 launches under gdb, 0 stalls (before: 1 in 30). Corpus 18/18 twice, each run 1 min 7 s (before: 2.5–5 min).
- **Real users (D-060):**
  - Plain mpv 0.41 with libpipewire 1.6.10 and no PipeWire server stalls in 15 of 100 device-list requests.
  - The same setup stalls in 10 of 60 file opens. With `ao=pulse,alsa`: 0 of 60.
  - The app now skips PipeWire when its socket does not answer. Result: 60 launches with the default output, 0 stalls.
  - The same build with the check forced on: 1 stall in 30.
  - `pipewire` unit tests cover where the app looks for the socket, and that a stale socket file does not count.

## Soak: hundreds of file opens in one window (2026-10-23)
- **Harness:** `tests/soak/run.sh [seconds] [pause]` opens the 7 video files of the corpus in one running window, again and again, through "Only allow one VLC window". The harness samples memory, threads and open files.
- **Memory:** RSS plateaus at about 590 MB (debug build) after 60 opens, and stays there to 380. Threads (28–44) and open files (45–48) do not grow.
- **Crash:** Figma-default zero-copy decoding (VA-API into GL) with a file switch every 1.5 s.
  - The app crashed in 4 of 4 runs, after 30 to 140 opens.
  - At each switch, the previous file still decoded.
  - The crash was a SIGSEGV on the Qt render thread inside Intel's driver (`iHD_drv_video.so`, called from `vaSyncSurface`, called from `mpv_render_context_render`).
  - No crash in 190 opens 4 s apart (each file had ended).
  - No crash in 380 rapid opens with copy-back decoding (`VLC2_HWDEC=vaapi-copy`).
  - Plain mpv 0.41 (`--vo=gpu --gpu-api=opengl` and `gpu-next`, same driver) survived 300 rapid loads.
  - Fedora's crash reports show the same driver path from mpv's own renderer.
  - A render only when mpv reports a new frame did not help (crash at 30 opens; reverted).
  - CachyOS publishes no debug symbols for libmpv or the driver.
- **Cost of copy-back at 4K60 (60 s each, same session):**
  - CPU 43–58 % against 9–10 % with zero-copy.
  - GPU video 30–45 % against 12–25 %.
  - 7 dropped frames at the start of HEVC, and 10 delayed on AV1 (zero-copy: 1 and 0).
- **Open:** the maintainer must choose between zero-copy with this rare crash on rapid skipping, and the CPU cost of copy-back (STATE.md).

## Scrubbing, long playback and the release build (2026-10-23)
- **Scrubbing:** 1910 random seeks, one every 150 ms for 5 minutes, on 2160p60 HEVC with zero-copy decoding: no crash, RSS 509–531 MB.
  - A first run was void: mpv cannot bind an IPC socket path longer than 108 bytes.
  - The scripts now use the private runtime dir.
- **Long playback:** 30 minutes of `jellyfish_2160p60_h265.mp4` looping, no crash.
  - RSS 759.6 MB at minute 1, 762.7 MB at 14, 766.5 MB at 30 (+7 MB in half an hour, debug build).
- **Release build:** `cargo build --release -p vlc2-app` succeeds. The release binary plays the same footage with `vaapi`. The QML is embedded under `qrc:/qt/qml`, so the binary runs from anywhere on `PATH`.
- Not covered: hours-long sessions. Whether the slow RSS growth levels off.

## MPRIS (2026-10-23, D-063)
- `vlc2-mpris` tests (Media Player Remote Interfacing Specification, MPRIS; private dbus-daemon):
  - Requests reach the player: PlayPause, Seek, OpenUri, Raise, Volume.
  - SetPosition works only for the playing track and inside it. Rate is clamped to 2.
  - PropertiesChanged is sent for status / metadata / next only. Position is not announced. Seeked is sent on a jump.
  - The tests also cover file URLs and the name of a second instance.
- `tests/mpris/run.sh` against the running app: all 11 checks pass.
  - Checks: on the bus, Playing, metadata URL and length, Pause, PlayPause, Seek +20 s, Volume 0.4, OpenUri, Stop, Quit.
- Gates: `rust-tc quick` 142/142, app flows, qmllint pass.
- Not covered: real media keys and Plasma's widget on the maintainer's desktop. The tests never touch the real session bus.

## Command-line options (2026-10-23, D-064)
- `tests/cli/run.sh`, all 8 checks pass in the running app:
  - `--start-time 20` starts at 20 s.
  - `--no-audio` (aid off).
  - `--sub-file` with a comma in its name.
  - The second file queued.
  - `-L`, `-Z`, `-R`.
  - `--play-and-exit` quits at the end.
- `args` unit tests cover the mapping.
- Not checked live: `--fullscreen`. The option calls the same fullscreen as the F key.

## VLC 3's player hotkeys (2026-10-23, D-065)
- App flow:
  - `]` twice gives 1.2x, and `=` gives 1x on the playback panel.
  - `K`, `J` and `G` move the audio and subtitle delay rows by 50 ms.
  - `A` and `Z` step the aspect and zoom rows.
  - `Shift+L` marks A, B, then ends the loop.
- `tst_steps` (option cycling, delay steps within ±10 s, speed within 0.25x–2x) fails on 3 seeded bugs.
- `vlc2-settings` tests read and rebind all 47 actions.

## Playlist files (2026-10-23, D-066)
- `xspf_lists_each_tracks_location_in_order`: a URL, a relative path with `&amp;`, a track without location, a stream. M3U and HTML text are not XSPF.
- `tests/cli/run.sh`: an XSPF with a relative and an absolute entry opens as 2 entries in its order. A PLS plays its first entry.
- All 11 CLI checks, app flows and `rust-tc doctor` pass.

## Playlist box, queue add and subtitle browse (2026-10-28)
- `python tests/app/run.py` passes, including the new stages:
  - The new-playlist box keeps 2 files once each, and Save stores them.
  - Both queue dialogs are multi-file and enqueue.
  - The folder pill of Add Subtitles opens the browse dialog. A close of the dialog leaves the folder.
- A repeated file in one drop used to be added twice. `add()` now drops it.
- Not covered: a real file drag. The private KWin session cannot build a `QQuickDragEvent`, and Qt rejects a call of the drop signal with a stand-in.

## Effect sections and the small leftovers (2026-10-28, D-068)
- `tools/figma-panels.py` writes the 7 opened sections into `PanelData.js`. Closed panels keep the full-width rules, so the existing visual cases still compare.
- Unit tests: `playlists_keep_their_entries_in_order` (move an entry, store a picture), `profiles_keep_their_own_values` (rename and delete).
- `cargo check -p vlc2-app` and `tools/qmllint.sh` pass.
- Not covered here: a running-app pass of the opened sections, the new-playlist picture picker, Move Up/Down, bookmark rename, and a stream that appears in Recent.
- The entry above covers the playlist box, queue add and subtitle browse.

## Keeping the computer awake (2026-10-23, D-067)
- `the_portal_is_asked_for_what_playback_needs_and_released`, on a private bus with a fake portal:
  - A video that plays asks flags 12 (idle and suspend).
  - A repeated wish asks nothing.
  - Music only (4) closes the first request first.
  - Stop closes the second request.
- `tests/mpris/run.sh` sees the running app ask the portal for 12 while a video plays (12/12 checks).
- Not covered: Plasma's own portal answering on the maintainer's desktop.

## Figma export completed (W-015), 2026-12-05
- `tools/figma-export.py` with the cached `file.json`: one SVG call for the 26 missing components, and 4 2x PNG calls for the 325 missing renders. No 429.
- Result: 425 of 425 1x PNGs, 425 of 425 2x PNGs, 320 of 322 SVGs, 88 image fills.
- Figma returns no SVG for `494:2400` (icon "check") and `2107:6596` (icon "0"). The script records such nodes in `design/figma/no-render.json` and does not ask again without `--refresh`.
- Unless `--refresh` is given, the script no longer calls the image-fills list or the Enterprise-only variables endpoint. All fills are on disk and belong to the cached tree. So a new run spends only render calls for what is missing.

## Panel visual cases, 2026-12-05
- The 6 panels had no Figma reference. Their components (`Controls` variants, 1920x54) leave the panel outside their bounds, so neither the 1x nor the 2x render of the variant holds it.
- The Figma references are 400x946 crops of the 1x `Controls` board 491:1780, the method of `QueuePanel`. The crop of 463:831 reproduced `queue-panel.png` byte for byte.
- New visual cases: `QueuePanel@bookmarks` 0.405 %, `QueuePanel@chapters` 0.413 %, `PlaybackPanel` 0.434 %, `SettingsPanel@video` 0.283 %, `SettingsPanel@audio` 0.298 %, `SettingsPanel@subtitle` 0.387 %.
- The scene `QueuePanel` takes its tab from the variant. `PlaybackPanel` is a new scene.
- Found and fixed:
  - Chapter and bookmark times ended at the right edge of the row (380). Figma ends them 4 px inside (376).
  - Panel fields had no border. Figma draws a 2 px inside stroke in `#191919` (`Theme.bgA4`).
  - Color swatches had no ring. Figma draws 1.5 px white at 21 %.
  - Hidden slider value captions read an undefined source and printed 42 TypeErrors in the subtitle and audio scenes.
- `tests/visual/run.sh`: 67 of 67 pass. `tests/qml/run.sh`: 58 pass. `python tests/app/run.py`: app flows complete.
- `tools/qmllint.sh` fails with the same counts on the committed tree without these changes (see STATE.md).

## RUNE video spike, Phase 0 of D-072 (2026-12-05)
- `spikes/rune-mpv` (RUNE `ab1a2a6`, Rust 1.99.1, release build):
  - mpv decodes with VA-API and draws with OpenGL on an EGL GBM context into 4 linear ARGB8888 dmabufs.
  - The spike pushes the dmabufs into a RUNE `NativeSurface`.
  - Found: mpv's VA-API display needs its own render-node descriptor. On the descriptor shared with GBM, `vaExportSurfaceHandle` fails on every frame.
- kwin-mcp session:
  - The 4K HEVC and 1080p H.264 jellyfish clips play upright with correct colors.
  - The blur panel blurs the video.
  - 9 captures each way through the player and mini-player swap show no black frame.
  - AT-SPI (accessibility on) lists the "Swap player" button with a click action, and `focused` after Tab.
  - At 125 % (`kscreen-doctor`), text and the focus ring are sharp.
  - Burst captures from kwin-mcp's `keyboard_key` swap red and blue, KWin's own title-bar icon included. Plain screenshots do not.
- `ToggleOn` with `--snap --size 68x32 --scale 1`: passes `visual-diff` at its visual case limit (1 %) with 0.643 % (14 pixels in the "ON" text). The Qt build: 0 pixels.
- N-001 clips, 5 minutes each, a `tests/perf/run.sh` copy with a RUNE player, private KWin session. RUNE_EVALUATION.md has the table.
  - CPU is equal within 1–4 points.
  - GPU render load at 4K is 15–16 % against Qt's 6–7 %.
  - At 1080p120, the spike pushed 120 frames a second into the 60 Hz screen, and mpv counted 0 drops (Qt: 17,892). RUNE drops unread frames without telling the producer.
- Not run: X11 (Xwayland does not start in `tools/headless.sh`, and the kwin-mcp session passes on the real `DISPLAY=:0`), Orca itself.

## Code-quality pass and full gate run, 2026-12-05
- About 30 commits from 4aa5ee6 to 79f7180: shared QML pieces (`DialogWindow`, `SliderTrack`, `Stored`, `ShelfHeading`, `PlayerKey`), playlist expansion, history, recording and track targets moved from QML into the Rust bridges, the `MpvVideoItem` callbacks guarded by `QPointer`, and shared test helpers (`tests/lib.sh`, `tools/no-portals.env`, `tests/app/flowlib.js`, `tools/figma_tree.py`). The Figma generators still write byte-identical output.
- Dependencies: rusqlite 0.43 (bundled SQLite past CVE-2026-119375, RUSTSEC-2026-0459) and pin-project-lite 0.2.19 (0.2.17 was yanked).
- `rust-tc doctor`: passes (fmt, clippy, 152 nextest tests, doctests, cargo-deny, cargo-shear, cargo-hack).
- `tests/qml/run.sh`: 58 pass. `tests/visual/run.sh`: 67 of 67 pass. `python tests/app/run.py`: 29 PASS lines and FLOWS COMPLETE. Earlier in the pass: soak (75 opens), corpus, cli, mpris and a11y pass.
- `tools/qmllint.sh`: fails only on `prefer-typed-properties`, 132 against a baseline of 121 (see STATE.md).

## Dependencies at their latest versions (D-073), 2026-12-05
- Commits 0462fa6 (libmpv2 7.0.1, anyhow, cc, clap, libc 0.2.191, roxmltree, toml 1.2, walkdir, zbus 6.6, lockfile) and 17d8e82 (qtbridge 0.4.1 with the D-050 patch carried over; `QThreadHandle` in place of `QmlMethodInvoker`).
- `rust-tc doctor`: passes. 152 tests; advisories, bans, licenses and sources ok. Left: the upstream duplicate-crate warnings, libmpv2's deprecated SPDX id, and "unused workspace dependency `tempfile`", which only appears while `cargo hack --no-dev-deps` strips the dev-dependencies.
- `tools/qmllint.sh` passes. `tests/qml/run.sh` 58 pass, `tests/visual/run.sh` 67 of 67, `python tests/app/run.py` 29 PASS and FLOWS COMPLETE, MPRIS, CLI, corpus and a11y pass.
- Soak (`tests/soak/run.sh 150`): the D-062 driver crash (SIGSEGV in `iHD_drv_video.so` `vaSyncSurface`, under `mpv_render_context_render` on `QSGRenderThread`) showed up in 6 of 8 runs of the new build while the host load was 15 to 30. A pre-update build (8209361, in a worktree) crashes in the same place. With the runs interleaved under the same load: pre-update 1 crash in 6 runs, new build 0 in 6. No regression shown; the crash looks more frequent under heavy host load.
- Earlier the same day, the typed-property batch (8209361): 132 → 121 `prefer-typed-properties`, visual 67 of 67, QML tests 58. The app flows timed out twice under load 30 at different stages, with no QML error, and passed in this run.

## Local build repair and preset check, 2026-12-16

- Published baseline `8ea30be` built in a temporary directory. All 152 Rust tests and 58 QML tests passed. GitHub counted 539,448 QML bytes including 83,821 in tests and 20,849 in visual scenes. The 438,455 Rust bytes include tests, the visual diff tool and the RUNE spike.
- In a private KWin session on that build, an isolated QML harness set `audio/effects/two-pass` to true, then called `playerView.savePreset("audio", "Review")`. The scalar persisted. The bridge rejected the object at `player/presets/audio` as an unsupported value. The preset book read back as `{}`. The 2026-12-17 entry records the fix.
- Local optimization work based on `1288786` failed to compile. The metadata reader requires a mutable callback and the notifier needs to clone its channel and wake state without requiring messages to implement Clone. With only the callback corrected in a temporary copy, both media probe tests failed. Removing the forced disabling of audio and video tracks while retaining null outputs restored all 66 core tests.
- The first dependency check rejected yanked Serde packages and flagged RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659. Serde, serde_core and serde_derive moved to 1.0.230 and serde_json to 1.0.157. `cargo deny check advisories` passed. No other lockfile packages changed.
- On the repaired working tree with the dependency update in `30ac50c`, `cargo build --workspace --locked`, `rust-tc quick` and `rust-tc doctor` passed. Nextest ran 152 tests. The manifest and lockfile checksums matched after doctor. QML unit tests passed 59/59 and lint passed at baseline. Private KWin runs passed 67/67 visual comparisons, 29 app checks with FLOWS COMPLETE and 12 MPRIS checks. At the time of this check the optimization edits and their build repairs were uncommitted. These checks do not measure performance or replace the real desktop trial.

## Rust playback logic, presets and visual parity, 2026-12-17

- The old bridge rejected the object sent by Save. Presets now store the actual panel settings within the active profile (D-074). Rust tests cover replacement, reset, panel isolation and reload. The app saved and restored an audio preset, reset it and restored it again after restart. The library tests exercised playlist expansion and folder history.
- Queue order uses stable positions even for repeated paths. Rust compares digit runs without converting them to floating point. Lowercased Unicode text order can differ from Qt's locale-specific ordering.
- Updated cc 1.14.0, roxmltree 0.21.3, rusqlite 0.44.0, tracing 0.1.45, tracing-subscriber 0.3.24 and walkdir 3.1.1. The final lockfile also includes sqlite-wasm-rs 0.7.1 for WebAssembly. `cargo upgrade --dry-run --locked` reported 23 current registry packages and five local packages. `cargo update --dry-run` found zero updates for Rust 1.89.
- The working tree passed `cargo build --workspace --locked`, `rust-tc quick` and `rust-tc doctor` with 170 tests. Advisories, bans, licenses and sources passed. Manifest and lockfile checksums matched after doctor. The real-mpv seek test now waits for the previous seek to finish and passed 40 consecutive runs.
- QML tests passed 46/46 and qmllint passed with 10 missing-property and 114 typed-property findings (previously 121 typed). Several former QML tests now exercise the Rust code. Private KWin runs passed 32 app checks over four launches, 11 CLI checks, 12 MPRIS checks and all 67 Figma cases. A separate export excluding unfinished optimizations also built, passed formatting, 45 QML checks, lint and the same 32 app checks.
- Direct comparison against `30ac50c` in private KWin used the same fixtures, `QT_HASH_SEED=0`, the basic render loop, each case's background and blur, no masks and zero allowed pixels over ΔE00 2.3. The refactor alone passed all 67 scenes with 0 of 57,957,521 pixels over the threshold. Unblurred renders matched exactly in 41 scenes. Repeating four original scenes also produced small rendering differences in three.
- With the separate local optimization edits, 1 pixel in Onboarding theme 3 and 44 in theme 7 exceeded the direct comparison threshold. Loading both QML trees with each binary reproduced the difference only with the uncommitted QML. Both scenes passed the Figma comparison at 0.168% against a 0.5% limit. This covers the fixture scenes only.
- From `30ac50c` to `6607e86`, tracked QML fell from 539,771 to 504,885 bytes. Rust outside `vendor/` rose from 438,455 to 505,956 bytes. These local file totals include tests and tools. GitHub has its own classification rules.

## Backend performance and onboarding parity, 2026-12-17

### Scope and correctness

- Compared local baseline `b572c04` with `6db5917`. The app QML and JavaScript, video renderer, visual fixtures, masks and thresholds are unchanged. The test harness checks that storing the same value and removing a missing value leave the settings revision unchanged.
- Reproduced the previous patch's onboarding differences in private KWin. Applying just its `SeekBar.qml` change to the old UI reproduced 1 pixel over ΔE00 2.3 in theme 3 and 44 in theme 7. The fill had switched from the original curve-rendered `RoundRect` to `Rectangle`. Both previews now use the original component.
- The scan worker reuses its private mpv after a successful read and drops it after a failed load. A regression test covers two different artists, a failed load and a subsequent file without an artist. Compared the full probe records for the 18 corpus cases plus one tagged FLAC. Four video rates were initially rounded by mpv's JSON. After reading frame rates and chapter times as doubles, all 19 records matched the original. The fractional-rate test uses 30000/1001 fps.
- Waveform processing now reads PCM bytes directly and normalizes in place. Tests caught both reciprocal rounding during normalization and the effect of serializing a float directly instead of preserving its value as a QML double. Subtitle packets with equal timestamps keep their original order.
- Worker messages share a Qt wakeup and retain their ordering. The desktop position test checks normal progress, the position after a seek, the seek signal and the absence of position announcements.

### Measurements

A temporary Rust harness linked each debug build of `vlc2-core`. Each run opened 100 separate local copies of a tagged 0.2-second FLAC generated with FFmpeg. The baseline called `probe` per path. The new path used one `Prober` for the batch. Every read had to return the expected artist, album, track, disc and stream count. Seven paired runs alternated which build went first.

| Time per 100 probes | Baseline | Optimized |
|---|---:|---:|
| Median | 628.511 ms | 133.604 ms |
| Range | 617.844–639.277 ms | 131.644–141.831 ms |

Median elapsed time fell 78.7% for this workload. The measurement excludes database writes, traversal and thumbnails. It does not measure playback CPU, 4K decoding or the N-001 desktop target.

### Checks

- `cargo build --workspace --locked`, `rust-tc quick` and `rust-tc doctor` passed with 175 Rust tests. The manifests and lockfile matched their checksums after doctor. QML passed 45/45. The previous optimization patch's extra test for hardcoded equalizer labels left with that change. The qmllint baseline stayed at 114 typed-property and 10 missing-property findings.
- Private KWin checks during this pass covered 32 app checks over four launches, 11 CLI checks, 12 MPRIS checks, the 18-case media corpus and all 67 Figma comparisons.
- Rechecked the final build against all 67 Figma references with the published case settings. All passed. A separate unmasked comparison with `b572c04` used the same fixtures, `QT_HASH_SEED=0`, the basic render loop, each case's background and blur and zero allowance over ΔE00 2.3. Zero of 57,957,521 pixels exceeded the threshold, including both affected previews.
- The unblurred images matched exactly in 39 of 67 cases. In total 29,480 raw pixels differed. Rendering the original build twice gave 40 exact cases and 30,025 differing raw pixels, also with zero over threshold. The checks cover these fixtures and do not establish bitwise repeatability of every Qt render.
- For themes 3 and 7, alternated the original and final builds four times each. Each theme produced two distinct PNG hashes per build. The SHA-256 sets were identical between builds for each theme. All 16 captures stayed within the strict threshold.

## MediaCone v0.1.0, 2026-12-18

- Built the Linux x86_64 archive from the locked workspace with Qt 6.12.1 and mpv 0.42.0. The executable uses the system libraries. It reports `vlc2 0.1.0` and retains the existing CLI and data paths. Checked the archive checksum, extraction, shared libraries and the 11 CLI playback cases against the extracted executable.
- The short FLAC probe test intermittently lost its track or artist when run with other tests. One of 12 rounds of the four probe tests failed. The private probe now keeps the file open until its explicit stop. All four tests passed in each of 80 rounds after the change.
- `rust-tc quick`, `rust-tc doctor` and `rust-tc qml-lint` passed. All 175 Rust tests and 45 QML tests passed. Manifest and lockfile checksums were unchanged after doctor. Both Figma generators reproduced the checked-in settings and icon data.
- All 67 packaged scenes passed against the original Figma exports. Five cases exclude the approved brand changes in the library title, priority label, welcome page and About and Quit menu entries (D-076). No threshold was raised. Checked the new logo at 24 px and 141 px.
- A separate comparison of all 67 packaged scenes against the pre-brand build used the same fixtures, backdrop and blur with only branding areas excluded. Zero of 57,833,692 compared pixels exceeded ΔE00 2.3. This covers the rendered fixtures. Real-screen and long-duration checks remain open in STATE.md.
- The branded build passed 32 app checks across four launches and 13 MPRIS checks, including the MediaCone desktop identity. With the system Python and its AT-SPI bindings, the extracted release passed the screen-reader name check in private KWin (150 accessible nodes, 115 interactive). A manual Orca pass remains open.
- The checksum for `mediacone-0.1.0-linux-x86_64.tar.gz` is `02c910116821583852d8feeca0e61729e8191de1dd137d2ded52bae5a17dc397` (SHA-256).

## GitHub repository rename, 2026-12-18

- Confirmed that [PerkyZZ999/MediaCone](https://github.com/PerkyZZ999/MediaCone) retained its repository ID. The former URL redirects to the renamed repository. Fetching through the updated origin succeeded.
- Verified the new README card and release notes. The v0.1.0 tag still resolves to `795344c`. The public Linux archive downloaded through the new URL passed its original SHA-256 check.
