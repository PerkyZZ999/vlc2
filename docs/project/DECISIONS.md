# Decisions

Owner of all decisions: The maintainer.

## D-001 — Playback engine: libmpv
- **Status:** locked
- **Date:** 2026-10-12
- **Context:** VLC's value is "plays everything". A Rust rewrite of codecs and demuxers is not feasible.
- **Decision:** use the system libmpv (client API + OpenGL render API) through the `libmpv2` crate. The Rust core owns the `mpv_handle`.
- **Rationale:** libmpv brings FFmpeg format coverage, hardware decoding (`hwdec`), libass subtitles, HDR tone mapping and lavfi audio filters. The embedding path is proven.
- **Evidence:** the spike played H.264/AAC through the render API inside Qt Quick (VALIDATION, 2026-10-12).
- **Consequences:** libmpv is GPL in its default build, which makes the app GPL (D-010). VLC-specific features, for example VLC's own filters, need a mapping onto mpv and lavfi options.
- **Alternatives:** GStreamer (weaker format coverage, more plumbing); FFmpeg directly (the project would rebuild a player); libVLC (defeats the "rewrite" goal and keeps a C-centric architecture).
- **Reopen criteria:** a must-have MVP feature that mpv cannot provide.
- **Confirmed by / date:** the maintainer, 2026-10-12 ("Lock as proposed")

## D-002 — UI stack: Qt 6 QML via Qt Bridge for Rust + one C++ video item
- **Status:** locked
- **Date:** 2026-10-12
- **Context:** the design needs blur, popovers, drag-and-drop and a video surface under the UI.
- **Decision:** QML views. `qtbridge` exposes the Rust backend objects (`#[qobject]`, `#[qproperty]`, `#[qslot]`, `#[qsignal]`). The app registers a single C++ `MpvVideoItem` (QQuickFramebufferObject) as the QML module `Vlc2.Video`.
- **Rationale:** QML is the most mature option for this design, and Qt Bridge is Qt's official Rust API. Qt Bridge does not expose custom scene-graph items, so a small amount of C++ is unavoidable.
- **Evidence:** spike build plus video rendering inside QML (VALIDATION, 2026-10-12).
- **Consequences:** the build needs Qt ≥ 6.10 and a C++ toolchain. Packaging needs the Qt runtime.
- **Alternatives:** cxx-qt (more mature, more verbose); Slint (no native backdrop blur, weaker video embedding); GPUI (pre-1.0, no external GPU texture path).
- **Reopen criteria:** a Qt Bridge release breaks us with no migration path, or a needed Qt API is unreachable. Fallback: cxx-qt, contained in the `vlc2-app` crate.
- **Confirmed by / date:** the maintainer (decision card), 2026-10-12

## D-003 — Language split
- **Status:** locked (follows D-002)
- **Decision:** all logic is Rust: playback control, library, settings, playlists. QML is views only and holds no business logic in JS. C++ is limited to `cpp/` video-surface code.
- **Reopen criteria:** same as D-002.
- **Confirmed by / date:** the maintainer, 2026-10-12 (with D-002)

## D-004 — Minimum Qt version 6.10; build against system Qt
- **Status:** locked
- **Decision:** develop against the CachyOS system Qt (6.10 or later) and the system libmpv. The build finds Qt through `qmake6` on `PATH`.
- **Rationale:** Qt Bridge requires Qt 6.10. The system packages keep the build simple.
- **Reopen criteria:** the distro Qt is under 6.10, or Qt Bridge needs a newer version.
- **Confirmed by / date:** the maintainer, 2026-10-12 ("Lock as proposed")

## D-005 — MVP platform: Linux x86_64 (KDE Wayland/X11)
- **Status:** locked
- **Decision:** MVP targets the maintainer's CachyOS. Windows comes after MVP (L-006), then macOS.
- **Rationale:** CachyOS is the developer's daily machine. Qt Bridge's macOS support is experimental.
- **Reopen criteria:** the maintainer wants Windows in the MVP.
- **Confirmed by / date:** the maintainer, 2026-10-12 ("Lock as proposed")

## D-006 — Local-only development until MVP
- **Status:** the maintainer authorized the GitHub push and first release in D-076
- **Decision:** The original plan deferred GitHub publication until MVP. The maintainer approved early publication under D-076.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-007 — Figma is the visual source of truth; pixel-perfect acceptance
- **Status:** locked
- **Decision:** the agent builds every screen and component to match its Figma frame (R-001). The agent asks about missing states and does not invent them.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-008 — Persistence: SQLite library DB + TOML settings
- **Status:** assumption
- **Decision:** `rusqlite` stores the library, history and playlists. `serde` + TOML store the settings. Both live under the XDG directories.

## D-009 — Video surface uses the OpenGL scene graph backend
- **Status:** assumption
- **Decision:** force `QSGRendererInterface::OpenGL`; `QQuickFramebufferObject` hosts the mpv render context.
- **Reopen criteria:** if HDR passthrough or a Vulkan-only requirement comes up, migrate to `QQuickRhiItem`.

## D-010 — License: GPL-3.0-or-later
- **Status:** confirmed by the maintainer on 2026-12-17.
- **Decision:** the project’s own code is licensed under GPL-3.0-or-later. See [LICENSE](../../LICENSE) for the GPL v3 text. Third-party works retain their respective terms.
- **Rationale:** compatible with GPL libmpv, LGPL Qt and Qt Bridge, and Apache and MIT crates.

## D-011 — Branding
- **Status:** fulfilled by D-076 for the first public release
- **Decision:** keep the "VLC" name and cone from Figma during local development. The name and cone are VideoLAN trademarks, so the project renames and rebrands before any public release (a blocker in RELEASE.md).
- **Reopen criteria:** VideoLAN grants permission, or the project goes public.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-012 — Interaction states and motion not in Figma
- **Status:** locked
- **Decision:** the agent designs hover, pressed, focus, disabled, empty, loading and error states, and motion, to fit the design language. The derived states use only Figma tokens, for example: hover = one BG step lighter, pressed = Accent/Dim, focus ring = Accent/Main, shown only for keyboard focus. Motion runs 120 to 200 ms with ease-out. The agent documents every derived state in `docs/design/STATES.md` and shows it to the maintainer in the slice demo.
- **Rationale:** the maintainer: "use your logic and implement states that fit with the design and that are nice."
- **Reopen criteria:** the maintainer dislikes a derived state, or Figma adds state frames (Figma then wins).
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-013 — Always use the latest dependency versions
- **Status:** locked
- **Decision:** use the latest stable versions of all crates, the Rust toolchain (edition 2024), Qt, mpv and tooling. At the start of every slice, check crates.io and the distro repositories, then upgrade.
- **Rationale:** the maintainer: this is a modern rewrite, so it should stay current.
- **Consequences:** upgrade work is more frequent, and pre-1.0 crates (`qtbridge`) can break. If the newest version breaks the build, pin the last working version temporarily. Record the pin here with a revisit note, and file an upstream issue if relevant.
- **Reopen criteria:** a release-stability phase, for example a freeze before public release.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-014 — Bundle Inter 3.19, not Inter 4
- **Status:** assumption (agent decision, reversible)
- **Date:** 2026-10-12
- **Context:** S0 bundled Inter 4.1 (latest, D-013). On real screens its text was about 10 % heavier and about 0.5 % wider than the Figma renders.
- **Decision:** bundle Inter 3.19 (`Inter Hinted for Windows/Desktop/*.ttf` from the rsms/inter v3.19 release, drawn unhinted).
- **Evidence:** the same scenes and the same renderer, with only the font swapped. Player 247:445: max ΔE00 12.4 to 7.9, and text ink error +10 % to +2 to +6 %. Toggle: max ΔE00 2.11 to 1.60. Open network stream: 0.67 % to 0.17 % of pixels (after the button fix, both ways). Figma's built-in "Inter" is the 3.x family.
- **Consequences:** this one asset is an exception to D-013, because pixel fidelity (D-007) wins. `tools/rename-font.py` renames the bundled files to the family "Vlc2 Inter". The reason: this machine has Inter 4 installed as "Inter". When the app loaded the bundled files from resources or an absolute path, Qt used the installed Inter 4 in their place without a warning. So Qt drew every earlier embedded render with the system font.
- **Reopen criteria:** the Figma file switches to Inter 4 or Inter Variable.

## D-015 — The onboarding page's shortcuts are authoritative
- **Status:** locked
- **Decision:** if the Figma onboarding "Shortcuts" page and the "Keyboard Shortcuts" dialog disagree, the onboarding page wins. The conflict is N / P against < > for previous / next item. The onboarding page's other keys also become defaults. The dialog's frame keeps N / P as a drawing only.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-016 — Light theme is derived
- **Status:** locked
- **Decision:** these screens have no light Figma frame: library, settings, menus, dialogs, onboarding. Their light colors derive from the tokens of the one light frame (2425:13624). If Figma later adds light frames, Figma wins.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-017 — Bundle DM Mono
- **Status:** locked
- **Decision:** DM Mono Regular (OFL) ships with the app as "Vlc2 DM Mono", like Inter.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-018 — Playlist management actions
- **Status:** locked
- **Decision:** the playlist context menu gets Rename and Delete. A playlist's entries get "Remove from playlist" in their file menu. Figma shows none of these actions. The actions use the existing menu and dialog styles.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-019 — Menu rows without a feature
- **Status:** locked
- **Decision:** rows of menus and panels whose feature is not built stay visible, dimmed and inert (as now), not hidden.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-020 — Open questions are decided, not asked
- **Status:** locked
- **Decision:** when a design question comes up, the agent picks the recommended option, records it here as an assumption and keeps going. The maintainer reviews afterward.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-021 — What a profile is
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's "Profiles" menu (6648:20666) shows Movies, Shows, Music, Work and New but not what a profile holds. A profile is a named set of the settings window's values. A switch keeps the current values under the old profile and loads the new profile's values. New copies the current values. The four Figma profiles exist from the start, Movies first.
- **Reopen criteria:** the maintainer wants profiles to cover something else (shortcuts, theme only, per-folder use).

## D-022 — The light player is frameless
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's dark player (247:445) holds the video in a rounded frame between opaque bars. Figma's only light player (2425:13624) shows the picture full-bleed under 75 % bars with no frame. Each theme follows its frame: dark framed, light frameless. The light frame also gives 2 more rules. In light, no 20 % shade covers the volume meter. In both themes, the library list keeps its fixed grays.
- **Reopen criteria:** the maintainer prefers one layout for both themes, or Figma adds a framed light player.

## D-023 — What the compact Home lists
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's `sidebar` variant "home" (1106:5633) shows five groups of three. Continue Watching, Listen Again and Frequently Visited Folders are the full Home's shelves. "Frequently Visited Playlists" are the playlists whose entries played most. The library keeps no separate visit count. "Frequently Listened Artists" are the artist tags with the most plays. An artist row plays that artist's songs. A heading's chevron opens the matching section (Recent, Music, Videos, Playlists, Music). Home leaves out empty groups. The item count is the number of files in the library. The "TV Channels" group below the frame's edge is not built, because there are no channels.
- **Reopen criteria:** the maintainer wants playlist visits counted, an artist page, or the channels group.

## D-024 — The mini-player moves between the bottom corners
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma shows the mini-player bottom-left in the list view (970:3792) and bottom-right in the same view with the add button (970:3308). Nothing in Figma says what decides the corner. A sideways drag of its picture moves the mini-player. On release, the mini-player goes to the nearer bottom corner, and the app remembers that corner (`library/mini-player/left`). Bottom-right is the default.
- **Reopen criteria:** the maintainer wants the corner tied to something else (view mode, sidebar state) or free placement.

## D-025 — The bars hide after 3 s until "Hide after" is set
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's Interface settings draw the "Hide after" slider (0 to 10 s, 20 ticks) with its thumb at about 0.45 s. With a delay that short, the floating bars are hard to reach. So while the row is untouched, the bars hide after 3 s (as since W-021). After the user moves the slider, the slider decides (0 to 10 s, at least 0.5 s; wired in `Main.qml`). Until then the slider keeps Figma's thumb, so the settings page still matches Figma.
- **Reopen criteria:** the maintainer wants the untouched delay to be what the slider shows.

## D-026 — Recordings: local files are cut with ffmpeg, streams are written by mpv
- **Status:** assumption (agent decision under D-020)
- **Decision:** Record (Shift+R, the player menu's Record row) starts and stops a recording into "Save recordings to" (the videos folder by default), as `vlc2-record-<time>.mkv`. mpv's `stream-record` writes only what its demuxer reads after the recording starts, and the demuxer reads ahead. On MKV sources, `stream-record` writes broken timestamps. mpv's encoder cannot copy streams either. So for a local file, the `ffmpeg` program copies the span between the start and stop positions out of the file. The copy runs when the recording stops or the file ends (`vlc2_core::clip`, stream copy from the keyframe at or before the start). For a stream, or for a local file when `ffmpeg` is not installed, mpv's `stream-record` writes the recording while the media plays. "Record without re-encoding when possible" is always true, so the row only stores its value.
- **Consequences:** `ffmpeg` becomes an optional runtime dependency, and packaging should recommend it. A seek during the recording of a local file records the whole span between the 2 positions, not what the user watched.
- **Reopen criteria:** a libavformat binding in the build (remux in process), or the maintainer wants recordings to follow seeks.

## D-027 — Network lists the playlists of streams
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's `sidebar` variant "network" (858:5294) lists "Add Network Stream", then "Podcasts" and "Radio" with the streaming icon. The Playlists variant shows other playlists. Home has a "Latest Streams" shelf ("TV Channels"). Open Network Stream's "Playlist Name" field suggests "Favorite TV Channels". So the Network section lists the playlists whose entries are all network URLs (`Playlist::streams`), such as the ones Open Network Stream saves. "Add Network Stream" and "+" open that dialog. Playlists lists the other playlists. Home's compact view beside the player gains "Latest Streams", newest stream playlists first, because streams are not in the play history. The app does not browse network shares (SMB, UPnP).
- **Reopen criteria:** the maintainer wants network shares or service discovery under Network.

## D-028 — Info icons explain their row in a tooltip
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma puts an info icon after 149 settings labels but draws no tooltip. If the pointer rests on an icon for 0.4 s, a box shows under the icon (`controls/HoverTip`, D-030). The box uses the menus' tokens (bgB2 with a bgA4 border, radius 6) and 13 px fgA2 text wrapped at 280 px. Each text (`settings/SettingsHelp.js`) says in one sentence what the row does in this app. Rows with nothing behind them yet end with "Not available yet."
- **Reopen criteria:** the maintainer or Figma gives a tooltip design or other wording.

## D-029 — "Properties & Metadata" is a read-only dialog of its own
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's file menu has "Properties & Metadata" but no frame for it. The row opens a 640 x 560 dialog in the shell of the Figma dialogs (`DialogFrame`). The stream data comes from a private mpv that opens the file paused (`vlc2_core::probe`, on a worker thread). Nothing in the dialog is editable. The dialog shows label / value rows in the settings' grays, in these sections:
  - File: name, folder, size, modified.
  - Media: title, artist, length, format, last played.
  - One section per stream: codec, picture size and frame rate, channels and sample rate, language, name.
- **Reopen criteria:** a Figma frame for it, or the maintainer wants tags editable.

## D-030 — Visible hover and press, tooltips on icon buttons, one-click folders
- **Status:** decided (the maintainer, 2026-10-18). The maintainer's words:
  - "Buttons doesn't have any hover states"
  - "a tooltip that tells the user what that button title is"
  - "it should only need a single left mouse click"
- **Decision:** D-012's hover (transparent to bgA4, 1.1:1 against the #0E0E0E window) was not visible. Hovered controls now step to `hoverBack` (bgA1), and pressed controls step to `pressBack`. Hovered icons and labels lift 40 % toward fg1 (`Theme.lift`). Pressed icons shrink to 92 %. Colors fade in 120 ms, ease-out. After 0.5 s, every icon-only control shows its accessible name in a `HoverTip`: below the control, or above it where the window ends. Library cards get a light veil on hover. File cards also show a play button that plays the file with one click. Folders and playlists open on a single click. Files still play on a double click. A folder does not open within a double-click interval of the previous folder (`library/OpenGuard.js`). So a habitual double-click opens one folder, not two. Durations follow KDE's animation speed (`AnimationDurationFactor`; 0 turns them off) and are 0 in `--screenshot` runs. Qt's own dialogs (the color picker) use the Basic style, because KDE's Breeze style fails on them.
- **Reopen criteria:** Figma adds hover or pressed frames, or the maintainer wants files to play on one click too.

## D-031 — Shared information sheets and queue sorting
- **Status:** assumption (agent decision under D-020, 2026-10-18)
- **Decision:** extend D-029's 640 x 560 read-only dialog into `InfoDialog`, shared by file properties, About, folder Info and playlist Properties. About shows the app version, design credit, runtime mpv / FFmpeg / Qt versions and settings folder. The license remains undecided under D-010. Folder Info reads the recursive indexed counts of videos, songs and folders, and the known duration, without a walk of the filesystem. Playlist Properties shows the count, the file or stream kind, the known duration and the entries in their saved order. The dialog does not invent unknown totals, creation dates or scan dates. A failed folder query shows an error, not zero counts. File names and metadata show as plain text.
- **Decision:** both queue headers use `QueueSortMenu`: Title A-Z / Z-A (case-insensitive, digit runs compared numerically), Shortest First (unknown durations last), By Folder (full path). Equal keys keep their order. Moves keep the playing entry. The menu uses the existing `OptionMenu` style. Figma draws the button but no menu for it.
- **Reopen criteria:** a Figma design for these sheets or sort choices, or the maintainer wants different fields or orders.

## D-032 — Stereo Mode Test uses a separate audio-only player
- **Status:** assumption (agent decision under D-020, 2026-10-19)
- **Decision:** the audio panel's existing Test button plays 1.4 s of quiet signal. The signal plays 440 Hz in the left source channel for 0.6 s. After a 0.2 s gap, 660 Hz plays in the right channel for 0.6 s. A private libmpv instance generates the signal locally through lavfi. The instance uses the configured output driver or device, speaker layout, audio filters (Stereo Mode included), volume limit, volume and mute. The app captures these values after the preceding playback commands. The test needs no asset, download, new dependency or external program. Playback and its queue keep their state. The test sound can mix with the current media. Reverse swaps the source channels. Mono sends both channels to both speakers. Mute stays silent.
- **Decision:** only one test runs at a time, and the button dims until the test ends. The worker plays for at most 5 seconds after initialization. The worker logs failures and shows them through the player's existing on-screen messages. Engine shutdown joins the worker. Output or filter changes made during a test apply to the next test.
- **Reopen criteria:** the maintainer wants media paused or ducked during the test, spoken channel labels, cancellation, or a different test signal.

## D-033 — Link attachments remain responsive and preserve existing tracks
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** a worker downloads subtitle and audio links. The Qt thread applies the result and the library changes. The existing name prompt stays open with progress, blocks a repeat submission and keeps a failed address for a retry. Closing the prompt invalidates the request, so a late result cannot attach tracks or reopen the prompt. The bounded download can still finish in the cache.
- **Decision:** cache each URL in its own stable hash directory, and keep its decoded file name for folder and playlist matching. Reject decoded separators and control characters. Write to a unique partial file, and rename it only after success. A failed retry keeps the previous download. Curl stays limited to HTTP(S), redirects included, 30 seconds and 20 MB. Existing cached attachments stay readable.
- **Decision:** when the library changes, refresh the open attachment form. Saving folder or playlist matches adds to the existing tracks. Single-file checkboxes keep their explicit selection. The browser grid reads its saved preference declaratively. Only a view choice writes the preference, which avoids a startup binding loop.
- **Reopen criteria:** concurrent link prompts, a download manager, or the maintainer wants cancellation to stop the network transfer, not discard its result.

## D-034 — The system log rows use syslog, read at start
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the app sends its own messages to syslog through `libc`, not through a journald-only crate, so the Facility row has a meaning. journald stores the messages with identity and facility. The facility list is User, Daemon and Local 0-7 (Figma shows only "User"). The app reads these settings once at start. A change applies after a restart, as the help tips say. mpv's messages stay in the log file.
- **Reopen criteria:** the maintainer wants the change applied live, more facilities, or mpv's messages in the system log too.

## D-035 — Track popups go through notify-send
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the `notify-send` program (libnotify) sends the desktop notification, not a new D-Bus crate. The app uses `curl` and `ffmpeg` the same way. Choices: Never, When minimized (default, as Figma shows), Always. Content: the title or file name, then the artist; icon name `vlc`; 4 s.
- **Reopen criteria:** a packaged build without libnotify, or the maintainer wants a cover image or actions in the notification.

## D-036 — One window through a Unix socket
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** single-instance mode uses a Unix socket in the runtime directory, one per settings file, rather than D-Bus or a new crate. Handed files go through the same `play` as the command line. The setting applies from the next start.
- **Reopen criteria:** a Flatpak or other sandbox without a shared runtime directory, or a `.desktop` entry that should distinguish file-manager launches.

## D-037 — the maintainer's answers on the audit leftovers (2026-10-20)
- **Status:** decided (the maintainer, 2026-10-20)
- **Decision:** the 12 proposed drops stay as rows, dimmed, each with a tip saying why it cannot work.
- **Decision:** "Show confirmation and error dialogs" reuses the existing dialog frame (`DialogFrame`). The tray icon uses the desktop's own tray menu. The playlist tree and the seek-bar subtitle marks wait for a Figma design.
- **Decision:** "Apply to files opened from the file manager" stays as it is until packaging adds a `.desktop` entry.
- **Decision:** next, in order: Log details, Deinterlacing method, Pause when another app uses audio, album / track / disc sorting, thumbnails while scrubbing. `cargo fmt --all` formats the whole tree in its own commit.
- **Reopen criteria:** the maintainer changes any of these, or Figma adds the waiting designs.

## D-038 — The app writes the log file itself
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** mpv's `log-file` always records at `-v -v`, so "Log details" could not work through it. The core writes both formats from `mpv_request_log_messages` at the chosen level (Errors only `error`, Warnings `warn`, Everything `debug`). Plain lines are `[level][prefix] text`, without mpv's timestamps.
- **Reopen criteria:** the maintainer wants timestamps or mpv's exact log format back.

## D-039 — Deinterlacing methods
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the Method list is Automatic, Bwdif, Yadif, Yadif (2x): the FFmpeg deinterlacers mpv can run. VLC 3's Discard, Blend, Mean, Linear, X, Phosphor and IVTC have no FFmpeg filter with the same meaning, so the list leaves them out. Figma shows only "Automatic".
- **Reopen criteria:** the maintainer wants more methods (for example `w3fdif` or `estdif`).

## D-040 — Album, track and disc orders
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** after a scan, the worker probes each song not read yet (library v9 `tags_read`) for album, track and disc tags. The first number counts ("3/12" is 3). Album orders keep disc then track order inside an album. Like the artist orders, album orders put untagged songs first. Track and disc orders put untagged songs last. The worker reads a song once. The worker does not read a changed file again until the file is removed and added back.
- **Reopen criteria:** the maintainer wants untagged songs placed differently, or tags refreshed when a file changes.

## D-041 — Pause when another app uses audio
- **Status:** decided by the maintainer (2026-10-20)
- **Decision:** pause only when another app plays sound for 2 s or longer; ignore system and notification sounds; never resume by itself; off by default. Figma shows the switch on; the default differs on purpose.
- **How (agent, 2026-10-20):** while the row is on, `pactl -f json list sink-inputs` (PulseAudio or PipeWire's Pulse server) lists the playback streams every 0.4 s. A stream counts when it is not paused, belongs to another process, and has a `media.role` other than `event`, `notification`, `a11y` or `test`. After 2 s of such a stream, the player pauses once. The same stream counts again only after it stops. If `pactl` is missing, the row has no effect and the log says so. Until the user sets the row, the row shows off (`SettingsOptions.defaults`).
- **Reopen criteria:** the maintainer changes the default or wants auto-resume.

## D-042 — Seek bar pictures
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the seek bar has 100 places. A pointer over a place, or a drag over it, asks for the picture of that place. The picture comes from the keyframe before that time (fast, not exact). The picture is 320 px wide and shows at 160 px in the time bubble above the time. The bubble's look is derived, because Figma draws only the time. One worker makes the newest wanted picture and drops older requests. The cache keeps the pictures under `scrub/<file key>/<place>.jpg`, keyed by path, size and change time. Nothing trims that folder yet. The pictures cover local video files only: music, streams and discs get the time alone. The feature is on by default, as in Figma.
- **The maintainer (2026-10-21):** keep this bubble layout until Figma has a frame for it.
- **Reopen criteria:** Figma gains a frame for the bubble; The maintainer wants exact frames, more places, or a cache size limit.

## D-043 — Video item stays a framebuffer object item (D-009 unchanged)
- **Status:** agent decision, the maintainer asked for the trial (2026-10-21)
- **Decision:** keep `QQuickFramebufferObject` on OpenGL. A `QQuickRhiItem` prototype (local branch `rhi-video-item`, 039c0f1, OpenGL backend) passed every check. The prototype used the same CPU in the 5-minute 4K60 runs: 10 % against 10 % for H.264 and AV1. The prototype moved about 0.5 to 1 point from the main thread to the render thread, with no total gain. With either item, Qt still syncs the scene on the main thread for every video frame.
- **Reopen criteria:** a Vulkan path, or a render path that does not update the item for every video frame; Qt changes `QQuickRhiItem`.

## D-044 — Files opened from the file manager go to the open window (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** "Apply to files opened from the file manager" keeps VLC 3's meaning. If the row is on, a launch from the desktop entry (`vlc2 --from-file-manager %F`, `packaging/vlc2.desktop`) hands its files to the running window. The handover happens even when "Only allow one VLC window" is off. Other launches open their own window. Either setting makes a window listen on the D-036 socket. A later listening window takes the socket over. Like D-036, the setting applies from the next start.
- **Decision:** Figma draws the row dimmed (opacity 0.3), but the row is normal and usable (`SettingsHelp.usable`). The visual case `Settings@6542:15251` masks that row (230,150,800,42). The rest of the frame still compares (0.140 %).
- **Reopen criteria:** a sandbox without the shared runtime directory, or a file manager that launches without the desktop entry.

## D-045 — First-run folder falls back to home (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** the first-run page proposes the desktop's Videos folder. If the desktop names no Videos folder, the page proposes the home folder. Before this decision, the proposal was empty.

## D-046 — Window decorations and "Play video inside main window" are dropped rows (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** both rows stay, dimmed and inert like the D-037 drops. Their tips say "Not available" and give the reason. The app draws its own frameless title bar (Figma). The app has a single window, so video always plays inside it.

## D-047 — "Collect playback statistics" opens the statistics overlay at start (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** if the row is on, the player opens mpv's statistics overlay (the playback panel's "Show Statistics") when the video item is ready. The panel's switch shows the overlay as on and can still close it. The app writes nothing to disk.

## D-048 — Favorites (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** "Favorite" in the file and playlist menus marks or unmarks an item. While the item is marked, the row shows Figma's filled `favorite-active` icon. Storage: `favorited_at` on `media` and `playlists` (migration v10), with the last marked item at the top. The library keys a file by its path, so rescans keep the mark and a removed file drops out. Clearing the history keeps favorites. Home gets a "Favorites" shelf in the existing shelf layout (not in Figma; The maintainer, 2026-10-21).
  - Unit C2 implementation: `LibraryBridge.setFavorite/isFavorite/setPlaylistFavorite/isPlaylistFavorite`. Menu rows re-read the mark on each library revision.
  - Unit C3: Home "Favorites" shelf after Listen Again, in the Listen Again layout: marked media (last marked first), then marked playlists, up to 12 entries. Since D-069 the shelf's heading opens a Favorites browser.

## D-049 — Confirmation and error dialogs (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** if "Show confirmation and error dialogs" is on (off by default, as in Figma), Delete Playlist and Clear History Now ask before they act. The question shows in a `DialogFrame` dialog with Cancel and the action. A file that cannot play shows a dialog with OK only, reading "“<file>” could not be opened." (the maintainer, 2026-10-22: the player's own reason only repeated it.) If the row is off, both actions run at once, and the player's own failure notice is the only error shown.

## D-050 — System tray icon (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22)
- **Decision:** the app object is a `QApplication` (Qt Widgets), so Qt.labs.platform's `SystemTrayIcon` can use its widget fallback. The project vendors `qtbridge-runtime` (0.4.1 since D-073) under `vendor/` with that one change (`QApp::new`) and patches it in through `[patch.crates-io]`.
- **Decision:** the tray icon needs 2 conditions: "Show a system tray icon" is on (the default), and the desktop has a tray (`SystemTrayIcon.available`). The icon (`vlc` theme icon) carries the desktop's native menu: Show/Hide, Play/Pause, Previous, Next, Quit. With nothing loaded, Play, Previous and Next are disabled. A left click raises the window. "Start minimized to the tray" hides the window at start only while the icon is really there. So with no tray, the window starts shown and the app makes no icon. Closing the window still quits the app.
- **Reopen criteria:** qtbridge gains a way to choose the application class (drop the vendored copy), or the maintainer wants closing to hide to the tray.

## D-051 — Spatial audio after VLC 3 (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "do it like VLC 3, adapted to mpv")
- **VLC 3:** the `spatialaudio` module renders binaural sound on headphones from an HRTF `.sofa` file (`hrtf-file`, bundled), or decodes for loudspeakers. The `headphone` channel mixer places virtual speakers in a room without a file.
- **Revised (the maintainer, 2026-10-22: "must work on any Linux distro"):** at runtime, the app picks the filter from what the libavfilter loaded with mpv has (`vlc2_core::has_filter`). The function looks up `avfilter_get_by_name` in-process, so the answer comes from mpv's own library, not from the `ffmpeg` CLI. If the symbol cannot be found, the app assumes only the filters with no external library. Nothing is hardcoded to one machine. The lookup matters, because an `af` that names a missing filter leaves mpv with no sound at all.
- **Decision:** if "Spatial audio" is on, the app adds one filter to mpv's `af` lavfi chain. The filter goes after the coloring effects (stereo modes, equalizer, karaoke, widening, chorus) and before the compressors. Each mode walks its list and takes the first filter the library has. The last step is `pan`, present in every build, so a mode never fails silently. The Figma row shows "Headphone virtualization"; the project chose the rest of the mode list:
  - **Headphone virtualization:** the fallback order is:
    1. `sofalizer` (needs libmysofa) with the first `.sofa` in `~/.local/share/vlc2/hrtf/` or libmysofa's `/usr/share/libmysofa/`.
    2. `headphone` with the first multichannel HRIR `.wav` in `~/.local/share/vlc2/hrtf/` (fed through `amovie` inside the graph, `hrir=multich`).
    3. `bs2b=profile=cmoy` (needs libbs2b), the closest file-free stand-in for VLC 3's headphone mixer.
    4. `crossfeed`.
    5. A `pan` crossfeed (a fifth of each side into the other).
  - **Crossfeed:** `crossfeed`, then `bs2b`, then the `pan` crossfeed.
  - **Speakers (5.1 upmix):** `surround=chl_out=5.1` (VLC 3's loudspeaker side), then a `pan` 5.1 upmix.
  - If the graph cannot hold a file path unescaped (spaces, `:` and similar characters), the mode skips that step.
- **Tests:** `spatial_audio_picks_the_best_filter_the_library_has` runs the filter choice against fake filter lists. The test fails on the old fixed `bs2b` choice. `mpv_plays_each_fallback_spatial_chain` plays the `pan`-only chains through real mpv.
- **Reopen criteria:** the maintainer wants a SOFA or HRIR file bundled or picked in Settings (no Figma row on 2026-10-22), or a different mode list.

## D-052 — Visualizer after VLC 3 (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "do it like VLC 3, adapted to mpv")
- **VLC 3:** the visualization replaces the video of an audio-only file (Spectrometer, Scope, Spectrum, VU meter, Goom, projectM).
- **Decision:** the Figma row's choices (Disabled, Spectometer, Scope, Spectrum, Waveform) map to libavfilter through mpv's `lavfi-complex`. The graph splits the first audio track: one branch goes to the speakers, the other branch is drawn. Where the filter takes a color, the color is VLC orange. The mapping:
  - Spectometer: `showcqt` (VLC's spectrometer, as notes).
  - Scope: `showwaves` line (VLC's scope).
  - Spectrum: `showfreqs` bars on log scales (VLC's spectrum).
  - Waveform: `showwaves` filled, one channel above the other.
  - Goom and projectM have no libavfilter counterpart, so the row does not offer them (the row's list is Figma's).
- **Decision:** the app visualizes only audio-only files (the `music` media flag). While a visualizer is on, these files play in the video layout, as in VLC 3. "Disabled" brings back the music layout. "Visualization size" (Small / Match window / Large) is the drawing's resolution: 640×360 / 1280×720 / 1920×1080. mpv always scales the drawing to fill the player.
- **Revised (2026-10-22, with D-051):** the analyzers need no external library, but a distro can still disable a filter. So the app tests the graph the same way. A missing analyzer gives way to the next one the library has: the chosen one, then Spectrum `showfreqs`, Spectrometer `showcqt`, Scope `showwaves`. If none is present, or `asplit` or `format` is missing, the app shows no visualizer and the file stays in the music layout. Test: `a_visualizer_gives_way_to_one_the_library_has`.
- **Known limit:** mpv applies a changed `lavfi-complex` only when a file starts. So a visualizer switch on or off restarts the current file at its position, and so does the first video after a visualized song. The restart takes less than 1 second.
- **Reopen criteria:** the maintainer wants the visualizer inside the music layout (needs a Figma frame), or other modes.

## D-053 — Pitch shift only where libavfilter can do it (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "skip the pitch filter and show a short on-screen note")
- **VLC 3:** its `scaletempo_pitch` audio filter is built in, so VLC never lacks a pitch shifter.
- **Decision:** "Pitch shift" goes through libavfilter's `rubberband` (`lavfi=[rubberband=pitch=…]`, last in the `af` chain). Like D-051, the app selects the filter from what the linked library has. If the library has no `rubberband` (FFmpeg built without librubberband), the app leaves the pitch filter out, so the rest of the chain still plays. mpv's on-screen text then says "Pitch shift unavailable: this FFmpeg has no rubberband" for 3 s, once per requested pitch value. The libavfilter `rubberband` replaces mpv's own `rubberband` audio filter, whose librubberband is a separate build choice of mpv.
- **Reopen criteria:** a pitch shifter from always-present filters (`asetrate`+`atempo` needs the input rate), or a Settings row note in place of the picture.

## D-054 — Artwork from the file, or also from its folder (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "W-063 artwork dropdown list")
- **VLC 3:** besides the file's own picture, its `folder` art finder (`modules/meta_engine/folder.c`) takes `Folder.jpg`, `AlbumArt.jpg`, `cover.jpg`, `front.jpg` and similar names beside the file. A separate "Album art policy" controls downloads of art from the internet.
- **Decision:** "Fetch titles and artwork" lists "From the file only" (Figma's value, the default) and "From the file and its folder". With the second value, a music file without cover art takes its library picture from its folder (`vlc2_library::folder_artwork`). The picture is the first file with one of VLC 3's names, case ignored. The library caches that thumbnail apart, so a switch back shows the file's own picture again. Titles always come from the file. The list has no internet choice: nothing fetches metadata online.
- **Reopen criteria:** an online artwork source, or folder art in the player's music layout too.

## D-055 — The app ends without libc's exit handlers (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "find the root cause of the intermittent vlc2 segfault ... fix it")
- **Evidence:** gdb on a stress loop of the app flows (2 crashes in 4 runs). `std::process::exit` ran libc's exit handlers, which freed Qt's statics (`QThreadStorageData`, font database) while QSGRenderThread was still in `QRhi::endFrame`. A drop of the engine first crashed in Qt's own teardown instead (`~QQuickWindow`, then `QQuickItemPrivate::derefWindow`).
- **Decision:** after `exec` returns, `main` flushes stdio and calls `_exit`. By then the app has already written the settings, library and logs. Rust destructors did not run at exit before this decision either. Stress loop after the fix: 10 runs, 0 crashes.
- **Reopen criteria:** something that must run at exit (a final save, a lock file), which then goes before `quit_now`.

## D-056 — Open Disc: DVD, Blu-ray or audio CD from a udisks drive (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "Open Disc picker: the Open Network Stream dialog layout, a drive DropdownMenu from udisks, and a Disc type segmented control")
- **VLC 3:** "Open Media → Disc" offers DVD, Blu-ray, Audio CD and SVCD/VCD. The dialog also has a "No disc menus" box, a device field and starting title / chapter / audio and subtitle track.
- **Decision:** the dialog uses Open Network Stream's layout with 2 fields:
  - "Disc Type": DVD / Blu-ray / Audio CD. mpv plays no VCD and no DVD menus, so the dialog offers neither.
  - "Disc Device": the optical drives that udisks reports (`busctl --system ... GetManagedObjects`, drives whose media compatibility is optical).

  Play opens `dvd:///dev/srN`, `bd:///dev/srN` or `cdda:///dev/srN` from the first title or track. Without a drive, the field says "No disc drive found" and Play is off. The segmented control and the closed dropdown are now shared controls (`SegmentedControl`, `DropdownField`), drawn as in Settings. Ctrl+D opens the dialog, as the menu says.
- **Reopen criteria:** starting title, chapter or track; DVD menus once mpv has them; a drive appearing while the dialog is open.

## D-057 — Open Capture Device: a V4L2 camera and a PipeWire audio source (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "Capture Device: the same dialog with v4l2 video and PipeWire audio dropdowns")
- **VLC 3:** "Open Media → Capture Device" in "Video camera" mode names a video device (`v4l2://`, `/dev/video0` by default) and an audio device (none by default). The mode also has advanced options (standard, size, frame rate).
- **Decision:** the dialog uses Open Network Stream's layout with 2 fields, each with "None". The defaults match VLC 3: the first camera, no sound.
  - "Video Device": each V4L2 device's first node in `/sys/class/video4linux`.
  - "Audio Device": PipeWire `Audio/Source` nodes from `pw-dump`.

  A camera plays as `av://v4l2:/dev/videoN`. Its sound plays as `av://pulse:<node>` through the Pulse server of PipeWire. The app adds the sound as an `audio-file` option for that file only (mpv `loadfile ... replace -1 <options>`, `Player::open_with`), so the next file has none. Sound alone plays by itself. The dialog has no advanced options. Ctrl+C opens the dialog as in VLC 3; a focused text field still copies.
- **Reopen criteria:** size, frame rate or standard choices; TV tuners; devices appearing while the dialog is open.

## D-058 — The playback panel's Audio Visualizer is D-052's setting (2026-10-23)
- **Status:** decided (agent, within D-052; Figma 2372:8639 draws the dropdown)
- **Decision:** the playback panel's Audio Visualizer row is the Settings row "audio/visualization/visualizer", shown in the player. The row has the same 5 choices. The app stores and applies a choice there like one made in Settings. The open list draws Figma's two-tone icon before each visualizer (none before Disabled, as Figma hides it). For this list, the shared `DropdownMenu` takes an optional icon per row.

## D-059 — Subtitle timeline on the seek bar (2026-10-23)
- **Status:** assumption (agent decision under D-020; Figma draws the bar once, 3744:12361, and the switch in the playback panel)
- **Reading of Figma:** both time labels carry "*" (01:50* and 02:40*), with the handle in the middle. So the bar shows a stretch of the file, not all of it. At that scale the marks are 0.5 to 4.6 s long, the length of subtitles. "+" / "-" zoom, and "<" / ">" move the stretch.
- **Decision:** the video control bar shows Figma's "sub timeline" bar under 2 conditions. First, "Show Subtitle Timeline on Seekbar" is on (stored as `player/playback/subtitle-timeline`, off by default as drawn). Second, the selected subtitle track has cues. Each cue is a mark (white 14 %). The time labels show the window's start and end with "*". The bar opens on 1 minute and turns the page when the position leaves the window. "+" halves the span, down to 10 s. "-" doubles the span up to the whole file, where the labels show position and length again. "<" / ">" move half a span and stop the page turning until the next seek. Music keeps its waveform bar.
- **Cues:** `vlc2_core::subtitle_cues` asks `ffprobe` for the track's packet times, by mpv's `ff-index`, in the media file or in the external subtitle file. `ffprobe` comes with ffmpeg, which recording already needs. The query runs on a worker thread, for local files only. A packet without a duration (PGS) lasts until the next one. Tiny packets (≤ 64 bytes) only clear the screen.
- **Reopen criteria:** the maintainer reads the frame differently (for example the whole file with marks), or streams need marks.

## D-060 — No PipeWire probe without a PipeWire server (2026-10-23)
- **Status:** assumption (agent decision under D-020)
- **Evidence:** in a desktop session with libpipewire but no PipeWire server, plain mpv 0.41 (libpipewire 1.6.10) stalled with its default outputs. mpv never answered in 15 of 100 device-list requests and in 10 of 60 file opens. With `ao=pulse,alsa`, mpv stalled in 0 of 60. The core thread waits in `pw_thread_loop_stop` (VALIDATION.md, 2026-10-23). Systems with PulseAudio as the server and libpipewire installed are in this case. Such systems are common on older Ubuntu and Debian.
- **Decision:** at start, the player connects to the socket that libpipewire would use (`PIPEWIRE_REMOTE`, `PIPEWIRE_RUNTIME_DIR` or `XDG_RUNTIME_DIR`, `pipewire-0`). If nothing answers, mpv's `ao` is `pulse,alsa,jack` and the player leaves the device list unobserved. "Output device" and the audio panel then list no devices, and playback goes to the server's default. With `VLC2_AO` (the tests), the player does not observe the device list either.
- **Reopen criteria:** an mpv or libpipewire release without the stall (re-run the bare-mpv loop), or a device list outside mpv's PipeWire probe.

## D-061 — The video "waveform" control bar waits for Customize Player (2026-10-23)
- **Status:** assumption (agent decision under D-020; the agent asked the maintainer on 2026-10-23, and the maintainer did not choose)
- **Decision:** Figma's "waveform" Controls variant (2139:8124) for video has no switch outside "Player - customize" (L-001, post-MVP). So the app does not offer the variant before Customize Player. Music keeps its waveform bar.
- **Reopen criteria:** the maintainer wants it sooner (a playback panel switch would be UI not in Figma).

## D-062 — Zero-copy hardware decoding stays the default (2026-10-23)
- **Status:** decided (the maintainer, 2026-10-23: "keep as recommended")
- **Decision:** VA-API (Video Acceleration API) decoding keeps mapping frames straight into GL (CPU about 10 % at 4K60). The Intel driver crashes when the app switches files while a video still decodes. The crash happens about once in 70 to 140 such switches (VALIDATION.md "Soak"). As of 2026-10-23, the project accepts the crash and reports it upstream. The app does not use copy-back (43 to 58 % CPU at 4K60, dropped frames). Draft report: `docs/upstream/mpv-vaapi-render-api-crash.md`.
- **Reopen criteria:** the crash shows up in the maintainer's daily-use trial, a fixed mpv or driver release (re-run `tests/soak/run.sh`), or a render-path workaround.

## D-063 — MPRIS2 for the desktop's media controls (2026-10-23)
- **Status:** assumption (agent decision under D-020; The maintainer asked to fill VLC 3's gaps, docs/project/GAPS_VLC3.md)
- **VLC 3:** its `dbus` control module serves MPRIS2 (Media Player Remote Interfacing Specification). Media keys, Plasma's and GNOME's media controls, the lock screen and `playerctl` drive VLC 3 through that module.
- **Decision:** the Qt-free module `mpris` of `vlc2-desktop` (D-067) serves `org.mpris.MediaPlayer2` and `.Player` at `/org/mpris/MediaPlayer2` under `org.mpris.MediaPlayer2.vlc2`; it uses zbus 6 and its own runtime threads. A second instance adds `.instance<pid>`. Identity "VLC", desktop entry `vlc2`. The service reports status, track id per file, URL, title, artist, length, position, volume and rate (0.25 to 2). The service also reports whether a next or previous entry exists, and announces seeks. Play, Pause, PlayPause, Stop, Next, Previous, Seek, SetPosition, OpenUri, Volume, Rate, Raise and Quit act through the player, as the app's own controls do. The service has no track list interface (VLC 3 has none either). Without a session bus, the app runs without MPRIS.
- **Workspace:** zbus 6.1 needs Rust 1.89, so the workspace's `rust-version` is 1.89 (D-013).
- **Tests:** `vlc2-desktop` unit tests on a private `dbus-daemon`; `tests/mpris/run.sh` drives the running app with `busctl`.

## D-064 — VLC 3's command-line options (2026-10-23)
- **Status:** assumption (agent decision under D-020; GAPS_VLC3.md)
- **Decision:** `vlc2` takes VLC 3's option names:
  - `-f/--fullscreen`, `--start-time`, `--stop-time`, `--no-audio`, `--no-video` and `--sub-file` act on the files given. These options become mpv options for those files alone: `start`, `end`, `aid=no`, `vid=no`, `sub-files`, with the path quoted so commas survive.
  - `-L/--loop`, `-R/--repeat` and `-Z/--random` set the loop and shuffle state for the whole run (`loop-playlist`, `loop-file`, `shuffle`). These options win over the Repeat and Shuffle settings.
  - `--play-and-exit` quits when the queue has played, like "When playback finishes: Quit".
- **Tests:** `args` unit tests; `tests/cli/run.sh` starts the app with them and asks mpv.

## D-065 — VLC 3's other player hotkeys (2026-10-23)
- **Status:** assumption (agent decision under D-020; GAPS_VLC3.md)
- **Decision:** 19 more rebindable actions with VLC 3's default keys:
  - very short / medium / long jumps (`Shift` / `Ctrl` / `Ctrl+Alt` + arrows, the Controls settings' skip amounts);
  - faster / slower / normal speed (`]` `[` `=`, 0.1x steps within the playback panel's 0.25x to 2x);
  - audio delay up / down (`K` `J`) and subtitle delay up / down (`H` `G`, 50 ms each);
  - cycle aspect ratio (`A`), crop (`C`) and zoom (`Z`);
  - deinterlacing on / off (`D`);
  - A-B loop (`Shift+L`: A, B, off; the loop ends with the file, as in VLC 3);
  - go to time (`Ctrl+T`, the current time's input).

  Each action moves the matching row of the playback, video, audio or subtitle panel, so the panels show what the key did. Each action also gives on-screen feedback. The Keyboard Shortcuts dialog lists the actions in its sections, plus "Video" and "Subtitles". One macro now declares `Shortcuts` (struct, defaults, `ACTIONS`, `get`, `set`).
- **Also:** media information (`Ctrl+I`) opens Properties & Metadata for the file or stream playing.
- **Not taken:** VLC 3's `L` (loop): `L` is Figma's key to show or hide the library beside the player.

## D-066 — Playlist files, XSPF included (2026-10-23)
- **Status:** assumption (agent decision under D-020; GAPS_VLC3.md)
- **Evidence:** mpv 0.41 opens M3U, PLS and CUE but answers "Failed to recognize file format" for XSPF, VLC 3's own playlist format.
- **Decision:** if a file ends in `.xspf`, the app plays the locations of its entries, in order. The rule applies to files opened anywhere: Open File, the command line, the file manager, drag and drop. The app resolves relative locations against the playlist's folder (`vlc2_library::xspf`, roxmltree). Other playlists go to mpv as before. Open File gains a "Playlists" filter (`*.m3u *.m3u8 *.pls *.xspf *.cue`), plus more media extensions. The desktop entry also claims `application/xspf+xml` and `application/x-cue`. Export Playlist still writes M3U.

## D-067 — Keep the screen on and the computer awake through the desktop portal (2026-10-23)
- **Status:** assumption (agent decision under D-020; found while comparing with VLC 3)
- **Evidence:** "Stop the screensaver during playback" set mpv's `stop-screensaver`, which needs a window of mpv's own. With the embedded video (`vo=libmpv`), the option had no effect. Nothing kept the computer from suspending during music. VLC 3 inhibits both while it plays.
- **Decision:** while that row is on (as Figma draws it), the app uses the desktop portal's Inhibit (`org.freedesktop.portal.Inhibit`, every desktop with xdg-desktop-portal). The portal keeps the screen awake while a video plays, and keeps the computer from suspending while anything plays. The app closes the request when playback pauses or stops, or when the user turns the row off. The app sends the request on a thread of its own (`vlc2_desktop::inhibit`), only when the wish changes. The D-Bus crate is now `vlc2-desktop` (modules `mpris` and `inhibit`).
- **Reopen criteria:** a desktop without the Inhibit portal (then `org.freedesktop.ScreenSaver` / logind as fallbacks).

## D-068 — Opened effect sections, presets, and the small leftovers (2026-10-28)
- **Status:** assumption (agent decision under D-020; the agent queue in `TASKS_LIST.md`)
- **Decision:** "Expand Settings" opens the Figma component set for that section (Essential, Crop, Colors, Equalizer, Compressor, Spatializer, Stereo Widener). Geometry, Overlay and Advanced stay closed: Figma does not draw their opened sections.
- **Decision:** Essential's hue, brightness, contrast, saturation and gamma are the settings picture rows. Sharpen is mpv `sharpen`, neutral in the middle of the bar. The equalizer bands and preamp are the settings equalizer. A move of one band turns the equalizer on. The compressor bars scale from the position Figma draws to the number Figma prints. While Compressor is on, the bars become one `acompressor=…` line. Crop's 4 edges set mpv `video-crop` in pixels of the current picture. The link icons (on until turned off) keep top with bottom and left with right.
- **Decision:** Colors, Spatializer and Stereo Widener open and the sliders move, but these sections add no filter. Figma does not say which mpv filter a "cartoon" or a "room size" is. A guessed filter would change the sound.
- **Decision:** "Default Preset" lists Default, the presets saved for that panel, and Save. A preset is the panel's stored rows, kept under `player/presets/<panel>` in settings.toml. Save asks for a name in the existing name dialog.
- **Decision:** The profile menu gains Rename and Delete after New (the Profiles frame does not draw them; same idea as playlist rename in D-018). If only one profile is left, Delete is off. A profile switch resets the mpv options that the new profile never stored to the defaults in `Applied::update` (`vlc2-app/src/player/preferences.rs`, D-074). So the previous profile does not linger until a restart.
- **Decision:** Inside a playlist, the file menu gains Move Up and Move Down. The new-playlist thumbnail well opens a picture picker, and the path goes to `playlists.image` (library v11). A double-click on a bookmark renames the bookmark. The app writes streams into Recent the same way as local files.
- **Reopen criteria:** the maintainer wants a filter for Colors, Spatializer or Stereo Widener, or the profile menu to match a new Figma frame.

## D-069 — Screens that have no Figma frame (2026-10-28)
- **Status:** decided (the maintainer, 2026-10-28: build the screens that have no frame, and keep them consistent with the others)
- **Decision:** the library sidebar collapses to the 50 px icon rail already used beside the player. The chevron sits at the bottom. While the sidebar is expanded, the chevron is hidden at rest, so the Figma sidebar still matches. The choice is `library/view/sidebar-collapsed`.
- **Decision:** the Home Favorites heading opens a Favorites browser, the same grid and list as Videos, listing marked files then marked playlists. The compact Home beside the player gains the same heading when anything is marked.
- **Decision:** inside an open playlist, View Options gains Tree. Entries group under their folder, drawn as the library's folder rows. A click on a folder row hides or shows that folder's files. Streams stay ungrouped. Both libraries share the choice `library/view/playlist-tree`.
- **Reopen criteria:** Figma adds a frame for any of these screens. The Figma frame then replaces this decision.

## D-070 — Geometry, Overlay and Advanced open without a frame (2026-10-28)
- **Status:** decided (the maintainer, 2026-10-28: keep going, and keep new screens consistent with the ones that exist)
- **Decision:** the 3 closed video rows open with the same collapse header, labels and controls as Essential and Crop. Geometry is the panel's Flip, Rotate, Zoom and Aspect ratio. Overlay asks for a short line of text and draws it with `drawtext` at the top, center or bottom, in the bundled Inter face. Advanced is a noise-reduction bar (`hqdn3d`), off at the left. The rows do not offer wall, puzzle or a logo file.
- **Reopen criteria:** Figma draws the opened sections, or the text filter blanks the picture on a machine whose FFmpeg has no `drawtext`.

## D-071 — A second subtitle on the existing list (2026-10-28)
- **Status:** assumption (agent decision under D-020; the track panel has no second list in Figma)
- **Decision:** mpv `secondary-sid` shows one more subtitle with the selected one. On the subtitle rows, a dim check at the right sets or clears the second subtitle. The dim check is hidden until the pointer is on the row or a second subtitle is on. So at rest, the Figma frame (one accent check) still matches. A choice of the subtitle that is already selected, or of the second one again, clears the second subtitle.
- **Reopen criteria:** Figma adds a second subtitle list.


## D-072 — RUNE in place of Qt (2026-12-05)
- **Status:** rejected by the maintainer, 2026-12-05. Qt stays; D-002 and D-009 stand.
- **Context:** the maintainer asked whether RUNE (`anomalyco/rune`) can replace Qt 6 QML, `qtbridge` and the C++ video item.
- **Proposal:** do not migrate now. Run the Phase 0 video spike in `docs/project/RUNE_EVALUATION.md` first, and migrate only if its gate passes.
- **Rationale:** RUNE renders only with Vulkan on Linux. libmpv's render API renders only with OpenGL. The video needs a home-built OpenGL-to-dmabuf bridge into RUNE's one supported import (linear ARGB8888, one GPU copy per frame). RUNE has no release, and D-002's reopen criteria are not met.
- **Evidence:** RUNE_EVALUATION.md (RUNE `dev` at `ab1a2a6`).
- **Spike result (2026-12-05):** the video path works: VA-API, OpenGL into linear dmabufs and Vulkan import. Blur, mini-player swap, AT-SPI (Assistive Technology Service Provider Interface) and 125 % scaling pass. The gate fails for 2 reasons. RUNE drops unread frames without telling mpv, so mpv cannot count drops or sync to the display. The GPU render load at 4K is 2.5 times Qt's. Recommendation: reject. Evidence: RUNE_EVALUATION.md, Phase 0 result; VALIDATION.md.
- **Reopen criteria:** RUNE tells a native-surface producer when each frame is shown or skipped. Or RUNE ships a release with an OpenGL interop or YUV dmabuf import (issue #23 closed).

## D-073 — Dependencies at their latest versions (2026-12-05)
- **Status:** decided (agent, stack-local under D-013; The maintainer asked for the update)
- **Decision:** every dependency is at its latest release that builds with `rust-version` 1.89. The majors: qtbridge 0.3 → 0.4.1, libmpv2 6 → 7.0.1, rusqlite 0.40 → 0.43. `libc` stays on 0.2 (1.0 is an alpha).
- **Migration:** qtbridge 0.4 drops `QmlMethodInvoker`. Workers now reach a bridge through `QThreadHandle::invoke_mut` with a typed drain method (`Notifier` in `notifier.rs`), so `pumpEvents` and `handOver` are no longer slots. A closure for a bridge that is gone is discarded. The D-050 patch is applied again to the vendored `qtbridge-runtime` 0.4.1, which still cannot choose the application class. libmpv2 7 reports an unavailable property as `PropertyData::None` where 6 dropped the event; `watch_event` drops it, so the behavior is unchanged.
- **Reopen criteria:** a dependency needs a newer `rust-version`, or a release breaks a gate.

## D-074 — Playback preferences and panel presets in Rust (2026-12-17)
- **Status** — Decided under D-003 and D-068, within the existing Qt bridge and settings format.
- **Decision** — Rust maps stored preferences and session controls to player operations. QML handles bindings, gestures, layout and display. A single settings snapshot prevents calls back into the settings bridge while a mutable slot runs.
- **Persistence** — Each panel saves named sets of its backing settings as JSON text in the existing scalar `player/presets/<panel>` entry. The previous object value was rejected. Restoring a preset replaces just that panel's stored rows. Default clears those rows. Session-only controls stay out of the profile.
- **Reopen if** the settings format gains structured values or the set of controls that should persist changes.

## D-075 — Backend optimizations with unchanged screens (2026-12-17)
- **Status** — Decided under D-003 and D-007 at the maintainer's request.
- **Scope** — Keep the QML, JavaScript and video renderer from `b572c04`. The unfinished seek bar substituted a different shape renderer, changing both onboarding previews. Leave the render path and the reference images intact.
- **Decision** — Reuse the scanner's private mpv only after a completed probe. Read mpv lists in bulk where supported, with per-field fallback. Read frame rates and chapter times as doubles because mpv rounds them in JSON. Share queued Qt wakeups while preserving event order. Keep MPRIS position reads independent of full metadata publication. Connect desktop services in their workers and log connection failures there.
- **Reopen if** a supported mpv returns inconsistent list data, a desktop update is lost or a measured regression outweighs the savings.

## D-076 — MediaCone v0.1.0 (2026-12-17)
- **Confirmed by the maintainer** — Publish v0.1.0 on GitHub as MediaCone using an original cone with a play button in its center. This early release leaves the S9 hardening work open.
- **Compatibility** — Keep the original repository URL for v0.1.0 (later changed by D-077), executable, desktop file ID, D-Bus names, XDG directories, setting keys and environment variables under their original identifiers. Change user-facing names, including the audio mixer and MPRIS identity.
- **Design** — Credit Juxtopposed’s [VLC Redesign](https://www.figma.com/community/file/1691465999134370980). The logo, name and introductory copy are intentional exceptions to D-007. Preserve the remaining controls, layout and design references.
- **Distribution** — Provide a dynamically linked Linux x86_64 archive and SHA-256 checksum alongside the tagged source. The project code uses GPL-3.0-or-later (D-010).

## D-077 — GitHub repository name (2026-12-18)
- The maintainer requested that the existing repository use the public name [PerkyZZ999/MediaCone](https://github.com/PerkyZZ999/MediaCone).
- The rename preserves the existing Git history, tags and release assets. The executable, crate names, desktop entry and storage paths retain their existing identifiers.
