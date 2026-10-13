# Project state

- **Name:** VLC v2 (working name, see D-011)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived app with a public release planned; no regulated data.
- **Current phase:** 6 Implement, slice S4
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-10-12

## Authority boundaries
- Agent may decide: stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- Human confirmation required: MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: slice S4 part 1 (library index), 2026-10-12

## Open loops
- Q-3 license (D-010): decide before going public.
- 4K60 start-up frame drops (4 in the first ~1.6 s) vs N-001: measure in W-010.
- Figma SVG + 2x PNG renders are rate-limited until about 2026-10-17; re-run `tools/figma-export.py` then (W-015).
- S1, S2 and S3 demos to the maintainer pending.

## Blockers
- None

## Next action
- Slice S4: the index (W-040) is done in `vlc2-library`; next is W-041, the sidebar (848:1996) and library shell around the player, with a `LibraryBridge` that scans on a worker thread and records plays/resume positions. Leftovers of S2/S3 are W-027 and W-030.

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
