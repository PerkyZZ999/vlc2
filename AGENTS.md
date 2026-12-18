# AGENTS.md

## Project overview

VLC v2 is a Rust desktop media player that implements the Figma `VLC Redesign (Community)` exactly. Read `docs/project/STATE.md` first. `STATE.md` holds the current phase (phase 6 Implement, slice S9), the open loops, the next action and the authority boundaries. The other project docs are in `docs/project/` (BRIEF, REQUIREMENTS, ARCHITECTURE, DECISIONS, ROADMAP, WORK_ITEMS, VALIDATION, AUDIT_DIMMED) and `docs/design/STATES.md`.

The keywords MUST, MUST NOT and MAY in this file are to be interpreted as described in RFC 2119.

Stack: Rust 2024 workspace (rust-version 1.89), libmpv through `libmpv2`, Qt 6 QML through `qtbridge`, SQLite through `rusqlite`, TOML settings, `tracing` logs. The MVP supports Linux only.

| Crate | Role | Rules |
|---|---|---|
| `vlc2-core` | owns the `Mpv`, typed commands, `PlayerEvent` stream from an event thread | no Qt |
| `vlc2-library` | scanner, SQLite DB, thumbnails, history/resume, playlists | no Qt |
| `vlc2-settings` | settings, defaults, migrations, shortcut map | no Qt |
| `vlc2-desktop` | D-Bus (zbus): MPRIS2 for media keys and desktop media controls, sleep and screen inhibition | no Qt |
| `vlc2-video` | C++ `MpvVideoItem` (QQuickFramebufferObject), OpenGL backend (D-009) | the only C++ |
| `vlc2-app` | `vlc2` binary, qtbridge QObjects, QML in `crates/vlc2-app/qml/Vlc2/Ui` | the only crate that touches qtbridge |
| `tools/visual-diff` | screenshot vs Figma comparison | |

## House rules

- **Figma is the source of truth (D-007).** Every screen and component MUST match its Figma frame. You MUST NOT add UI that is not in Figma. Missing states follow `docs/design/STATES.md` (D-012). New UI outside Figma MUST have the maintainer's confirmation.
- **Logic lives in Rust (D-003).** QML holds views only, with no business logic in JS. C++ MUST stay in `crates/vlc2-video/cpp/`.
- **GitHub (D-006, D-077).** Keep the existing remote for `PerkyZZ999/MediaCone`. Push or publish a release only with maintainer authorization.
- **Authority boundaries (STATE.md).** You MAY decide stack-local, reversible details that agree with the locked decisions: crate layout, internal APIs, test tooling, D-008/D-009. The maintainer MUST confirm the MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish and any release.
- Use the latest dependency versions (D-013). You MUST NOT reopen a locked decision unless it meets its reopen criteria.
- Record new decisions in `DECISIONS.md` and evidence in `VALIDATION.md`. When the project state changes, update `STATE.md`.
- Keep the final performance pass (N-001) for the end of S9.

## Setup

The build needs these system dependencies:

- System Qt ≥ 6.10 with private headers, with `qmake6` on `PATH`.
- System libmpv.
- A C++ toolchain (D-004).
- GUI tests also need `kwin_wayland`, `dbus-run-session`, ffmpeg, socat, Python 3 and curl.
- Debug env: `VLC2_HWDEC`, `VLC2_AO`, `VLC2_MPV_IPC` (mpv JSON IPC socket), `VLC2_LOG` (`tracing` filter, default `info`), `VLC2_QML_DIR` (load QML from a folder).
- Data: `~/.config/vlc2/settings.toml`, `~/.local/share/vlc2/library.db`.

## Build and run

- `cargo build --workspace`
- `cargo run -p vlc2-app -- <file>` (the binary is `target/debug/vlc2`)
- On the maintainer's machine, wrap heavy builds as `systemd-run --user --wait --pipe -p MemoryMax=8G -p MemorySwapMax=0 -- cargo build --workspace`.

## Testing

Each test command and what it covers:

- `cargo test --workspace`: unit tests plus vlc2-core integration tests with real libmpv. To run one test, use `cargo test -p vlc2-core --lib <name>`.
- `tests/qml/run.sh`: QML unit tests (`tests/qml/tst_*.qml`) with `qmltestrunner`, offscreen.
- `tests/visual/run.sh [scene-filter]`: renders the scenes in `tests/visual/cases.txt` and compares them with their Figma references through `visual-diff` (R-001).
- `python tests/app/run.py`: app flows with isolated data and a local HTTP server (see `tests/app/README.md`).
- `tests/corpus/run.sh [name-filter]`: plays generated good and broken media.
- `tests/perf/run.sh [seconds] [name-filter]`: N-001 performance, with optional comparison against VLC and plain mpv.
- `tests/soak/run.sh [seconds] [pause]`: opens the corpus videos again and again in one window and records memory and crashes. Run the corpus first.
- `tests/mpris/run.sh`: controls the running app over MPRIS with `busctl` on the private D-Bus session bus.
- `tests/cli/run.sh`: starts the app with the VLC 3 command-line options and checks the mpv state.
- `tests/a11y/run.sh`: runs the screen-reader pass (`tests/a11y/check.py`) in a private KWin session.
- `tools/hwdec-check.sh [-t seconds] file...`: hardware decoding statistics.
- GUI scripts run in a private KWin session through `tools/headless.sh`. You MUST NOT open windows on the maintainer's desktop. Git ignores the outputs in `tests/*/out/`.
- Git ignores `tests/media/`, which holds local media.

## Code style

- `cargo fmt --all` (`rustfmt.toml`: `max_width = 120`, `use_small_heuristics = "Max"`).
- `cargo clippy --workspace --all-targets -- -D warnings`.
- Keep qtbridge `&mut self` slots short. A slot MUST NOT call back into QML, because the `RefCell` borrow panics.
- Use mpv events and property observation, not GUI-thread polling.

## Commits

- A commit message is one plain sentence that describes the user-visible change, for example `Add File keeps single media files in a Files folder.`
- Commit locally after a slice or a work item passes its gates. You MUST NOT commit unrelated work in progress from the working tree.

## Shell notes (the maintainer's machine)

- The shell is zsh. The `ls` command is an alias for eza, and eza can hang on this drive. Use `command ls`, `find` or `rg`.
- Use `git --no-pager`.

## Rust-Toolchain (local gate)
Rust-Toolchain is the local stack of the maintainer (`../Rust-Toolchain/RUST-TOOLCHAIN.md`). The command is `rust-tc`, which runs the root `justfile`. The command is not the `rust-doctor` binary. The stack has no Sonar and no cargo-audit.
- After meaningful edits, run `rust-tc quick` (fmt, `check`, clippy, nextest, doctests). Before you finish substantial work, run `rust-tc doctor` (adds cargo-deny, cargo-shear, `cargo-hack`). `rust-tc check` is the fast compile-only path.
- On the maintainer's machine, wrap these commands like other heavy cargo work: `systemd-run --user --wait --pipe -p WorkingDirectory=$PWD -p MemoryMax=8G -p MemorySwapMax=0 -E PATH="$PATH" -- rust-tc doctor`.
- `cargo hack --no-dev-deps` (in doctor) edits the `Cargo.toml` of each crate while it runs, then restores them. You MUST NOT commit or edit while doctor runs.
- The project also requires 4 gates that the Rust stack does not cover: `tests/qml/run.sh`, `python tests/app/run.py`, `tests/visual/run.sh`, and `rust-tc qml-lint`.
- Narrow exceptions in `deny.toml`:
  - Per-crate license exceptions for libmpv2 / libmpv2-sys (`LGPL-2.1`). Upstream uses a deprecated SPDX id, so cargo-deny also warns about parsing it.
  - Per-crate license exceptions for the qtbridge crates (`LGPL-3.0-only`, the LGPL side of their LGPL-or-commercial license).
  - `0BSD`, `MPL-2.0` and `Unlicense` for small transitive crates.
  - `[licenses.private] ignore = true` for our own unpublished GPL-3.0-or-later crates.
  - `allow-wildcard-paths = true` for the versionless workspace path dependencies.
  - Duplicate crate versions are warnings (upstream).
- The project has no Clippy `allow`s. A suppression MUST be understood, intentional, as narrow as possible and commented.

## QML lint
`tools/qmllint.sh` (`rust-tc qml-lint`) runs the Qt qmllint on every app QML file. When the maintainer's BestPractices qmllint plugin (`../QtQmlBestPractices`) loads with the installed Qt, the script also runs the plugin. The script fails when any category goes above the qmllint baseline in `tests/qmllint-baseline.txt`. When you fix findings, lower the baseline (`tools/qmllint.sh --update-baseline`). You MUST NOT raise the baseline to pass.
- QML files that hold components or delegates use `pragma ComponentBehavior: Bound`. Delegates take `modelData` / `index` as `required property`. Inside a component, reach the data of a Loader or a delegate through its id (`keyCap.modelData`), not through a new unset required property.
- `tools/qmllint-types.py` writes lint-only qmltypes into `target/qmllint-types` for the bridges and for `Vlc2.Video`. For the bridges (`vlc2_app`), the qmltypes come from the qproperty!/#[qsignal]/#[qslot] items of the `#[qobject]` impls. The app never loads these qmltypes.
- When a bridge uses a new Rust type, add the type to the `TYPES` table of `tools/qmllint-types.py`.
- The remaining `missing-property` findings come from 2 sources. The first source is the Qt type info (`Qt.styleHints`, `Qt.application.screens`, the `Window` attached property on an id). The second source is the functions in `property var` (`textOf`/`captionOf`/`optionsOf`/`enabledOf` in SettingsPanel).
- If code outside an instance reads its extra properties (a `Loader.item`, `Repeater.itemAt`, a `const`), declare a named type (`component X:`) and cast to it.
- BestPractices plugin: `tools/qmllint.sh` probes the plugin with a versioned import, because `--list-plugins` prints nothing on Qt 6.12. The script always uses `/usr/lib/qt6/bin/qmllint`. `/usr/bin/qmllint` is a different, older tool.
- The only plugin findings are `Plugin.BestPractices.prefer-typed-properties`. Every `property var` holds a JS array, object, function or a value of mixed type from the JSON of the bridges. These findings stay in the qmllint baseline, because `list<var>` changes copy semantics.
- Narrow suppressions: `// qmllint disable confusing-expression-statement` on the bare `LibraryBridge.revision` lines. These lines exist only so that a binding depends on the revision.
