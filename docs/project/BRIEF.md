# Brief

## Problem
VLC plays almost anything, but its interface is dated and inconsistent across platforms. The maintainer has a complete modern redesign (Figma `VLC Redesign (Community)`), and no player implements it. The goal is VLC v2: a new player written in Rust that implements that design exactly.

## Users
- **Primary:** desktop users who want a VLC-class "plays everything" player with a modern, polished UI. The maintainer is the first user, on CachyOS/KDE.
- **Secondary:** people who manage local video and music libraries (shows, seasons, albums) and want resume, recents and playlists.

## Outcome
A desktop app that looks pixel-identical to the Figma screens and plays local and network media as reliably as VLC/mpv.

## Success signal (MVP demo criteria)
1. Every MVP screen, rendered at 1920×1080 and scale 1.0, matches its Figma frame under the visual-diff check in R-001.
2. The maintainer can open his real library (videos and music) and play, seek, switch tracks, add subtitles, use playlists and resume, all from the redesigned UI, with no crash during a one-week daily-use trial.
3. A 4K HEVC/AV1 file plays with hardware decoding without dropped frames on the maintainer's machine.

## Non-goals
- Reimplementing codecs, demuxers or filters. FFmpeg through libmpv does this.
- Porting VLC's C source or keeping libVLC API compatibility. The `videolan/vlc` repo is a feature and behaviour reference only.
- Compatibility with VLC skins, Lua extensions or its streaming/transcoding output (`sout`).
- Mobile, TV and web targets.
- Inventing UI that isn't in Figma. A gap in the design is raised as a question, never improvised silently.

## Constraints (known)
- Rust core. UI in Qt 6 QML through Qt Bridge for Rust, plus one small C++ video item (D-002).
- Developed locally in `<repo>`. GitHub `PerkyZZ999/vlc2` is used only when MVP ships (D-006).
- Figma is the visual source of truth (D-007).

## Open questions
- Q-1: resolved by D-012 (agent designs fitting states).
- Q-2: resolved by D-011 (keep VLC locally, rename before going public).
- Q-3: License: GPL-3.0-or-later is likely (D-010). Decide before going public.
