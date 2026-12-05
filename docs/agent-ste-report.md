# Agent-STE rewrite report

Date: 2026-12-05
Branch: `docs/agent-ste`
Scope: every Markdown document of the project (`docs/doc-plan.md`), except `docs/project/archive/` and `.agents/`

## Result

| Metric | Before | After |
| --- | ---: | ---: |
| Documents rewritten | - | 19 |
| Prose words (all documents) | 41,742 | 45,424 |
| Lint errors, with the glossary | 667 | 0 |
| Lint warnings, with the glossary | 176 | 68 |
| Longest sentence, words | 220 | 33 (the archive, not rewritten) |

Glossary: `docs/terminology.md`, 27 canonical terms, 44 banned variants. Spelling is American English (the maintainer, 2026-12-05).

The word count went up by 9 %, not down. Long run-on lines became short sentences with a named actor, and lists of facts became nested lists. A script compared every rewritten document with its original (`697e352`). No inline code span, ID, Figma node ID, date, number with a unit or URL is missing. The only tokens removed are the stale facts listed under "Corrected from the code".

## Corrected from the code

The rewrite found these claims false against the repository. The documents now state what the code does.

| Document | Old claim | Now |
| --- | --- | --- |
| `ARCHITECTURE.md` | Bridges `ThemeBridge`, `ShortcutsBridge`, `LibraryModels` (QListModel) | `PlayerBridge`, `LibraryBridge`, `SettingsBridge`, `AppContext` |
| `ARCHITECTURE.md` | The event thread invokes `applyEvent`; the scanner invokes `libraryChanged` | `pumpEvents`; `scanFinished` and `thumbnailsReady`, then `LibraryBridge.revision` |
| `ARCHITECTURE.md` | Layout with `assets/`, `tests/visual/reference/`, `masks/`, `notify` | Real layout: `crates/vlc2-app/fonts/`, `design/figma/`, `tests/visual/figma/`, `vlc2-desktop`, `vendor/`, `packaging/` |
| `ARCHITECTURE.md` | `vlc2-app --screenshot <screen> --theme <dark\|light> --out x.png` | `vlc2 --scene … --scene-background … --fixtures … --screenshot x.png`, `--light`; limits per visual case |
| `AGENTS.md`, `ARCHITECTURE.md` | Debug env `VLC2_MSG` | The app does not read it. Added `VLC2_LOG` and `VLC2_QML_DIR`, which it reads |
| `AGENTS.md` | Test list without `tests/a11y/run.sh` | Added |
| `README.md`, `DISCOVERY.md` | Rust 1.88 | `rust-version = "1.89"` |
| `DESIGN_INVENTORY.md` | Light values, accent hex values and fonts "not extracted" | Kept, each with a "Resolved later" note (`Theme.qml`, D-014, D-016) |
| `WORK_ITEMS.md`, `TASKS_LIST.md`, `ROADMAP.md` | W-071, W-082, W-083 and the Figma export still open | Done, as their own entries record |

## Needs a human

No `<!-- UNVERIFIED -->` marker is left in the suite.

These wordings needed an interpretation. Check them if the original meaning was different:

- `DECISIONS.md` D-001: `libmpv is usually GPL` is now "GPL in its default build".
- `DECISIONS.md` D-064 and `GAPS_VLC3.md`: "session" (outside the GUI-test sense) is now "the whole run" or "until the app closes".
- `DECISIONS.md` D-065 and `WORK_ITEMS.md`: Figma's `file browser` key L is now the `toggle_library` action (Figma's `Show / Hide File Browser`).
- `AUDIT_DIMMED.md`: "most L items need an account" now names the 3 that do (OpenSubtitles, online titles, Last.fm). `several days` is now "more than 2 days".

## Deleted after the rewrite

The maintainer approved every proposed deletion on 2026-12-05. Later entries supersede the removed text.

| Document | Removed | Reason |
| --- | --- | --- |
| `VALIDATION.md` | "Crop, not built (2026-10-16)" | "Crop (2026-10-17)" builds it |
| `VALIDATION.md` | "Slice S9: 5-minute 4K60 runs (2026-10-14)" | The correction entry of the same day voids its figures. The correction now says that the entry is removed |
| `VALIDATION.md` | W-015 waits in the S0, "Chapters tab", "Bookmarks tab", "Playback panel" and settings panel entries, and the "export is still short" line | The 2026-12-05 entries record the export and the 6 panel visual cases |
| `VALIDATION.md` | "The queue button does nothing yet (W-051)" | W-051 is done. "No unit tests yet" no longer occurs |
| `DECISIONS.md` | D-048 Unit C3: Favorites "opens nothing yet" | Now points to the Favorites browser of D-069 |
| `DECISIONS.md` | The crate name `vlc2-mpris` in D-063 | The entry names the module `mpris` of `vlc2-desktop` (D-067) |
| `WORK_ITEMS.md` | "Not yet" notes in W-020, W-021, W-022, W-025; W-083 "Left: renaming and deleting profiles" | Checked in the code. Kept, because still true: next program (`X`) has no action (W-020), no drop test (W-024), no dialog shadow (W-025), untested file dialog (W-022) |
| `DESIGN_INVENTORY.md` | The empty Slice column | Phase 5 never filled it in |
| `AUDIT_DIMMED.md` | "done" marks in the snapshot tables (D-040, D-041, D-042, media role) | The tables again show the original audit text of 2026-10-18. D-040 to D-042 joined "Done since the audit" |

## Accepted warnings

| Rule | Count | Justification |
| --- | ---: | --- |
| AS-8.5 long heading | 56 | Dated log headings with IDs (`## D-0NN — … (date)`); the text is the anchor, and the upstream issue title must stay |
| AS-4.2 long description sentence | 43 | Mostly table-like lists of names, flags or Figma nodes in one sentence |
| AS-1.7 vague quantifier | 3 | The source gives no count ("matches to a few pixels"); no number was invented |
| AS-8.7 arrow in prose | 2 | Quoted VLC 3 menu paths ("Open Media → Disc") |
| AS-4.4 sentence-initial "It" | 1 | The maintainer's quoted words in D-030 |
| Other (AS-1.10, AS-3.1, AS-2.1, AS-3.5) | info | Possessive "'s" counted as a contraction; passives in Status lines and fixed domain phrases |

## Not touched

| Path | Reason |
| --- | --- |
| `docs/project/archive/initial-design-summary.md` | Historical snapshot (the maintainer, 2026-12-05) |
| `.agents/` | The maintainer's local skills, ignored by git |
| Code comments, QML, generated files | Out of scope |

## Linter limits found

- `load_glossary` reads every table row and every line with a colon as "canonical: banned variants". `docs/terminology.md` keeps the overloaded terms and abbreviations as lists without colons for that reason.
- The sentence splitter treats words that end in "st.", "ms." or "ver." ("first.", "items.", "server.") as abbreviations and joins two sentences.
- UI labels in quotes count as prose. The suite writes the labels that contain a banned variant as code (`Use the media library`, `Show Preferences`).

## Follow-up

1. Done: `docs/agent-ste` is merged into `master`.
2. Done: the deletions above (2026-12-05).
3. Run the linter before each docs commit: `python3 .agents/skills/agent-ste/scripts/agent_ste_lint.py --glossary docs/terminology.md README.md AGENTS.md tests/app/README.md docs/*.md docs/design docs/upstream docs/project/*.md`.
