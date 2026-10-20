# Running app flows

Run `python tests/app/run.py` from the repository. It builds the app and uses QtTest inside the real QML app, with a private KWin session through `tools/headless.sh`. It requires the normal Rust/Qt/libmpv development environment, Python 3, curl, ffmpeg, KWin and coreutils `timeout`.

The runner creates disposable media, a loopback HTTP server and isolated configuration, library and cache directories. `Flows.qml` exercises playlist subtitle matching, subtitle/audio links, a delayed download, Save, HTTP failure and retry, cancellation, keyboard activation, the browser grid and persistence after restart. Runtime binding/type errors fail the run. `Settings.qml` exercises Add File, Use the media library off and on, and Start in compact mode across a restart. Each file gets its own fresh configuration. Screenshots go into the ignored `tests/visual/out/` directory. Application runs are bounded so a hung check ends the private session.

These checks cover app wiring and local HTTP fixtures. They do not establish acceptance for arbitrary internet providers, physical audio output, screen readers or the complete light theme. See `docs/project/VALIDATION.md` for the recorded evidence and limits.
