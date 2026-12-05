# Discovery & feasibility

Feasibility stance: **go with conditions**. Condition 1: the device build passes (slice S0). Condition 2: the mpv video path renders correctly on the real GPU of the maintainer.

## Constraints inventory
| Area | Constraint |
|---|---|
| Tech | Rust stable ≥ 1.89; Qt ≥ 6.10 (`qtbridge` 0.3 requirement); libmpv ≥ 0.38 (render API); C++17 toolchain for the video item |
| Platform | MVP: Linux x86_64, KDE Plasma Wayland (the maintainer's CachyOS). Windows next; macOS arm64 later (Qt Bridge marks macOS experimental) |
| Design | 58 screen frames + 45 component frames, Dark + Light tokens, background blur 50 (see DESIGN_INVENTORY.md) |
| Legal | libmpv is usually built GPL; Qt and Qt Bridge are LGPL-3.0; "VLC" and the cone are VideoLAN trademarks (Q-2) |
| Workflow | Local-only development until MVP; no CI until the repo is published |
| Budget/time | No deadline given (assumption) |

## Security, privacy, accessibility, data, ops
- **Privacy:** local-first, no telemetry. The app makes no network calls except streams that the user starts and the opt-in update lookup from the Settings design.
- **Security:** FFmpeg/mpv (memory-unsafe C) parse untrusted media. Mitigation: follow the distro security updates. Do not add custom parsers in C/C++.
- **Accessibility:** keyboard operation of all controls; screen-reader names on QML controls. Figma has no visible focus states, which conflicts with pixel-perfect. For that reason, focus rings appear only during keyboard navigation (Q-1).
- **Data lifecycle:** the library DB and the settings are in XDG dirs (`~/.local/share/vlc2`, `~/.config/vlc2`). To reset the app, delete these dirs. The library holds no copies of media.
- **Ops:** desktop app only. When "Save a log" is on (from the General settings design), the app writes logs to a file.

## Top risks
| # | Risk | Likelihood | Impact | Mitigation / stance |
|---|---|---|---|---|
| 1 | Qt Bridge is pre-1.0 (0.3); the API may change | High | Medium | Pin the exact version and keep all Qt Bridge code in the `vlc2-app` crate. cxx-qt is the fallback (D-002 reopen criterion) |
| 2 | Pixel-perfect drift from font rendering, HiDPI scaling and blur differences | High | High | Bundle the Figma fonts and compare at scale 1.0. Automated visual diff per screen (R-001). Blur is implemented with `MultiEffect` and tuned per screen |
| 3 | The video path is OpenGL-only (QQuickFramebufferObject), which blocks Vulkan/HDR passthrough | Medium | Medium | Accept for MVP. Later: `QQuickRhiItem` or Vulkan render API (D-009) |
| 4 | Scope: 103 frames is large | High | High | Vertical slices. MVP boundary in REQUIREMENTS.md; everything else is "Later" |
| 5 | Figma lacks states (hover, pressed, focus, empty, error, loading) and motion | High | Medium | Ask before inventing (Q-1); log every derived state in DECISIONS as an assumption |
| 6 | mpv/Qt render-thread deadlocks | Medium | High | Found in the spike (see VALIDATION). Rule: no `MPV_RENDER_PARAM_ADVANCED_CONTROL`; property updates go through mpv events, not GUI-thread polling |

## Spike: Qt Bridge + C++ MpvVideoItem + libmpv (disposable)
The spike was time-boxed and disposable. The project did not turn the spike into production code. VALIDATION.md holds the results (2026-10-12).
