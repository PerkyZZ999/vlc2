# VLC v2 against VLC 3: gaps and progress

Last updated: 2026-10-28. This document lists what VLC 3 (3.0.x, Linux, Qt interface) does that VLC v2 did not do after S9. The document also gives the status of each gap. The agent updates this document when a gap closes. AUDIT_DIMMED.md lists the dimmed settings rows instead.

## Progress

| | Gaps | Done | In progress | Waiting on a design or a decision |
|---|---|---|---|---|
| A. Fits the design as it is | 7 | 7 | 0 | – |
| B. Needs Figma or the maintainer | 8 | 1 | – | 7 |

## A. Fits the existing design

These gaps need no new design, or Figma draws them already. The agent builds them.

| Gap | VLC 3 | VLC v2 | Status |
|---|---|---|---|
| Desktop media controls | MPRIS2 on D-Bus: media keys, Plasma / GNOME media widgets, `playerctl`, lock screen | `org.mpris.MediaPlayer2.vlc2`: status, metadata, position, volume, rate; play, pause, stop, next, previous, seek, open, raise, quit | Done (D-063) |
| Command-line options | `--fullscreen`, `--start-time`, `--stop-time`, `--play-and-exit`, `--loop`, `--repeat`, `--random`, `--no-audio`, `--no-video`, `--sub-file` | the same names | Done (D-064) |
| Player hotkeys | speed `]` `[` `=`, audio delay `K` `J`, subtitle delay `H` `G`, aspect `A`, crop `C`, zoom `Z`, deinterlace `D`, A-B loop `Shift+L`, jump sizes with `Shift` / `Ctrl` / `Ctrl+Alt` + arrows, go to time `Ctrl+T`, media information `Ctrl+I` | the same keys, rebindable, listed in Keyboard Shortcuts; `L` stays the Figma key for the library beside the player | Done (D-065) |
| Playlist files | opens M3U, PLS, XSPF, CUE | mpv reads M3U, PLS, CUE; the app reads XSPF, which mpv cannot | Done (D-066) |
| Screen and sleep | keeps the screen on and the computer awake while playing | through the desktop portal; the mpv screensaver stop could not reach the embedded video | Done (D-067) |
| Default optical drive | disc device setting | lists the drives; Open Disc starts on the selected drive | Done |
| Video and audio effect sections | Effects and Filters: video adjust, sharpen, grain, crop; compressor, spatializer, stereo widener, equalizer | The 7 sections open (D-068). Essential, equalizer, compressor and edge crop apply. Colors, spatializer and stereo widener keep the slider value until the app closes, because they have no agreed filter mapping | Done (D-068) |

## B. Needs a Figma design or the maintainer's decision

VLC v2 lacks these features. Each gap waits for a Figma design or for a decision from the maintainer.

| Gap | VLC 3 | Why it waits |
|---|---|---|
| Video Geometry, Overlay and Advanced sections | transform, wall, puzzle, logo, marquee | Geometry, a text overlay and noise reduction open (D-070). Wall, puzzle and a logo file still have no design |
| Network browsing | UPnP / DLNA, SMB, SAP, internet radio and podcast directories | L-004, post-MVP |
| Convert / Save, Stream, Chromecast | transcoding, streaming out, casting | no Figma frames (AUDIT_DIMMED) |
| OpenSubtitles, online covers, Last.fm | online services | need an API key or account |
| Lua extensions and web / telnet remote control | add-ons, HTTP interface | the add-ons list exists and is empty (W-061); a remote control opens a network port |
| Video wall, puzzle, 360° navigation, teletext | video filters and special inputs | no design |
| Skins, Windows / macOS | – | dropped (D-037) / L-006 |

## C. Present in another shape (no gap)

VLC v2 has these VLC 3 features in another shape:

- equalizer and presets in Settings
- audio effects, spatial audio, visualizations
- snapshots, recording, bookmarks, chapters
- sleep timer, resume
- open disc / capture / network
- subtitle download from a link
- single window, tray, notifications, statistics
- A-B loop, subtitle timeline
- a second subtitle (D-071)
