# Discovery & feasibility

Feasibility stance: **go with conditions**. Conditions: the device build passes (slice S0), and the mpv video path renders correctly on the maintainer's real GPU.

## Constraints inventory
| Area | Constraint |
|---|---|
| Tech | Rust stable ≥ 1.88; Qt ≥ 6.10 (`qtbridge` 0.3 requirement); libmpv ≥ 0.38 (render API); C++17 toolchain for the video item |
| Platform | MVP: Linux x86_64, KDE Plasma Wayland (the maintainer's CachyOS). Windows next; macOS arm64 later (Qt Bridge marks macOS experimental) |
| Design | 58 screen frames + 45 component frames, Dark + Light tokens, background blur 50 (see DESIGN_INVENTORY.md) |
| Legal | libmpv is usually built GPL; Qt and Qt Bridge are LGPL-3.0; "VLC" and the cone are VideoLAN trademarks (Q-2) |
| Workflow | Local-only development until MVP; no CI until the repo is published |
| Budget/time | No deadline given (assumption) |

## Security, privacy, accessibility, data, ops
- **Privacy:** local-first, no telemetry, no network calls except user-initiated streams and the opt-in update check from the Settings design.
- **Security:** parsing untrusted media is delegated to FFmpeg/mpv (memory-unsafe C). Mitigation: track distro security updates; don't add custom parsers in C/C++.
- **Accessibility:** keyboard operation of all controls; screen-reader names on QML controls. Visible focus states aren't in Figma (a conflict with pixel-perfect), so focus rings appear only during keyboard navigation (Q-1).
- **Data lifecycle:** library DB and settings live in XDG dirs (`~/.local/share/vlc2`, `~/.config/vlc2`). Deleting them resets the app. The library holds no media copies.
- **Ops:** desktop app only. Logs go to a file when "Save a log" is on (from the General settings design).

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
Time-boxed and disposable; it is not evolved into production. Results are in VALIDATION.md (2026-10-12).
