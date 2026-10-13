# Work items (current slice)

## Current slice
S2 — Full player controls

## Queue
- [x] W-020 — (the nine Figma defaults plus seek/volume/mute; next/previous/next-program wait for W-026) Keyboard shortcuts from the `Keyboard Shortcuts` screen (2437:14832): shortcut map in `vlc2-settings`, bound in QML
- [x] W-021 — (fullscreen is immersive: frame fills the window, bars float and hide after 3 s; backdrop blur under the bars not done yet) Hide-UI mode + auto-hide of the bars (`Player - hide UI` 3328:11554)
- [ ] W-022 — Audio and subtitle track menus; external subtitle file
- [x] W-023 — Current Time / Duration states (1904:7238, 1905:7312): hover, click-to-edit seek, remaining time
- [x] W-024 — (first dropped URL opens; not yet exercised by a test, kwin-mcp cannot drag files in) Drag-and-drop of files onto the player
- [ ] W-025 — Open network stream dialog (6216:13614)
- [x] W-026 — Previous / next on mpv's own play queue; several CLI arguments or dropped files queue up

## Carried over
- [ ] W-006 — Accent preset hex values and light-theme tokens from the export into `Theme.qml` (S7)
- [ ] W-010 — Perf harness (N-001): pinned test media, VLC side-by-side, 4K60 start-up drops (S9)
- [ ] W-014 — Text weight: Qt glyphs carry ~10 % more ink than Figma's (Skia) for light text on dark; screens pass R-001 but small text-only components are borderline. Try a coverage-gamma shader on the `UiText` layer
- [ ] W-015 — Re-run `tools/figma-export.py` after the rate limit lifts (~2026-10-17) for SVGs and 2x PNGs

## Done (recent)
- [x] S1 — player screen `PlayerScreen` (top bar, control bar, video frame) matches 247:445; frameless window with move/resize/minimize/maximize/fullscreen/close; play/pause, seek, time, volume, mute
- [x] W-007 — `docs/design/STATES.md`
- [x] W-013 — GUI tests run in a private KWin session (`tools/headless.sh`)
- [x] S0 — toolchain, workspace, visual-diff harness, Figma export, zero-copy VA-API
