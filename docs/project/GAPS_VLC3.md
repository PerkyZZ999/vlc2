# Gaps against VLC 3 (2026-10-23)

What VLC 3 (3.0.x, Linux, Qt interface) does that VLC v2 does not, after S9's work. Three groups, by what filling the gap needs. Items already in AUDIT_DIMMED.md (dimmed rows) are not repeated.

## A. Behaviour only: fits the design as it is (the agent builds these)

| Gap | VLC 3 | Plan |
|---|---|---|
| Desktop media controls (done, D-063) | MPRIS2 on D-Bus: media keys, Plasma / GNOME media widgets, `playerctl`, lock-screen controls | `org.mpris.MediaPlayer2.vlc2` with Player and root interfaces (zbus), driven by the player's events |
| Command-line options (done, D-064) | `--fullscreen`, `--start-time`, `--stop-time`, `--play-and-exit`, `--loop`, `--repeat`, `--random`, `--no-audio`, `--no-video`, `--sub-file` | the same names on `vlc2`, mapped to mpv options for the files given |
| Hotkeys (done, D-065, except `Ctrl+I`; VLC 3's `L` is the file browser here) | faster / slower / normal speed (`]` `[` `=`), audio delay (`K` `J`), subtitle delay (`H` `G`), aspect (`A`), crop (`C`), zoom (`Z`), deinterlace (`D`), A-B loop (`Shift+L`), very short / short / medium / long jumps (`Shift` / `Alt` / `Ctrl` + arrows), toggle subtitles, media information (`Ctrl+I`), go to time (`Ctrl+T`) | actions in `vlc2_settings::Shortcuts`, rebindable, with on-screen feedback, listed in the Keyboard Shortcuts dialog's sections |
| Playlist files (done, D-066; XSPF read by the app) | opens `.m3u`, `.m3u8`, `.pls`, `.xspf`, `.cue` as playlists | file filters of Open File and the desktop entry's MIME types |
| Keeping the screen on and the computer awake (done, D-067) | inhibits the screensaver and suspend while playing | mpv's `stop-screensaver` cannot work with the embedded video; the desktop portal's Inhibit instead |

## B. Needs a Figma design or the maintainer's choice (not built)

| Gap | VLC 3 | Why it waits |
|---|---|---|
| Secondary subtitles | a second subtitle track at once | no place in the track panel |
| Effects and filters panels | video adjust, sharpen, grain, rotate, logo / text overlay, compressor, spatializer, stereo widener | L-002 / L-003, post-MVP |
| Network browsing | UPnP / DLNA, SMB, SAP, internet radio and podcast directories | L-004, post-MVP |
| Convert / Save, Stream, Chromecast | transcoding, streaming out, casting | no Figma frames (AUDIT_DIMMED) |
| Lua extensions and web / telnet remote control | add-ons, HTTP interface | the add-ons list exists empty (W-061); a remote opens a network port |
| Video wall, puzzle, 360° navigation, teletext | video filters and special inputs | no design, little use |
| Skins, Windows / macOS | — | dropped (D-037) / L-006 |

## C. Present in another shape (no gap)

Equalizer and presets, audio effects, spatial audio, visualizations, snapshots, recording, bookmarks, chapters, sleep timer, resume, media information, open disc / capture / network, subtitle download from a link, single window, tray, notifications, statistics.
