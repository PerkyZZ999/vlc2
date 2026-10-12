# Validation evidence

### 2026-10-12 — Intake
- **Phase:** 0
- **Result:** pass
- **Evidence:** `<repo>` was empty (listed through the device folder tools). The GitHub repo `PerkyZZ999/vlc2` is empty. The artifact root `docs/project/` was created. Profile: product.
- **Waiver:** none
- **Follow-up:** none

### 2026-10-12 — Spike: Qt Bridge + MpvVideoItem + libmpv
- **Phase:** 2 (Discovery)
- **Result:** pass with conditions
- **Evidence (observed in the cloud sandbox: Ubuntu 24.04, Qt 6.12.0 + mpv 0.41 from conda-forge, Xvfb + Mesa llvmpipe):**
  - `cargo build` succeeded: `qtbridge` 0.3.0, `libmpv2` 6, `qt-build-utils` 0.10 (moc), `cc` for the C++ item.
  - A Rust `#[qobject(Singleton)]` `Player` was reachable from QML. Its properties updated from mpv `time-pos`/`duration` (e.g. `6.3 / 8.0`).
  - The C++ `MpvVideoItem`, registered with `qmlRegisterType` before `QApp::new()`, rendered mpv frames. An FBO read-back pixel at (100,100) was `ffff1800`, the red bar of `testsrc2`, with the QML label composited on top.
  - Issues found and fixed: (1) loading media before the render context exists gives "No render context set", so the item now emits `ready()` and media loads after it; (2) `MPV_RENDER_PARAM_ADVANCED_CONTROL` combined with GUI-thread property reads froze playback, so it was removed and the production design uses mpv events; (3) `QQuickWindow::resetOpenGLState` doesn't exist in Qt 6, so it was replaced with `beginExternalCommands`/`endExternalCommands`.
  - Not proven in the sandbox: color correctness and consistency. With mpv's default `rgba16f` FBO, llvmpipe rendered black in about half the runs; with `fbo-format=rgba8`, every run showed video but with wrong colors. Standalone `mpv --vo=gpu` was also black under this Xvfb, so this is attributed to the software GL stack, not the integration. That attribution is inferred, not proven.
- **Waiver:** none
- **Follow-up:** slice S0: rebuild the spike on the maintainer's device (real GPU, system Qt and mpv) and confirm correct colors, hwdec and Wayland behaviour.

### 2026-10-12 — Idea / Discovery / Spec / Decision-lock gates
- **Phase:** 1–4
- **Result:** pass
- **Evidence:** the maintainer replied "Lock as proposed" (decision card + thread message, 2026-10-12 21:05 UTC). This confirms the brief direction, the MVP boundary in REQUIREMENTS.md, and D-001/D-004/D-005. Q-1 → D-012, Q-2 → D-011.
- **Waiver:** D-010 (license) stays proposed. Owner: The maintainer. It doesn't affect local development. Revisit before going public.

### 2026-10-12 — Architecture gate
- **Phase:** 5
- **Result:** pass
- **Evidence:** ARCHITECTURE.md matches the locks (alignment section); ROADMAP.md defines S0–S9 with acceptance criteria and a traceability table covering R-001…R-032 and N-001…N-006; WORK_ITEMS.md seeds S0. D-004 (Qt ≥ 6.10 on the device) is unverified until W-001.
- **Follow-up:** S0 W-001.
