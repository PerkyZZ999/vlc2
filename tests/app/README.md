# Running app flows

Run `python tests/app/run.py` from the repository. The script builds the app and runs QtTest inside the real QML app, in a private KWin session through `tools/headless.sh`. The script requires the normal Rust/Qt/libmpv development environment, Python 3, curl, ffmpeg, KWin and coreutils `timeout`.

The runner creates disposable media, a loopback HTTP server and isolated configuration, library and cache directories. Each app flow file gets its own fresh configuration. Screenshots go into the ignored `tests/visual/out/` directory. `timeout` stops each app run after 120 s, so a hung test ends the private KWin session.

`Flows.qml` tests playlist subtitle matching, subtitle/audio links, a delayed download, Save, HTTP failure and retry, cancellation, keyboard activation, the browser grid and persistence after restart. Runtime binding/type errors fail the run. `Settings.qml` tests the `Add File` action, the `Use the media library` setting off and on, and the `Start in compact mode` setting across a restart.

These app flows cover the app wiring and local HTTP fixtures. The app flows do not prove acceptance for arbitrary internet providers, physical audio output, screen readers or the complete light theme. See `docs/project/VALIDATION.md` for the recorded evidence and limits.
