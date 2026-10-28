# VLC v2 against VLC 3: gaps and progress

Last updated: 2026-10-28. What VLC 3 (3.0.x, Linux, Qt interface) does that VLC v2 did not after S9, and where each gap stands. Kept up to date as gaps close; dimmed settings rows are tracked in AUDIT_DIMMED.md instead.

## Progress

| | Gaps | Done | In progress | Waiting on a design or a decision |
|---|---|---|---|---|
| A. Fits the design as it is | 7 | 7 | 0 | – |
| B. Needs Figma or the maintainer | 8 | – | – | 8 |

## A. Behaviour, or drawn in Figma already (built by the agent)

| Gap | VLC 3 | VLC v2 | Status |
|---|---|---|---|
| Desktop media controls | MPRIS2 on D-Bus: media keys, Plasma / GNOME media widgets, `playerctl`, lock screen | `org.mpris.MediaPlayer2.vlc2`: status, metadata, position, volume, rate; play, pause, stop, next, previous, seek, open, raise, quit | Done (D-063) |
| Command-line options | `--fullscreen`, `--start-time`, `--stop-time`, `--play-and-exit`, `--loop`, `--repeat`, `--random`, `--no-audio`, `--no-video`, `--sub-file` | the same names | Done (D-064) |
| Player hotkeys | speed `]` `[` `=`, audio delay `K` `J`, subtitle delay `H` `G`, aspect `A`, crop `C`, zoom `Z`, deinterlace `D`, A-B loop `Shift+L`, jump sizes with `Shift` / `Ctrl` / `Ctrl+Alt` + arrows, go to time `Ctrl+T`, media information `Ctrl+I` | the same keys, rebindable, listed in Keyboard Shortcuts; `L` stays Figma's file browser key | Done (D-065) |
| Playlist files | opens M3U, PLS, XSPF, CUE | mpv reads M3U, PLS, CUE; the app reads XSPF, which mpv cannot | Done (D-066) |
| Screen and sleep | keeps the screen on and the computer awake while playing | through the desktop portal; mpv's own screensaver stop could not reach the embedded video | Done (D-067) |
| Default optical drive | disc device setting | lists the drives; Open Disc starts on it | Done |
| Video and audio effect sections | Effects and Filters: video adjust, sharpen, grain, crop; compressor, spatializer, stereo widener, equalizer | The seven sections open (D-068). Essential, equalizer, compressor and edge crop apply. Colors, spatializer and stereo widener keep the slider for the session; they have no agreed filter mapping | Done (D-068) |

## B. Needs a Figma design or the maintainer's choice (not built)

| Gap | VLC 3 | Why it waits |
|---|---|---|
| Video Geometry, Overlay and Advanced sections | transform, wall, puzzle, logo, marquee | Figma draws their "Expand Settings" rows but not the opened sections |
| Secondary subtitles | a second subtitle track at once | no place in the track panel |
| Network browsing | UPnP / DLNA, SMB, SAP, internet radio and podcast directories | L-004, post-MVP |
| Convert / Save, Stream, Chromecast | transcoding, streaming out, casting | no Figma frames (AUDIT_DIMMED) |
| OpenSubtitles, online covers, Last.fm | online services | need an API key or account |
| Lua extensions and web / telnet remote control | add-ons, HTTP interface | the add-ons list exists empty (W-061); a remote opens a network port |
| Video wall, puzzle, 360° navigation, teletext | video filters and special inputs | no design |
| Skins, Windows / macOS | – | dropped (D-037) / L-006 |

## C. Present in another shape (no gap)

Equalizer and presets in Settings, audio effects, spatial audio, visualizations, snapshots, recording, bookmarks, chapters, sleep timer, resume, open disc / capture / network, subtitle download from a link, single window, tray, notifications, statistics, A-B loop, subtitle timeline.
