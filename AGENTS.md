# AGENTS.md

## Project overview

VLC v2 is a Rust desktop media player that implements the Figma `VLC Redesign (Community)` exactly. Read `docs/project/STATE.md` first: it holds the current phase (6 Implement, slice S9), open loops, the next action and the authority boundaries. Other project docs live in `docs/project/` (BRIEF, REQUIREMENTS, ARCHITECTURE, DECISIONS, ROADMAP, WORK_ITEMS, VALIDATION, AUDIT_DIMMED) and `docs/design/STATES.md`.

Stack: Rust 2024 workspace (rust-version 1.88), libmpv via `libmpv2`, Qt 6 QML via `qtbridge`, SQLite via `rusqlite`, TOML settings, `tracing` logs. Linux only for MVP.

| Crate | Role | Rules |
|---|---|---|
| `vlc2-core` | owns the `Mpv`, typed commands, `PlayerEvent` stream from an event thread | no Qt |
| `vlc2-library` | scanner, SQLite DB, thumbnails, history/resume, playlists | no Qt |
| `vlc2-settings` | settings, defaults, migrations, shortcut map | no Qt |
| `vlc2-video` | C++ `MpvVideoItem` (QQuickFramebufferObject), OpenGL backend (D-009) | the only C++ |
| `vlc2-app` | `vlc2` binary, qtbridge QObjects, QML in `crates/vlc2-app/qml/Vlc2/Ui` | the only crate that touches qtbridge |
| `tools/visual-diff` | screenshot vs Figma comparison | |

## House rules

- **Figma is the source of truth (D-007).** Build every screen and component to match its Figma frame. Never improvise UI that is not in Figma; missing states follow `docs/design/STATES.md` (D-012), and new UI outside Figma needs the maintainer's confirmation.
- **Logic lives in Rust (D-003).** QML is views only, with no business logic in JS. C++ stays in `crates/vlc2-video/cpp/`.
- **Local only until MVP (D-006).** No remote, never push to `PerkyZZ999/vlc2`.
- **Authority boundaries (STATE.md).** You may decide stack-local, reversible details consistent with the locks (crate layout, internal APIs, test tooling, D-008/D-009). The maintainer must confirm the MVP boundary, D-001/D-004/D-005/D-010/D-011, any UI not in Figma, the GitHub publish and any release.
- Use the latest dependency versions (D-013). Don't reopen locked decisions without meeting their reopen criteria.
- Record new decisions in `DECISIONS.md`, evidence in `VALIDATION.md`, and update `STATE.md` when the state changes.
- Keep the final performance pass (N-001) for the end of S9.

## Setup

- System Qt ≥ 6.10 with private headers, `qmake6` on `PATH`; system libmpv; a C++ toolchain (D-004).
- GUI tests also need `kwin_wayland`, `dbus-run-session`, ffmpeg, socat, Python 3 and curl.
- Debug env: `VLC2_MSG`, `VLC2_HWDEC`, `VLC2_AO`, `VLC2_MPV_IPC` (mpv JSON IPC socket).
- Data: `~/.config/vlc2/settings.toml`, `~/.local/share/vlc2/library.db`.

## Build and run

- `cargo build --workspace`
- `cargo run -p vlc2-app -- <file>` (binary is `target/debug/vlc2`)
- Heavy builds on the maintainer's machine: wrap them as `systemd-run --user --wait --pipe -p MemoryMax=8G -p MemorySwapMax=0 -- cargo build --workspace`.

## Testing

- `cargo test --workspace`: unit tests plus vlc2-core integration with real libmpv. Focus one test with `cargo test -p vlc2-core --lib <name>`.
- `tests/qml/run.sh`: QML unit tests (`tests/qml/tst_*.qml`) with `qmltestrunner`, offscreen.
- `tests/visual/run.sh [scene-filter]`: renders scenes listed in `tests/visual/cases.txt` and compares them with Figma references via `visual-diff` (R-001).
- `python tests/app/run.py`: running-app flows with isolated data and a local HTTP server (see `tests/app/README.md`).
- `tests/corpus/run.sh [name-filter]`: plays generated good/broken media.
- `tests/perf/run.sh [seconds] [name-filter]`: N-001 performance, optionally against VLC and plain mpv.
- `tools/hwdec-check.sh [-t seconds] file...`: hardware decode stats.
- GUI scripts run in a private KWin session through `tools/headless.sh`; never open windows on the maintainer's desktop. Outputs go to ignored `tests/*/out/`.
- `tests/media/` is ignored local media.

## Code style

- `cargo fmt --all` (`rustfmt.toml`: `max_width = 120`, `use_small_heuristics = "Max"`).
- `cargo clippy --workspace --all-targets -- -D warnings`.
- Keep qtbridge `&mut self` slots short and never call back into QML from a slot (RefCell borrow panics).
- Use mpv events and property observation, not GUI-thread polling.

## Commits

- Commit messages are one plain sentence describing the user-visible change, e.g. `Add File keeps single media files in a Files folder.`
- Commit locally after a slice or task passes its checks. Don't commit unrelated work in progress left in the tree.

## Shell notes (the maintainer's machine)

- The shell is zsh and `ls` is aliased to eza, which can hang on this drive; use `command ls`, `find` or `rg`.
- Use `git --no-pager`.
