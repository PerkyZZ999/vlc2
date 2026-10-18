# Project state

- **Name:** VLC v2 (working name, see D-011)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived app with a public release planned; no regulated data.
- **Current phase:** 6 Implement, slice S9 (hardening)
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-10-18

## Authority boundaries
- Agent may decide: stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- Human confirmation required: MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: polish passes (D-030) and the 5-minute perf runs, 2026-10-18

## Open loops
- Q-3 license (D-010): decide before going public.
- Dimmed and inert options: audited in AUDIT_DIMMED.md (88 entries); 12 proposed drops wait for the maintainer; quick wins next.
- Figma SVG + 2x PNG renders are rate-limited until about 2026-10-17; re-run `tools/figma-export.py` then (W-015).
- S1 to S4 demos to the maintainer pending.
- Core tests: one test times out (10 s) in the first `cargo test` run started right after a kwin-mcp GUI session is stopped (seen five times on 2026-10-14, different tests: seek, queue, chapters); 10 runs in a row pass otherwise, also under full CPU load. Suspected: mpv start-up waits on the audio system while the stopped session's services go away. Not a product fault as far as seen; to confirm in S9 (W-010).

## Blockers
- None

## Questions for the maintainer
- None open: per D-020 open design questions are decided and recorded in DECISIONS.md.

## Next action
- S9 hardening, in this order: the rest of W-063 (editable colour wells, info tooltips, remaining dropdown lists), W-027 (subtitle panel rows, crop, presets), W-045 (Favorite, Properties, audio tracks), W-071 / W-072 / W-082 leftovers; then the performance pass at the end at the maintainer's request (2026-10-14): N-001 is not met yet (46 dropped frames in 5 minutes for 4K60 H.264); compare with plain mpv (`VLC2_PERF_PLAYER=mpv`), look at the render loop's timing (`mpv_render_context_report_swap`), a run on a 120 Hz screen, GPU load. Then the one-week daily-use trial with the maintainer. Post-MVP items (L-001 to L-007) wait for the MVP to be accepted.
- Done on 2026-10-15/16: focused controls scroll into view; about thirty more settings rows act; recording (D-026); library menus, Export Playlist, file-URL decoding; Network = stream playlists (D-027); the audio panel's filters and stereo mode; wheel over panels stays off the video.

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
