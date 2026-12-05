# RUNE UI stack: evaluation and migration plan

- **Status:** rejected (D-072). The Phase 0 spike ran on 2026-12-05 and did not meet its gate; The maintainer kept Qt.
- **Date:** 2026-12-05
- **RUNE revision read:** `anomalyco/rune` `dev` at `ab1a2a6` (2026-12-06 03:22 +1000)
- **Scope:** replace Qt 6 QML, `qtbridge` and the C++ `MpvVideoItem` with RUNE. The Rust crates without Qt stay.

## Verdict

**No-go for a migration now.** The time-boxed video spike ran; see the Phase 0 result.

RUNE draws with wgpu. On Linux, RUNE enables only the Vulkan backend (`crates/rune/Cargo.toml`, the `wgpu` `vulkan` feature for every target that is not Windows, Apple or wasm). The libmpv render API draws only with OpenGL or in software. So the video needs a bridge that VLC2 builds itself: mpv draws with OpenGL into shared GPU buffers (dmabufs), and RUNE imports them through Vulkan.

RUNE imports one dmabuf layout only: `DRM_FORMAT_ARGB8888` with `DRM_FORMAT_MOD_LINEAR` (`crates/rune-media/src/native_surface/linux.rs`, lines 53–95). It copies each frame once on the GPU before it draws it. Nobody has tested that path with mpv. The video `Player` of RUNE itself does not work on Linux.

RUNE is also 6 weeks old (repository created 2026-10-22). The repository has no tags, no releases and no crates.io crate. The RUNE project takes no outside pull requests.

The migration reopens D-002 and D-009. The project does not meet the reopen criteria of D-002: Qt Bridge has not broken the project, and no needed Qt API is unreachable. Only the maintainer can reopen D-002.

## Phase 0 result (2026-12-05)

The spike is in `spikes/rune-mpv/` (485 lines, 21 `unsafe` blocks and functions). The video path works. The spike does not meet the gate.

**Recommendation: keep Qt, and reject D-072 until RUNE meets a reopen condition at the end of this section.** Failures 1 and 2 under "What fails" are in the RUNE design, not in the spike, so more spike work does not fix them.

What works:

- **Video path.** mpv decodes with VA-API, draws with OpenGL (EGL on GBM, no window) into 4 linear ARGB8888 dmabufs, and RUNE imports them through Vulkan. The image is upright and the colors are correct. mpv needs its own descriptor for the render node: when libva and Mesa share one descriptor, `vaExportSurfaceHandle` fails on every frame.
- **Blur and mini-player.** A `backdrop_blur` panel blurs the video under it. The swap between player and mini-player animates, and no captured frame is black (9 captures in each direction, 0–800 ms).
- **Accessibility.** With accessibility on, AT-SPI shows the window, the panel, and a "Swap player" button with a click action and the `focused` state after Tab. Orca reads this data. The spike did not run Orca itself.
- **Fractional scaling.** At 125 %, RUNE draws text and the focus ring at the pixel density of the screen, not scaled up.
- **CPU.** About equal to Qt (table below).

What fails:

1. **No display feedback for mpv.** RUNE keeps the newest frame pushed into a `NativeSurface` and drops older unread frames without telling the producer. At 1080p120 on the 60 Hz screen, the spike pushed 34,735 frames in about 290 s (120 a second), and mpv counted 0 drops. Qt counted 17,892 drops, the true number. So with RUNE, `frame-drop-count` does not count frames that never show. The display-synced modes of mpv (`video-sync=display-*`) cannot work. Nobody can measure N-001.
2. **GPU cost.** At 4K60, the GPU render engine is busy 15–16 % with RUNE and 6–7 % with Qt. The cost is the frame drawn at video size into the dmabuf, plus the RUNE copy of each frame.
3. **Pixel parity.** `ToggleOn` passes its case limit (1 %) at 0.643 %, with 14 pixels over ΔE00 2.3, all in the "ON" text. Qt has 0 pixels over. The other 66 visual cases need the same test.
4. **X11 not tested.** In the private KWin session (`tools/headless.sh`), Xwayland does not start (`DISPLAY` is empty). The kwin-mcp session passes on the `DISPLAY=:0` of the real desktop, so an X11 window opens on the desktop of the maintainer. Nobody ran the spike there.

N-001 clips, 5 minutes each, private KWin session (virtual 60 Hz screen), Arc B580, VA-API:

| Clip | Player | Dropped | Delayed | CPU % | GPU render % | GPU video % |
| --- | --- | --- | --- | --- | --- | --- |
| 4K60 HEVC | Qt | 2 | 0 | 14 | 6.4 | 15.8 |
| 4K60 HEVC | RUNE | 0 | 0 | 15 | 16.2 | 15.0 |
| 4K60 AV1 | Qt | 203 | 0 | 17 | 7.1 | 29.7 |
| 4K60 AV1 | RUNE | 39 | 0 | 14 | 15.4 | 29.3 |
| 1080p120 H.264 | Qt | 17,892 | 0 | 14 | 2.2 | 13.0 |
| 1080p120 H.264 | RUNE | 0 (not true, see 1) | 0 | 18 | 11.1 | 13.1 |

The RUNE drop counts are lower bounds for the reason in item 1. Neither player has 0 drops on 4K60 AV1 in this session, so that clip also fails for Qt here.

Reopen when RUNE gives a native-surface producer the time each frame is shown (or the frames it skipped). Also reopen if RUNE ships an OpenGL interop or a YUV dmabuf import.

## What RUNE does well

- **Headless rendering:** `--snap`, `--tree`, `--script` and `Runtime` tests render the same pipeline on a software Vulkan driver without a display. This headless path is stronger than the Qt offscreen path that `tests/visual` uses on 2026-12-05.
- **Drawing primitives:** inside strokes (`el/visuals/paint.rs`), shadows, gradients, SVG through resvg, opacity, bundled fonts (`AppSpec::fonts`), letter spacing (`TextStyle.tracking`) and three eliding modes.
- **Windows:** frameless windows with resize edges and drag, maximize, fullscreen, more than one top-level window, single instance, start hidden.
- **Platform services:** a StatusNotifierItem tray, xdg-desktop-portal file pickers, Wayland file drops (issue #171, closed 2026-12-02), and AccessKit, which reaches Orca through AT-SPI.
- **Input:** focus, Tab order, focus rings, key chords and the wheel.
- **License:** MIT, compatible with GPL-3.0-or-later.

## Requirement coverage

| Requirement | RUNE | Evidence | Workaround and cost |
| --- | --- | --- | --- |
| libmpv video, zero-copy VA-API, 4K60 and 1080p120 | Partial | `native_surface/linux.rs`; issue #23 ("no GL backend") open | Build an mpv render thread with a headless OpenGL context and 3 linear ARGB8888 dmabufs. Each frame costs one more GPU copy, about 33 MB at 4K. CPU cost is not measured. |
| One video in the player and the mini-player | Yes | A `NativeSurface` draws in any element and any window | None |
| Video under blurred panels | Partial | `MAX_BACKDROP_BLURS = 4` (`render/backdrop_blur.rs:13`) | `PlayerScreen.qml` has 7 blurred regions plus the menu backdrop. RUNE draws a fifth blur as its fill only, with no error. The screens must keep 4 or fewer blurs visible at once. |
| OpenGL fallback (VMs, old GPUs) | No | Vulkan only on Linux | None. Machines without Vulkan cannot run the app. |
| Pixel match with Figma (ΔE00 2.3, 0.5 %) | Unknown | RUNE rasterizes text with parley, not FreeType | All visual cases must be calibrated again. |
| Popup menus with submenus | Partial | No native popups on Linux; menus stay inside the window (issue #1369 open) | Same as the QML popups today |
| Tray menu | Partial | Flat menus only (issue #3835 open) | The D-050 tray menu is already flat. |
| Color dialog | No | Only rune-kit's in-app `ColorPicker` | A new look, which is UI not in Figma. The maintainer confirms it. |
| Large lists | Yes | `virtual_rows` (vertical), `ImageCache` | The library grid becomes rows of cards. |
| Fractional HiDPI on KWin | Unknown | winit 0.30 | Test in the spike |
| Orca | Unknown | AccessKit AT-SPI adapter is vendored | Test in the spike |

## Hard edge cases, most severe first

1. **The video bridge.** VLC2 must write the OpenGL-to-dmabuf producer, the fences and the frame pacing. The estimate is 500–1,000 lines of unsafe Rust. Direct sampling, YUV and 10-bit formats, and tiled layouts need changes inside RUNE. RUNE takes no pull requests, so these changes need a fork. The D-062 VA-API crash needs a new soak run on the new path.
2. **No OpenGL backend.** Linux without Vulkan cannot run the app.
3. **Pixel parity.** The renderer changes, so the 67 visual cases need new calibration. The 4-blur limit fails without an error.
4. **Maturity.** No releases. About 100 commits in the last week. 21 "breaking" entries in the RUNE `CHANGELOG.md`. Two people write nearly all commits. VLC2 must pin a `dev` revision and copy 6 `[patch.crates-io]` entries. This conflicts with D-013 (latest released versions).
5. **Toolchain and dependencies.** RUNE needs Rust 1.99.1 (`rust-toolchain.toml`); VLC2 declares `rust-version` 1.89. RUNE pulls `zbus` 5.19. `vlc2-desktop` uses `zbus` 6.1, so the build links both. The process runs OpenGL for mpv and Vulkan for RUNE.

## Migration plan

Each phase ends with its gate. A failed gate stops the migration, and the Qt build stays.

### Phase 0: video spike (time box: 1 week)

Build a standalone crate outside the workspace, in `spikes/rune-mpv/`:

1. Start a libmpv render thread with a headless OpenGL context.
2. Render each frame into 3 linear ARGB8888 dmabufs and hand them to RUNE with `push_dmabuf` into a `NativeSurface`.
3. Draw one `backdrop_blur` panel over the video.
4. Show the same surface in a mini-player element, and swap between the two.
5. Render the `ToggleOn` scene with `--snap` and compare it with `tools/visual-diff`.

**Gate (Arc B580, KDE Wayland and X11, VA-API decoding):**

- 5-minute runs of 4K60 HEVC, 4K60 AV1 and 1080p120 H.264: `frame-drop-count` = 0 and `vo-delayed-frame-count` = 0.
- Process CPU stays within 2 points of the Qt build (about 10 % of one core).
- No black frame under the blurred panel or during the player and mini-player swap.
- The `ToggleOn` snapshot passes `visual-diff` at ΔE00 2.3 and 0.5 %.
- Orca reads one focused button, and fractional scaling at 125 % draws sharp text.

### Phase 1: decision (the maintainer)

- Reopen D-002 and D-009 with the spike evidence. D-004 (minimum Qt version) ends.
- Accept a pinned RUNE revision as an exception to D-013, and raise `rust-version` to 1.99.1.
- Accept Vulkan as a requirement, and record it in REQUIREMENTS.md.
- Confirm a look for the color dialog, or keep color wells without a dialog.

### Phase 2: foundation

1. Add a `vlc2-ui` crate for RUNE views. `vlc2-core`, `vlc2-library`, `vlc2-settings` and `vlc2-desktop` do not change.
2. Replace the 4 `qtbridge` objects (`player`, `library`, `settings`, `context`, about 2,700 lines) with one application state and its handlers. Drain `PlayerEvent` from a channel in `poll`. Use `Live` / `LiveText` for position and time, so views do not run again on each tick.
3. Port the theme tokens (`Theme.qml`), the nine accents, light and dark, and the bundled fonts.
4. Move `tests/visual/run.sh` to `--snap`, and `tests/qml` to `Runtime` tests.

**Gate:** the player screen (`Player`, Figma 247:445) passes its visual case and plays a file with the Phase 0 video path.

### Phase 3: screens, in slice order

Port the 101 QML files (about 12,700 lines) to RUNE views, one slice per commit, each with its visual cases:

1. Player shell, control bar, time and volume (S1, S2).
2. Track, queue, chapter, bookmark, playback and settings panels (S2, S8).
3. Music mode (S3).
4. Library, Home, folder browser, mini-player and queue (S4, S5).
5. Settings window (S6).
6. Theming and onboarding (S7).
7. Dialogs, menus, Add Subtitles and Keyboard Shortcuts (S8).

**Gate per slice:** its visual cases pass at the current thresholds, and `python tests/app/run.py` passes the flows that touch it.

### Phase 4: platform

Tray, single instance, file pickers, file drops, MPRIS (no change), screen inhibition (no change), keyboard reach and accessibility names.

**Gate:** `tests/a11y/run.sh`, `tests/mpris/run.sh` and `tests/cli/run.sh` pass.

### Phase 5: remove Qt

Remove `qtbridge`, `vendor/qtbridge-runtime`, the C++ in `crates/vlc2-video`, the QML tree, `tools/qmllint.sh`, `tools/qmllint-types.py` and `tests/qmllint-baseline.txt`. Update AGENTS.md, ARCHITECTURE.md and README.md.

### Phase 6: parity sweep

Run the full visual suite, the corpus, the soak runner, N-001 on the 120 Hz screen and the one-week daily-use trial again.

## If the spike fails

Keep Qt. Look at RUNE again when all 3 of these are true:

1. RUNE has a tagged release.
2. RUNE imports YUV or tiled dmabufs, or has an OpenGL interop path (issue #23 closed).
3. The video `Player` of RUNE itself works on Linux.

## Not verified

- Orca itself. The spike verified the AT-SPI data that Orca reads.
- RUNE on X11 (see the Phase 0 result).
- Whether the D-014 font trap (system Inter 4 used in place of the bundled Inter 3.19) returns through fontconfig.
