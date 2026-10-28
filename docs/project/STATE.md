# Project state

- **Name:** VLC v2 (working name, see D-011)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived app with a public release planned; no regulated data.
- **Current phase:** 6 Implement, slice S9 (hardening)
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-10-28 (D-069)

## Authority boundaries
- Agent may decide: stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- Human confirmation required: MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: Fixture corpus and a startup stall in the sealed sessions, 2026-10-23

## Open loops
- Q-3 license (D-010): decide before going public.
- Dimmed and inert options: historical audit in AUDIT_DIMMED.md (88 entries); three quick-win batches are implemented. The remaining small items come first; 12 proposed drops still wait for the maintainer. Audit counts describe the original snapshot, not the remaining total.
- Figma SVG + 2x PNG renders remain rate-limited: the latest successful batch was 100 component SVGs on 2026-10-17; retry after 2026-10-22 (W-015).
- S1 to S4 demos to the maintainer pending.
- Core-test history: the flaky queue test was fixed on 2026-10-16 by waiting for mpv to load the first file before jumping (VALIDATION.md). A separate end-of-file timeout occurred once under excessive synthetic CPU load. The current workspace run (`rust-tc quick`, 105 tests) passes; do not treat the old audio-teardown hypothesis as a confirmed cause.

## Blockers
- None

## Questions for the maintainer
- None open (D-062: zero-copy decoding stays; the upstream report draft waits for the maintainer to file it).

## Next action
- 2026-10-28 later (D-069): Favorites opens from the Home heading into the library browser, the sidebar collapses to the player's icon rail, and an open playlist can be shown as a tree. The Figma library screens still pass.
- 2026-10-28: the seven effect sections open (D-068). Essential, the equalizer, the compressor and edge crop apply; Colors, Spatializer and Stereo Widener do not add a filter. Also in: panel presets, profile rename/delete, profile switch resetting options the new profile never stored, playlist Move Up/Down, a playlist picture, bookmark rename, streams in Recent. W-015 got to 296 of 322 SVGs and is rate-limited again (about 280545 s from 2026-10-28 07:11 UTC, so after about 2026-10-31 13:00 UTC); 2× PNGs are still 100 of 325. What remains for the agent is that export, and running-app checks for the file dialogs. The rest below is still the maintainer's.
- The audit's S items are done. Since 2026-10-20 also: Show Statistics, the four system-log rows (D-034), the track-change popup (D-035) and single-window mode (D-036). Log details (D-038), Deinterlacing method (D-039) and album / track / disc sorting (D-040) are done. Thumbnails while scrubbing (D-042) too. Pause when another app uses audio (D-041) too. The maintainer decided (D-037): drops dimmed with reasons (done); confirmation dialogs reuse DialogFrame; the tray uses the desktop's menu; playlist tree and subtitle marks wait for Figma; a `.desktop` entry for "Apply to files opened from the file manager", and the large L items.
- Keep the final performance pass at the end, as the maintainer requested (2026-10-14). N-001 remains unaccepted: repeat the 5-minute H.264 and AV1 runs on a quiet GPU (their last runs overlapped GUI tests), compare plain mpv and VLC, measure GPU load and visible overlays, and validate 1080p120 on the maintainer's real 120 Hz screen. 2026-10-21 quiet-GPU 5-minute runs (VALIDATION.md): VLC2 10–11 % CPU vs mpv 5–6 % and VLC 4 % (H.264; VLC cannot play the AV1 clip in real time); VLC2 drops one ~45-frame burst in some runs, mpv none. Cause: per-frame Qt main-thread scene sync in the QQuickFramebufferObject path; fixing it means the D-009 render-path question (QQuickRhiItem), which needs the maintainer's decision. Later on 10-21: the drops were a 5 s library refresh, fixed in cd266e6 (0 and 1 drop per 5 min). A QQuickRhiItem trial gave no CPU gain and was not merged (D-043, branch rhi-video-item). The maintainer (10-21): the CPU gap versus mpv (about 5 % of one core) is accepted and not chased further; rhi-video-item stays as an unmerged reference branch. The quiet progress save is guarded by an app-flow check in tests/app/Settings.qml. N-001 now waits only on the maintainer validating 1080p120 on his real 120 Hz screen (`tests/perf/run.sh 300 1080p120-h264` and `1080p120-av1`).
- 2026-10-21 roadmap pass: four working settings no longer say "Not available yet"; a desktop entry (`packaging/vlc2.desktop`, installed by hand as README says); the HTTP proxy password joins the user named in the proxy address. Waiting on the maintainer: what "Apply to files opened from the file manager" should do (VLC 3 meaning: use one window for file-manager launches even with "Only allow one VLC window" off) and whether its row, drawn dimmed in Figma, turns on with it; "Show window decorations", "Play video inside main window" and "Collect playback statistics" need a look or meaning not in Figma; confirmation dialogs and the tray need his OK on their look (D-037). Figma re-export (W-015) from 2026-10-22.
- 2026-10-21 later: "Apply to files opened from the file manager" works as in VLC 3 (D-044). `tests/a11y/run.sh` reads the player over AT-SPI (N-004); it found and fixed two playback-panel dropdowns named by their value. Waiting on the maintainer: the first-run folder field is empty without a Videos folder (proposal: fall back to the home folder); an Orca listening pass on his desktop.
- 2026-10-22: Favorites (D-048), confirmation and error dialogs (D-049), the tray on a QApplication (D-050), Spatial audio after VLC 3 (D-051) and the Visualizer (D-052), both choosing filters from the linked libavfilter; pitch shift only where libavfilter has rubberband (D-053); folder artwork for music (D-054). W-015: 198 of 322 SVGs and 100 of 325 2x PNGs; Figma's images endpoint is rate-limited again until about 2026-10-26 18:00.
- 2026-10-22 later: after the 16:41 portal incident the GUI tests run sealed from the desktop (c666f48), the app honors VLC2_AO, and it ends without libc's exit handlers, which crashed a still-running render thread (D-055). The add-ons list says "None installed" (W-061). Next: Open Disc, Capture Device and the playback panel's Audio Visualizer dropdown.
- 2026-10-23: the playback panel's Audio Visualizer (D-058) and Show Subtitle Timeline on Seekbar (D-059, Figma "sub timeline" 3744:12361) work, so the panel has no inert rows left. S9 sweep: visual 61/61, corpus 18/18 (twice), app flows, QML tests, qmllint, `rust-tc quick` 136/136 and `rust-tc doctor` pass. Found and fixed: a stall in mpv's PipeWire device probe when no PipeWire server runs (1 test launch in 30); the same may hit PulseAudio-only systems (VALIDATION.md). Figma's images endpoint is rate-limited until about 2026-10-26 18:00 (W-015); retry then, not earlier. What is left for the agent needs the maintainer: the video "waveform" control bar (W-030) has no switch in Figma outside Customize Player (L-001, post-MVP).
- 2026-10-23 later: PipeWire probe guard (D-060), the video waveform bar waits for Customize Player (D-061), zero-copy decoding stays despite a rare Intel driver crash on rapid file switches (D-062, upstream draft in docs/upstream). Soak runner `tests/soak/run.sh`; scrubbing, 30-minute 4K playback and the release binary checked (VALIDATION.md). The agent's queue is empty apart from W-015 after 2026-10-26 18:00; the rest is the maintainer's (below).
- Then: The maintainer's light-theme review (W-072), pending slice demos and the one-week daily-use trial. L-001 to L-007 remain post-MVP; do not promote the larger items just because the audit lists them.
- The 2026-10-18 continuation preserved and completed the inherited uncommitted quick-win batch. Acceptance evidence and tooling limitations are in VALIDATION.md; D-031 records the derived sheets and sort menu. Later the same day: seek bars and the volume meter move from the keyboard. On 2026-10-19: the speaker test plays through the configured output and filters without replacing media; keyboard seek / volume were exercised, and merely hovering the seek bar no longer seeks. On 2026-10-20: link downloads run asynchronously, preserve their names for playlist matching and survive Save; cancellation discards late results. Grid playback, both themes and preference persistence were exercised, and a startup preference binding loop was fixed (D-033).

## Slices
See ROADMAP.md (S0–S9).

## Phase checklist
- [x] 0 Intake
- [x] 1 Idea
- [x] 2 Discovery
- [x] 3 Spec
- [x] 4 Decision lock
- [x] 5 Architecture
- [ ] 6 Implement
- [ ] 7 Release
- [ ] 8 Observe
