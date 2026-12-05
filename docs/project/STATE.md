# Project state

- **Name:** VLC v2 (working name, see D-011)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived app with a public release planned; no regulated data.
- **Current phase:** 6 Implement, slice S9 (hardening)
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-12-05 (audit after D-071; code formatted, docs aligned)

## Authority boundaries
- Agent may decide: stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- Human confirmation required: MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: Fixture corpus and a startup stall in the sealed sessions, 2026-10-23

## Open loops
- Q-3 license (D-010): decide before going public.
- Dimmed and inert options: historical audit in AUDIT_DIMMED.md (88 entries); three quick-win batches are implemented. The remaining small items come first; 12 proposed drops still wait for the maintainer. Audit counts describe the original snapshot, not the remaining total.
- S1 to S4 demos to the maintainer pending.
- Core-test history: the flaky queue test was fixed on 2026-10-16 by waiting for mpv to load the first file before jumping (VALIDATION.md). A separate end-of-file timeout occurred once under excessive synthetic CPU load. The current workspace run (`rust-tc quick`, 105 tests) passes; do not treat the old audio-teardown hypothesis as a confirmed cause.

## Blockers
- None

## Questions for the maintainer
- None open (D-062: zero-copy decoding stays; the upstream report draft waits for the maintainer to file it).

## Next action
Earlier entries of this log are in DECISIONS.md (D-034 to D-071) and VALIDATION.md; this section keeps only what is open.
- 2026-12-05 audit: clippy clean, 147 Rust tests pass, `cargo fmt` applied to three spots from the 2026-10-28 commits. The GUI, visual, QML, corpus and a11y suites were last run in the 2026-10-23 sweep (visual 61/61, corpus 18/18, app flows, QML tests, qmllint, `rust-tc doctor`); re-run them before the trial.
- Since that sweep (2026-10-28): the effect sections, presets and leftovers (D-068), Favorites, the collapsed sidebar and playlist tree (D-069), Geometry / Overlay / Advanced (D-070), a second subtitle (D-071, agent assumption: a hover-only check not in Figma, waiting for the maintainer's OK).
- Figma export (W-015) done 2026-12-05: 425 of 425 2x PNGs and 320 of 322 SVGs; Figma has no SVG render for the last two (`no-render.json`). The six panels that had no case are visual cases since 2026-12-05 (67 of 67 pass). Rows that stay drawn and inert (Render, subtitle duration factor and offset) are left as they are.
- The maintainer: light-theme review (W-072), S1 to S4 demos, N-001 on the real 120 Hz screen (`tests/perf/run.sh 300 1080p120-h264` and `1080p120-av1`; the CPU gap to mpv is accepted, D-043), the one-week daily-use trial (N-002), an Orca pass (W-091), media keys and screen inhibition on his Plasma session (D-063, D-067), one X11 pass (N-005), the R-001 manual overlay, filing the upstream VA-API report (D-062), and confirming D-071.
- qmllint fails on the committed tree since the 2026-10-28 commits: `prefer-typed-properties` 147 against a baseline of 121, and 6 `unqualified` in `settings/SettingsWindow.qml`. Fix them; do not raise the baseline.
- D-072 (RUNE in place of Qt) waits for the maintainer. The Phase 0 spike (`spikes/rune-mpv`) did not meet its gate; the recommendation is to reject D-072 and keep Qt (RUNE_EVALUATION.md, Phase 0 result). The docs rewrite (agent-ste) waits for this decision.
- Then phase 7 (license, rename, packaging, publish), all the maintainer's decisions. L-001 to L-007 remain post-MVP; do not promote the larger items just because the audit lists them.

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
