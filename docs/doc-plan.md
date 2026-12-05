# Documentation plan

Status: done, 2026-12-05 (approved by the maintainer; result in `docs/agent-ste-report.md`)
Branch: `docs/agent-ste`
Date: 2026-12-05

## Scope

In scope: every Markdown document of the project. The maintainer chose "everything", history logs included.

Out of scope:

- `.agents/` (the maintainer's local skills, ignored by git).
- Generated files: `design/figma/*.json`, `tests/qmllint-baseline.txt`.
- Code comments and QML files.

## Current state

| Metric | Value |
| --- | --- |
| Documents | 20 |
| Prose words | 41,742 |
| Lint errors (no glossary) | 463 |
| Lint warnings (no glossary) | 176 |
| Lint errors (with glossary) | 667 |

## Per-document actions

All paths stay. The greenfield workflow and AGENTS.md refer to the `docs/project/` names, so nothing moves.

| Path | Type | Action | Reason |
| --- | --- | --- | --- |
| `docs/project/VALIDATION.md` | reference (evidence log) | rewrite | 18,542 words, 259 errors. Keep every entry, date, number and command |
| `docs/project/DECISIONS.md` | ADR log | rewrite | 7,934 words. Keep every decision ID, status, date and reopen criterion |
| `docs/project/WORK_ITEMS.md` | reference | rewrite | Sentences up to 220 words |
| `docs/project/TASKS_LIST.md` | reference | rewrite | |
| `docs/design/STATES.md` | reference | rewrite | Sentences up to 55 words |
| `docs/project/ARCHITECTURE.md` | explanation | rewrite | |
| `docs/project/ROADMAP.md` | reference | rewrite | One 122-word sentence |
| `docs/project/STATE.md` | reference | rewrite | Read first by every agent; keep its section names |
| `docs/project/REQUIREMENTS.md` | reference | rewrite | Keep every requirement ID |
| `docs/project/AUDIT_DIMMED.md` | reference | rewrite | |
| `docs/project/RUNE_EVALUATION.md` | explanation | rewrite | Written in near-STE already; light pass |
| `docs/project/BRIEF.md` | explanation | rewrite | |
| `docs/project/GAPS_VLC3.md` | reference | rewrite | Re-share after the change (memory: VLC 3 gap doc) |
| `docs/project/DESIGN_INVENTORY.md` | reference | rewrite | Light pass |
| `docs/project/DISCOVERY.md` | explanation | rewrite | Light pass |
| `docs/upstream/mpv-vaapi-render-api-crash.md` | bug report | rewrite | Keep logs and backtraces byte for byte |
| `docs/project/archive/initial-design-summary.md` | archive | keep | Historical snapshot (answer 3) |
| `README.md` | readme | rewrite | |
| `AGENTS.md` | agent instructions | rewrite | Keep every command, path and rule |
| `tests/app/README.md` | how-to | rewrite | |

## Target structure

No change:

```
README.md
AGENTS.md
docs/
├── terminology.md          (new)
├── doc-plan.md             (new)
├── agent-ste-report.md     (new, at the end)
├── design/STATES.md
├── upstream/
└── project/
    ├── STATE.md, BRIEF.md, DISCOVERY.md, REQUIREMENTS.md, ARCHITECTURE.md
    ├── DECISIONS.md, ROADMAP.md, WORK_ITEMS.md, TASKS_LIST.md, VALIDATION.md
    ├── AUDIT_DIMMED.md, GAPS_VLC3.md, DESIGN_INVENTORY.md, RUNE_EVALUATION.md
    └── archive/
tests/app/README.md
```

## Answers from the maintainer

1. Spelling: American English.
2. The GUI test session: "private KWin session".
3. `archive/initial-design-summary.md`: keep as written.
4. Branch: local `docs/agent-ste`, merged into `master` at the end.

## Not doing

- Changing any command, flag, path, identifier, env var, Figma node ID or decision ID.
- Moving or renaming files.
- Deleting obsolete content. Obsolete content goes to the `Removed` list of the report for the maintainer to decide.
