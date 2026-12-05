# Audit: dimmed and inert options (2026-10-18)

This audit lists every item that the app shows but that does not work yet, at commit 9f712d2. The audit uses 3 kinds:

- **Dimmed:** the app draws the item at 50 % (menus) or 40 % (playback panel), and the item does not react.
- **Inert:** the app draws the item as in Figma and stores its value, but no code reads the value. The help tip of the setting ends with "Not available yet."
- **Missing:** a Figma screen or component with no code yet.

The audit uses these sizes:

- **S:** less than half a day.
- **M:** 1 to 2 days.
- **L:** more than 2 days, or an outside service is necessary.
- **Drop:** the item cannot work on Linux, on Wayland or with mpv, or the item only made sense in VLC 3.

## Summary

| Area | Entries | S | M | L | Drop |
|---|---|---|---|---|---|
| Menus and dialogs (dimmed) | 20 | 9 | 7 | 3 | 1 |
| Player panels | 9 | 6 | 3 | 0 | 0 |
| Settings (inert) | 55 | 24 | 14 | 6 | 11 |
| Figma screens and components not built | 4 | 0 | 2 | 2 | 0 |
| **Total** | **88** | **39** | **26** | **11** | **12** |

One entry can group 2 or more related rows. For example, the 68 inert settings rows are 55 entries, and the 8 album / track / disc sort rows are 1 entry.

The recommended order is:

1. **Quick wins:** the S entries. Most S entries map straight onto an mpv option or reuse a dialog that the app already has.
2. **High value M:** seek-bar thumbnails, on-screen messages, single-window opening, tray icon, Favorites, album / track / disc sorting, Open Disc, Open Capture Device, Audio Visualizer, Customize Player.
3. **L, each with a decision from the maintainer:** Convert, Stream, casting, OpenSubtitles, online titles and covers, Last.fm. OpenSubtitles, online titles and Last.fm need an account or an API key.
4. **Drop:** remove the row, or keep the row dimmed with a tip that says why. A drop changes the Figma screens, so the maintainer decides.

## 1. Menus and dialogs (dimmed)

| Item | Where | What it takes | Size |
|---|---|---|---|
| Playback (submenu) | player right-click menu | open the playback panel, as Video / Audio / Subtitle do | S |
| About VLC | app menu | a small dialog in `DialogFrame`: version, license, credits (no Figma frame) | S |
| Info | folder menu | folder dialog: path, file count, size, last scan (reuse the Properties dialog) | S |
| Properties & Metadata | playlist menu | playlist dialog: entries, total length, created (reuse Properties) | S |
| Sort (queue header) | queue panel | sort menu over the queue (title, length, path) | S |
| Grid View | library beside the player | Figma draws only the list there; a 2-column grid of small cards | S |
| From Link ... | Add Subtitles | download a subtitle URL into the cache, then attach it | S |
| To This Playlist | Add Subtitles | attach to every file of a playlist (the folder flow, by playlist) | S |
| Add File | folder menu | file dialog; adds single files outside the library folders (needs a "loose files" root) | S |
| Add Subtitle Tracks / Add Audio Tracks | playlist menu | the same 4-step flow with a playlist as the target | M |
| Favorite | file and playlist menus | `favorite` column (migration v9), a heart on cards, a Favorites shelf on Home | M |
| Album A-Z / Z-A, Track Number, Disc Number (8 rows) | sort menu | read album / track / disc tags at scan time (probe), index them, sort | M |
| Open Disc (Ctrl + D) | app menu | `dvd://` / `bluray://` through mpv (needs libdvdnav / libbluray in mpv), drive picker | M |
| Open Capture Device (Ctrl + C) | app menu | `av://v4l2:/dev/videoN`, device list from `/dev/video*` and PipeWire | M |
| Show Statistics | playback panel | mpv's built-in stats overlay (`stats/display-stats-toggle`), or a QML box from mpv properties | M |
| Show Subtitle Timeline on Seekbar | playback panel | subtitle cue times from the track, drawn as marks on the seek bar | M |
| Convert (Ctrl + R) | app menu, file menu | transcode dialog over ffmpeg (formats, quality, progress); no Figma frame | L |
| Stream | file menu | serve a file to the network (HTTP / RTSP via ffmpeg); no Figma frame | L |
| From OpenSubtitles | Add Subtitles | OpenSubtitles REST API, needs an API key and account (W-082) | L |
| Customize Player | app menu | Figma "Player - customize", 9 frames (see section 4) | (L) |
| Audio Visualizer | playback panel | Figma component 2372:8639 (see section 4) | (L) |
| Open Disc menu language | (with Open Disc) | mpv `dvd-...` options once discs play | Drop until Open Disc |

## 2. Player panels

This section covers the Video, Audio and Subtitle settings panels beside the video (Figma "Controls" variants) and the playback panel.

| Item | Panel | What it takes | Size |
|---|---|---|---|
| Audio Track (default) | audio | `aid` for new files | S |
| Audio Language | audio | `alang` | S |
| Subtitle Track (default) | subtitle | `sid` for new files | S |
| Subtitle Language | subtitle | `slang` | S |
| Subtitle Offset (px) | subtitle | `sub-margin-y` | S |
| Stereo Mode "Test" | audio | play a short left / right tone through the current output | S |
| Default Preset (3 panels) | video, audio, subtitle | save and recall the panel's values as named presets | M |
| Render (Local / Filters / Essential) | video | Figma gives no meaning; mapping it to mpv's `profile=fast` / default / `gpu-hq` is a guess | M |
| Subtitle Duration Factor | subtitle | mpv has no direct option; needs a Lua script or ASS retiming | M |
| Audio Visualizer | playback | see section 4 | (L) |
| Show Statistics, Subtitle Timeline | playback | see section 1 | (M) |

## 3. Settings (inert)

### General (11)
| Row | What it takes | Size |
|---|---|---|
| Log details | the mpv log file always records at `-v -v` or more, so fewer details means that the app filters the file itself | M |
| Show minor warnings | `msg-level` warn | S |
| Log format | plain or JSON lines in `log-file` | S |
| Show confirmation and error dialogs | confirm before Delete / Remove, errors in a dialog instead of the overlay | M |
| Collect playback statistics | store drops / buffering per play in the library | M |
| Write to the system log, debug messages, identity, facility (4 rows) | `tracing-journald` layer with the chosen identity | M |
| Developer mode | no meaning defined; the row would show hidden rows | Drop |
| Check for updates automatically | needs a release feed; distro packages update the app | Drop |

### Interface (11)
| Row | What it takes | Size |
|---|---|---|
| Start in compact mode | open the player in its compact layout | S |
| Bring VLC to the front when playback starts | `requestActivate()` (Wayland may only flash the task) | S |
| Show window decorations | switch between the Figma title bar and the system's | M |
| Show a system tray icon | Qt `SystemTrayIcon` (Qt.labs.platform) | M |
| Start minimized to the tray | with the tray icon | S (after the tray) |
| Show a popup when the track changes | desktop notification over D-Bus (`org.freedesktop.Notifications`) | M |
| Show the playlist as a tree | queue grouped by folder | M |
| Play video inside main window | a second window for video | M |
| Keep window above other windows | Wayland has no "keep above" for clients; X11 only | Drop |
| Use a custom skin, Skin file | the VLC 3 skins2 format; the app draws the Figma design | Drop |

NOTE: The Figma label reads "track changew", a typo in the design.

### Privacy (5)
| Row | What it takes | Size |
|---|---|---|
| Fetch titles and cover art from the internet | MusicBrainz / Cover Art Archive (no key) for music; TMDB for video needs a key | L |
| Submit played tracks to Last.fm, username (2 rows), submission URL | Last.fm scrobbling API, needs an API key and login | L |

### Playback (6)
| Row | What it takes | Size |
|---|---|---|
| Time-shift buffer folder, size | mpv `cache-dir`, `demuxer-max-back-bytes` | S |
| Show thumbnail while scrubbing | frames from the core's thumbnail code, cached per file, shown in the seek-bar bubble | M |
| Pause when another app uses audio | PipeWire / Pulse `media.role` with role corking | M |
| Default optical drive | with Open Disc | M |
| Preferred menu language | with Open Disc | Drop until Open Disc |

### Video (8)
| Row | What it takes | Size |
|---|---|---|
| Stop the screensaver during playback | mpv `stop-screensaver` | S |
| Deinterlacing method | mpv picks the filter itself (`bwdif`, or the VA-API filter with hardware decoding); a user setting means that the app manages `vf` next to the flip filter | M |
| Show a preview after capture | the snapshot shown for 2 s in a corner | S |
| Custom aspect ratios, Custom crop ratios | append to the aspect and crop lists | S |
| Monitor pixel aspect ratio | mpv `monitorpixelaspect` | S |
| Time-shift buffer size | same as Playback | S |
| Play video as desktop wallpaper | not possible on Wayland | Drop |

### Audio (7)
| Row | What it takes | Size |
|---|---|---|
| Target level | the `I=` of the loudnorm filter already in the chain | S |
| Media role | the mpv `audio-set-media-role` (music for songs, movie for other media) | S |
| Spatial audio, Spatial audio mode | `sofalizer` (needs a SOFA file) or ffmpeg `headphone` | M |
| Visualizer, Visualization size | `lavfi-complex` (showwaves / showcqt) for audio-only files, or the Figma Audio Visualizer | M |
| Detect Dolby Surround | no mpv equivalent | Drop |

### Subtitles and on-screen messages (6)
| Row | What it takes | Size |
|---|---|---|
| Show feedback for shortcuts | short on-screen message ("Volume 80 %", "Speed 1.5x") | S |
| Show filename when a video starts | the same message on file load | S |
| Monospace font | mpv has 1 message font (set to the app's Inter); no second, fixed-width font | Drop |
| Visualization size (message size) | `osd-font-size` | S |
| Shadow angle | mpv has one offset, no angle | Drop |
| Text direction | no mpv option; libass follows the script | Drop |

### Library (4)
| Row | What it takes | Size |
|---|---|---|
| Use the media library | turn folder scanning and Home off | S |
| Only allow one VLC window | single instance: a second launch hands its files to the first over D-Bus | M |
| Apply to files opened from the file manager | with single instance | S (after it) |
| Fetch titles and artwork | same as Privacy | L |

### Network (2)
| Row | What it takes | Size |
|---|---|---|
| HTTP proxy password | credentials in the mpv `http-proxy` URL, kept in the system keyring, not in settings.toml | M |
| Cipher preference | mpv exposes no cipher option | Drop |

### Performance (5)
| Row | What it takes | Size |
|---|---|---|
| Process priority | `setpriority` at start | S |
| Decoder | mpv decodes through FFmpeg only; hardware decoding already has its row | Drop |
| Encoder | with Convert / Stream | L |
| Clock jitter, Clock reference averaging | VLC 3 clock options with no mpv equivalent | Drop |

### Recording (3)
| Row | What it takes | Size |
|---|---|---|
| Cast quality | Chromecast / DLNA casting | L |
| Encoding preset, Tuning | with Stream | L |

## 4. Figma screens and components not built

| Item | Figma | What it takes | Size |
|---|---|---|---|
| Customize Player | "Player - customize", 9 frames (2107:5604, 2160:6137 … 6587:19923) | edit mode for the control bar: drag buttons, choose which appear, stored per profile | L |
| Audio Visualizer | component 2372:8639 | live spectrum from the mpv audio (lavfi `showfreqs` into a texture, or PCM through `af=lavfi` and the app's own drawing) | L |
| "waveform" control bar for video | Controls variant | the music waveform seek bar offered for video too (W-030) | M |
| Browse dialog | W-071 | folder picker in the app's style for onboarding / settings | M |

## Done since the audit

The tables in sections 1 to 4 are the original audit snapshot of 2026-10-18. The entries in this list are complete and are no longer part of the remaining work:

- Show feedback for shortcuts, Show filename when a video starts, message size: on-screen messages through mpv, in the app's font.
- Stop the screensaver, Monitor pixel aspect ratio, Time-shift buffer folder and size (both rows).
- Custom aspect ratios, Custom crop ratios: the custom ratios join the lists in Settings and in the player panel.
- Player menu "Playback": the menu opens the playback panel. The track and language fields of the panels: a tap moves to the next track. Subtitle Offset: a tap raises the subtitles by 20 px, up to 100.
- Target level: loudness normalization, in LUFS. Media role: "Video" or "Automatic", because mpv can mark only songs as music. Process priority: 0 to 19, on every thread. Also Bring VLC to the front and Show a preview after capture.
- About VLC (also `Shift+F1`), folder Info in both browsers, playlist Properties, and queue sorting in the player and in the mini-player (D-031). Folder counts use the index. Durations count only explicitly known lengths.
- Show minor warnings (off: errors only, on: mpv warnings) and Log format (plain text, or 1 JSON object per line).
- Add Subtitles "From Link": the app downloads an http or https link into the cache, then attaches the file. "To This Playlist": the folder pairing, for the local videos of the playlist. The playlist menu opens the dialog on that playlist.
- Start in compact mode: the window opens at 960×660, the smallest size at which the controls still fit. If the user resizes the window after that, the app keeps the new size until the next launch.
- `Use the media library`, off: the app hides Home in both sidebars, and Add Folder, Resync and new scans have no effect. On again: the app scans the stored folders. The app keeps the index that it already built.
- Add File: the app lists the chosen media files under Files. A file already inside a scanned folder stays there. A rescan of that folder does not drop the loose files.
- Grid View of the library beside the player: 2 columns of 160 px library cards in the 337 px list. Home headings stay full width. List View stays the default, and the app keeps the selected view.
- Found on the way: snapshots of streams and "Same as window" snapshots failed after the recording commit, because db78eed removed `grabSnapshot`. The fix restored both. The volume mixer of the desktop named the app "mpv". After the fix, the mixer shows "VLC".

- Stereo Mode Test (2026-10-19, D-032): short left and right tones through the configured output and filters. The test keeps the volume and mute state and runs 1 test at a time. The test leaves the current media and the queue untouched. The same work also verified focused seeking and focused volume. Seek-bar hover no longer seeks.

- Link and playlist attachments, and the grid of the library beside the player: tested in the running app (2026-10-20, D-033). The fixes cover lost download names, stale attachment selections, synchronous downloads and the binding loop of the grid preference. A repeatable, isolated test harness covers retry, cancellation, audio links and grid persistence.
- Show Statistics (playback panel): the mpv statistics overlay over the picture (2026-10-20).
- Write to the system log, debug messages, identity and facility (4 rows): the app's messages also go to syslog (2026-10-20, D-034).
- Show a popup when the track changes: a desktop notification, never / when minimized / always (2026-10-20, D-035).
- Only allow one VLC window: a second launch hands its files to the open window (2026-10-20, D-036). The desktop entry `packaging/vlc2.desktop` exists since 2026-10-21. "Apply to files opened from the file manager" works as in VLC 3 (2026-10-21, D-044).
- The 12 Drop entries (15 rows) stay dimmed, each with a tip that says why (2026-10-20, D-037).
- D-046 also drops "Show window decorations" and "Play video inside main window" (2026-10-21).
- Log details: errors only, warnings, or everything, in both log formats (2026-10-20, D-038).
- Deinterlacing method: Automatic, Bwdif, Yadif, Yadif (2x) (2026-10-20, D-039).
- Album A-Z / Z-A, Track Number, Disc Number (8 rows): the library sorts by the album, track and disc tags read after a scan (2026-10-20, D-040).
- Pause when another app uses audio (2026-10-20, D-041).
- Show thumbnail while scrubbing (2026-10-20, D-042).
- Audio Visualizer (playback panel): the Settings visualizer from the player, with the Figma icons in its list (2026-10-23, D-058).
- Show Subtitle Timeline on Seekbar: the cues of the selected track on the Figma "sub timeline" bar, with zoom and move buttons (2026-10-23, D-059).
- Default optical drive: the row lists "-" and the drives that udisks reports. Open Disc starts on the selected drive (2026-10-23). Preferred menu language stays dropped, because mpv plays discs without their menus (D-056).

## Not dimmed, but still open

These items stay open:

- 1080p120 and GPU load checks need the maintainer's 120 Hz screen (VALIDATION, 2026-10-18).
- CPU: D-043 accepts the gap to mpv, about 5 % of 1 core.
- Light theme review by the maintainer (W-072).
