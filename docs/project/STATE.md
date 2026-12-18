# Project state

- **Name:** MediaCone (D-076)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived desktop app with no regulated data.
- **Current phase:** phase 6 Implement, slice S9 (hardening)
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-12-18 (GitHub repository rename)

## Authority boundaries
- The agent may decide: stack-local, reversible details that agree with the locked decisions (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- The maintainer must confirm: the MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: "GitHub repository rename", 2026-12-18
- The maintainer approved [MediaCone v0.1.0](https://github.com/PerkyZZ999/MediaCone/releases/tag/v0.1.0) as an early Linux release (D-076) and confirmed GPL-3.0-or-later (D-010). The executable and data locations still use `vlc2`.

## Open loops
- Dimmed and inert options: AUDIT_DIMMED.md holds the historical audit (88 entries). The project implemented 3 quick-win batches. The remaining small items come first. 12 proposed drops still wait for the maintainer. The audit counts describe the original snapshot, not the remaining total.
- The S1 to S4 demos to the maintainer are pending.
- See VALIDATION.md for earlier queue and seek timing failures. The seek test now waits for mpv to finish the absolute seek before issuing a relative seek.

## Blockers
- None

## Questions for the maintainer
- None open. D-062: zero-copy decoding stays. The draft of the upstream report waits for the maintainer to file it.

## Next action
Earlier decisions and checks are in DECISIONS.md (through D-077) and VALIDATION.md.
- The 2026-12-17 pass covered the workspace, QML, app flows, visuals, CLI and MPRIS. The generated corpus also passed. The packaged player passed the automated AT-SPI check on 2026-12-18.
- The backend pass (D-075) preserved the application QML and C++ renderer. The local scan benchmark covers metadata probes. N-001 and the daily-use trial remain open.
- The following changes arrived after the October sweep.
  - The effect sections, presets and leftovers (D-068).
  - Favorites, the collapsed sidebar and the playlist tree (D-069).
  - Geometry / Overlay / Advanced (D-070).
  - A second subtitle (D-071). Agent assumption: a hover-only checkmark that is not in Figma. D-071 waits for the OK of the maintainer.
- Figma export (W-015) done 2026-12-05: 425 of 425 2x PNGs and 320 of 322 SVGs. Figma has no SVG render for the last 2 (`no-render.json`). Since 2026-12-05, the 6 panels that had no visual case have one (67 of 67 pass). The rows Render, subtitle duration factor and offset stay drawn and inert. Leave these rows as they are.
- Open items for the maintainer:
  - The light-theme review (W-072).
  - The S1 to S4 demos.
  - N-001 on the real 120 Hz screen (`tests/perf/run.sh 300 1080p120-h264` and `1080p120-av1`). D-043 accepts the CPU gap to mpv.
  - The one-week daily-use trial (N-002).
  - An Orca pass (W-091).
  - Media keys and screen inhibition on his Plasma desktop (D-063, D-067).
  - One X11 pass (N-005).
  - The R-001 manual overlay.
  - The upstream VA-API report (D-062): The maintainer files it.
  - The confirmation of D-071.
- The qmllint baseline is now 114 typed-property findings and 10 missing-property findings. Keep lowering it as bindings become more specific.
- The dependency refresh includes rusqlite 0.44 and walkdir 3.1.1. Cargo reported no further updates for the workspace on 2026-12-17.
- Rust now applies player preferences, handles playback requests, sorts queues and saves panel presets (D-074). Both library views use LibraryNavigation.qml. Further view splitting and the app flow step lists (T3) remain separate cleanup work.
- The maintainer rejected D-072 (RUNE in place of Qt). The Phase 0 spike (`spikes/rune-mpv`) did not meet its gate, so Qt stays (RUNE_EVALUATION.md, Phase 0 result). The Agent-STE docs rewrite is merged into `master` (`docs/agent-ste-report.md`); the glossary is `docs/terminology.md`.
- Phase 7 for the full MVP still requires maintainer approval. The early v0.1.0 release leaves the remaining S9 checks open. L-001 to L-007 remain post-MVP. Do not promote the larger items only because the audit lists them.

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
