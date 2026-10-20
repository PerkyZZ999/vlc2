# Project state

- **Name:** VLC v2 (working name, see D-011)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived app with a public release planned; no regulated data.
- **Current phase:** 6 Implement, slice S9 (hardening)
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-10-20

## Authority boundaries
- Agent may decide: stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- Human confirmation required: MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: running-app link/playlist attachments and browser grid, 2026-10-20

## Open loops
- Q-3 license (D-010): decide before going public.
- Dimmed and inert options: historical audit in AUDIT_DIMMED.md (88 entries); three quick-win batches are implemented. The remaining small items come first; 12 proposed drops still wait for the maintainer. Audit counts describe the original snapshot, not the remaining total.
- Figma SVG + 2x PNG renders remain rate-limited: the latest successful batch was 100 component SVGs on 2026-10-17; retry after 2026-10-22 (W-015).
- S1 to S4 demos to the maintainer pending.
- Core-test history: the flaky queue test was fixed on 2026-10-16 by waiting for mpv to load the first file before jumping (VALIDATION.md). A separate end-of-file timeout occurred once under excessive synthetic CPU load. The current 81-test workspace run passes; do not treat the old audio-teardown hypothesis as a confirmed cause.

## Blockers
- None

## Questions for the maintainer
- None open: per D-020 open design questions are decided and recorded in DECISIONS.md.

## Next action
- Continue S9's remaining small items in AUDIT_DIMMED.md. Next bounded task: exercise Add File, Use the media library and Start in compact mode in a running app; their implementation records still have GUI verification gaps. From Link / playlist attachments and browser Grid View now have a repeatable running-app harness (`python tests/app/run.py`); the Stereo Mode speaker test and focused seek / volume controls are verified too. The browser Grid View, Add File, Use the media library, Start in compact mode, From Link, To This Playlist, show minor warnings, log format, keyboard seek and volume, editable colour wells, info tooltips, crop, external audio tracks, queue sorting, About, folder Info and playlist Properties are already implemented.
- Keep the final performance pass at the end, as the maintainer requested (2026-10-14). N-001 remains unaccepted: repeat the 5-minute H.264 and AV1 runs on a quiet GPU (their last runs overlapped GUI tests), compare plain mpv and VLC, measure GPU load and visible overlays, and validate 1080p120 on the maintainer's real 120 Hz screen. Latest recorded 4K60 CPU: VLC2 11–18 % of one core versus VLC 3–5 %; zero drops alone would not satisfy N-001.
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
