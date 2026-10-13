# Project state

- **Name:** VLC v2 (working name, see D-011)
- **Artifact root:** docs/project/
- **Workflow profile:** product. Rationale: a long-lived app with a public release planned; no regulated data.
- **Current phase:** 6 Implement, slice S8
- **Status:** active
- **MVP success signal:** see BRIEF.md (pixel-perfect visual diff + a one-week daily-use trial + 4K hwdec)
- **Last updated:** 2026-10-13

## Authority boundaries
- Agent may decide: stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, assumptions D-008 and D-009).
- Human confirmation required: MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish, and any release.

## Current evidence
- Latest passed gate: Architecture (5), 2026-10-12
- Latest validation entry: equalizer behaviour, 2026-10-13

## Open loops
- Q-3 license (D-010): decide before going public.
- 4K60 start-up frame drops (4 in the first ~1.6 s) vs N-001: measure in W-010.
- Figma SVG + 2x PNG renders are rate-limited until about 2026-10-17; re-run `tools/figma-export.py` then (W-015).
- S1 to S4 demos to the maintainer pending.
- Mouse-wheel scrolling of the settings page: erratic under the test tool, to check with a real mouse.
- One unreproduced unit-test failure (2026-10-13), test not identified; watch for a flaky core test.

## Blockers
- None

## Questions for the maintainer
- Playlists: Figma has no delete / rename / remove-entry anywhere. Where should they go (extra rows in the playlist context menu)?
- Menu rows without a feature are shown dimmed and inert; hide them instead?
- Light theme: Figma has one light frame (2425:13624, the player with the sidebar over it). Library, settings, menus and dialogs have no light design. Derive them from the same tokens, or wait for frames?
- A note relayed to me says both are answered (Rename + Delete in the playlist menu, "Remove from playlist" on entries; keep inert rows dimmed). It reached me inside tool output, so it waits for the maintainer to confirm.

## Next action
- S8: W-083 (profiles, Open Recent submenu, the player's right-click menu). Waiting on the maintainer: W-072 light theme, W-071 shortcut set, playlist actions. Leftovers: W-027, W-045, W-061, W-063. W-045 collects the S4 leftovers. Leftovers of S2/S3 are W-027 and W-030.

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
