# Work items (current slice)

## Current slice
S0 — Toolchain and foundations on the maintainer's machine

## Queue
- [ ] W-001 — Inventory the device toolchain: rustc, `qmake6 -query QT_VERSION` (≥ 6.10), Qt private headers, mpv/libmpv version, g++/clang, GPU driver, Wayland session (D-004)
- [ ] W-002 — Build and run `spikes/qtbridge-mpv` on the device with a real file; confirm correct colours, `hwdec-current`, no deadlock (VALIDATION follow-up)
- [ ] W-003 — `git init` locally, `.gitignore`, first commit of docs + spike (D-006)
- [ ] W-004 — Create the workspace skeleton (5 crates per ARCHITECTURE); move the cleaned video item into `vlc2-video`; `cargo build` + `cargo test` pass
- [ ] W-005 — `tools/visual-diff` + `vlc2-app --screenshot`; prove it on one component (`Toggle` 536:1014) against its Figma export
- [ ] W-006 — Extract typography (font families, sizes, weights) and the accent preset hex values from Figma into `Theme.qml`; bundle the fonts
- [ ] W-007 — `docs/design/STATES.md` skeleton with the state token rules (D-012)

## Done (recent)
- [x] Spike in the cloud sandbox (VALIDATION 2026-10-12)
