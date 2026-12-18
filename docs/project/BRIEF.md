# Brief

## Problem
VLC plays almost any media. The VLC interface looks outdated and differs across platforms. The goal of this project is to implement [Juxtopposed’s VLC Redesign](https://www.figma.com/community/file/1691465999134370980) in MediaCone, a standalone Rust player.

## Users
- **Primary:** desktop users who want a VLC-class "plays everything" player with a modern, polished UI. The maintainer is the first user, on CachyOS/KDE.
- **Secondary:** people who manage local video and music libraries (shows, seasons, albums) and want resume, recents and playlists.

## Outcome
A desktop app that looks pixel-identical to the Figma screens. The app plays local and network media as reliably as VLC/mpv.

## Success signal (MVP demo criteria)
1. Every MVP screen, rendered at 1920×1080 and scale 1.0, matches its Figma frame in the visual-diff test of R-001.
2. The maintainer opens his real library (videos and music) from the redesigned UI. He can play, seek, switch tracks, add subtitles, use playlists and resume. The app does not crash during a one-week daily-use trial.
3. On the maintainer's machine, a 4K HEVC/AV1 file plays with hardware decoding and no dropped frames.

## Non-goals
- Reimplementing codecs, demuxers or filters. FFmpeg through libmpv does this.
- Porting the VLC C source or keeping libVLC API compatibility. The `videolan/vlc` repo is only a reference for features and behavior.
- Compatibility with VLC skins, Lua extensions or the VLC streaming/transcoding output (`sout`).
- Mobile, TV and web targets.
- Inventing UI that is not in Figma. The agent raises a gap in the design as a question. The agent never fills the gap silently.

## Constraints (known)
- Rust core. UI in Qt 6 QML through Qt Bridge for Rust, plus one small C++ video item (D-002).
- Development is local, in `<repo>`. The project uses GitHub `PerkyZZ999/vlc2` only when the MVP ships (D-006).
- Figma is the visual source of truth (D-007).

## Open questions
- Q-1: resolved by D-012 (agent designs fitting states).
- Q-2 resolved by D-076. MediaCone is the public name.
- Q-3 resolved on 2026-12-17. The maintainer confirmed GPL-3.0-or-later for the project’s code (D-010).
