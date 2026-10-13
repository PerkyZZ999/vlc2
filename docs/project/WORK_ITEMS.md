# Work items (current slice)

## Current slice
S0 — Toolchain and foundations on the maintainer's machine

## Queue
- [x] W-001 — Inventory the device toolchain: rustc, `qmake6 -query QT_VERSION` (≥ 6.10), Qt private headers, mpv/libmpv version, g++/clang, GPU driver, Wayland session (D-004)
- [x] W-002 — Build and run `spikes/qtbridge-mpv` on the device with a real file; confirm correct colours, `hwdec-current`, no deadlock (VALIDATION follow-up)
- [x] W-003 — `git init` locally, `.gitignore`, first commit of docs + spike (D-006)
- [x] W-004 — Create the workspace skeleton (5 crates per ARCHITECTURE); move the cleaned video item into `vlc2-video`; `cargo build` + `cargo test` pass (cloud build 2026-10-12; device build pending)
- [x] W-005 — `tools/visual-diff` + `vlc2 --scene X --screenshot`; proven on `Toggle` 536:1014 (both variants PASS, see VALIDATION). Runner: `tests/visual/run.sh`
- [ ] W-006 — (Inter 4.1 bundled, `UiText` matches Figma text placement; accents + sizes still to extract from the export) Extract typography (font families, sizes, weights) and the accent preset hex values from Figma into `Theme.qml`; bundle the fonts
- [ ] W-007 — `docs/design/STATES.md` skeleton with the state token rules (D-012)
- [x] W-008 — (verified on device 2026-10-12: `hwdec-current=vaapi`, see VALIDATION) Zero-copy VA-API: pass `MPV_RENDER_PARAM_WL_DISPLAY` (Wayland) / `MPV_RENDER_PARAM_X11_DISPLAY` (X11) to the render context so mpv uses direct `vaapi` instead of `vaapi-copy` (N-001)
- [x] W-009 — Production video item keeps the `setlocale(LC_NUMERIC, "C")` guard, called before any mpv handle is created (in `vlc2-core`, before `Mpv::new`)

- [ ] W-010 — Perf harness (N-001). Test media: `tools/fetch-test-media.sh` downloads a pinned set from test-videos.co.uk (Big Buck Bunny + Jellyfish, H.264/H.265/VP9/AV1, 360p–1080p) into `tests/media/` (git-ignored) with sha256 pinned on first fetch; the same files feed VLC and VLC v2. test-videos.co.uk tops out at 1080p and doesn't list 120 fps, so 4K60 comes from Blender's official `bbb_sunflower_2160p_60fps` and 1080p120 is derived from it with a pinned ffmpeg command. Run both players with stats: `frame-drop-count`, `vo-delayed-frame-count`, CPU/GPU %.
- [x] W-011 — (done except 322 SVGs + 325 2x PNGs, rate-limited until ~2026-10-17; re-run the script then) Figma export: `tools/figma-export.py` (REST API, token from `FIGMA_KEY` in `~/.env`) writes `design/figma/{file.json,index.json,png/}`; the Figma MCP Starter limit (20 calls/month) is used up for October
- [x] W-012 — Move development onto the device: workspace lives in `<repo>`, builds and tests run there

- [x] W-013 — GUI tests run in a private KWin session (`tools/headless.sh`); `tests/visual/run.sh` and `tools/hwdec-check.sh` wrap themselves

## Done (recent)
- [x] Spike in the cloud sandbox (VALIDATION 2026-10-12)
