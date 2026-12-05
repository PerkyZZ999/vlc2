# Decisions

Owner of all decisions: The maintainer.

## D-001 — Playback engine: libmpv
- **Status:** locked
- **Date:** 2026-10-12
- **Context:** VLC's value is "plays everything". Rewriting codecs and demuxers in Rust isn't feasible.
- **Decision:** use system libmpv (client API + OpenGL render API) through the `libmpv2` crate. The Rust core owns the `mpv_handle`.
- **Rationale:** FFmpeg format coverage, hwdec, libass subtitles, HDR tone mapping and lavfi audio filters all come built in. Proven embedding path.
- **Evidence:** the spike played H.264/AAC through the render API inside Qt Quick (VALIDATION, 2026-10-12).
- **Consequences:** libmpv is usually GPL, which makes the app GPL (D-010). The behaviour of some VLC-specific features (e.g. VLC's own filters) has to be mapped onto mpv/lavfi options.
- **Alternatives:** GStreamer (weaker format coverage, more plumbing); FFmpeg directly (we'd rebuild a player); libVLC (defeats the "rewrite" goal and keeps C-centric architecture).
- **Reopen criteria:** a must-have MVP feature that mpv can't provide.
- **Confirmed by / date:** the maintainer, 2026-10-12 ("Lock as proposed")

## D-002 — UI stack: Qt 6 QML via Qt Bridge for Rust + one C++ video item
- **Status:** locked
- **Date:** 2026-10-12
- **Context:** the design needs blur, popovers, drag-and-drop and a video surface under the UI.
- **Decision:** QML views. Rust backend objects exposed with `qtbridge` (`#[qobject]`, `#[qproperty]`, `#[qslot]`, `#[qsignal]`). A single C++ `MpvVideoItem` (QQuickFramebufferObject) is registered as QML module `Vlc2.Video`.
- **Rationale:** QML is the most mature option for this design, and Qt Bridge is Qt's official Rust API. Custom scene-graph items aren't exposed by Qt Bridge, so a little C++ is unavoidable.
- **Evidence:** spike build plus video rendering inside QML (VALIDATION, 2026-10-12).
- **Consequences:** needs Qt ≥ 6.10, a C++ toolchain and the Qt runtime when packaging.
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
- **Decision:** develop against CachyOS system Qt (must be ≥ 6.10) and system libmpv, found through `qmake6` on PATH.
- **Rationale:** a Qt Bridge requirement; the system packages keep the build simple.
- **Reopen criteria:** the distro Qt is under 6.10, or Qt Bridge needs a newer version.
- **Confirmed by / date:** the maintainer, 2026-10-12 ("Lock as proposed")

## D-005 — MVP platform: Linux x86_64 (KDE Wayland/X11)
- **Status:** locked
- **Decision:** MVP targets the maintainer's CachyOS. Windows comes after MVP (L-006), then macOS.
- **Rationale:** the developer's daily machine; Qt Bridge's macOS support is experimental.
- **Reopen criteria:** the maintainer wants Windows in the MVP.
- **Confirmed by / date:** the maintainer, 2026-10-12 ("Lock as proposed")

## D-006 — Local-only development until MVP
- **Status:** locked
- **Decision:** the code lives in `<repo>` with local git. Nothing is pushed to `PerkyZZ999/vlc2` until the maintainer calls MVP.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-007 — Figma is the visual source of truth; pixel-perfect acceptance
- **Status:** locked
- **Decision:** every screen and component is built to match its Figma frame (R-001). Missing states are asked about, not invented.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-008 — Persistence: SQLite library DB + TOML settings
- **Status:** assumption
- **Decision:** `rusqlite` for library, history and playlists; `serde` + TOML for settings, both under XDG dirs.

## D-009 — Video surface uses the OpenGL scene graph backend
- **Status:** assumption
- **Decision:** force `QSGRendererInterface::OpenGL`; `QQuickFramebufferObject` hosts the mpv render context.
- **Reopen criteria:** HDR passthrough or Vulkan-only requirements → migrate to `QQuickRhiItem`.

## D-010 — License: GPL-3.0-or-later
- **Status:** proposed (needed before public release, not before coding)
- **Rationale:** compatible with GPL libmpv, LGPL Qt/Qt Bridge and Apache/MIT crates.

## D-011 — Branding
- **Status:** locked
- **Decision:** keep the "VLC" name and cone from Figma during local development. Rename and rebrand before any public release (a blocker in RELEASE.md), because they are VideoLAN trademarks.
- **Reopen criteria:** VideoLAN grants permission, or the project goes public.
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-012 — Interaction states and motion not in Figma
- **Status:** locked
- **Decision:** the agent designs hover, pressed, focus, disabled, empty, loading and error states, and motion, so they fit the design language. They use only Figma tokens (e.g. hover = one BG step lighter, pressed = Accent/Dim, focus ring = Accent/Main, shown only for keyboard focus). Motion runs 120–200 ms with ease-out. Every derived state is documented in `docs/design/STATES.md` and shown to the maintainer in the slice demo.
- **Rationale:** the maintainer: "use your logic and implement states that fit with the design and that are nice."
- **Reopen criteria:** the maintainer dislikes a derived state, or Figma adds state frames (Figma then wins).
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-013 — Always use the latest dependency versions
- **Status:** locked
- **Decision:** use the latest stable versions of all crates, the Rust toolchain (edition 2024), Qt, mpv and tooling. Check crates.io and the distro repos at the start of every slice and bump.
- **Rationale:** the maintainer: this is a modern rewrite, so it should stay current.
- **Consequences:** more frequent upgrade work, and pre-1.0 crates (`qtbridge`) may break. If the newest version breaks the build, pin the last working version temporarily, record it here with a revisit note, and file an upstream issue if relevant.
- **Reopen criteria:** a release-stability phase (e.g. a freeze before public release).
- **Confirmed by / date:** the maintainer, 2026-10-12

## D-014 — Bundle Inter 3.19, not Inter 4
- **Status:** assumption (agent decision, reversible)
- **Date:** 2026-10-12
- **Context:** S0 bundled Inter 4.1 (latest, D-013). On real screens its text was ~10 % heavier and ~0.5 % wider than the Figma renders.
- **Decision:** bundle Inter 3.19 (`Inter Hinted for Windows/Desktop/*.ttf` from the rsms/inter v3.19 release, drawn unhinted).
- **Evidence:** same scenes, same renderer, only the font swapped: Player 247:445 max ΔE00 12.4 → 7.9 and text ink error +10 % → +2…6 %; Toggle max ΔE00 2.11 → 1.60; Open network stream 0.67 % → 0.17 % of pixels (after the button fix both ways). Figma's built-in "Inter" is the 3.x family.
- **Consequences:** an exception to D-013 for this one asset; pixel fidelity (D-007) wins. The bundled files are renamed to the family "Vlc2 Inter" (`tools/rename-font.py`): this machine has Inter 4 installed as "Inter", and Qt silently used it instead of the bundled files whenever they were loaded from resources or an absolute path. Every earlier embedded render was therefore drawn with the system font.
- **Reopen criteria:** the Figma file is switched to Inter 4 / Inter Variable.

## D-015 — The onboarding page's shortcuts are authoritative
- **Status:** locked
- **Decision:** where the Figma onboarding "Shortcuts" page and the "Keyboard Shortcuts" dialog disagree (N / P against < > for previous / next item), the onboarding page wins; its other keys become defaults too. The dialog's frame keeps N / P as a drawing only.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-016 — Light theme is derived
- **Status:** locked
- **Decision:** screens without a light Figma frame (library, settings, menus, dialogs, onboarding) get their light colours derived from the tokens of the one light frame (2425:13624). Figma wins wherever it later adds light frames.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-017 — Bundle DM Mono
- **Status:** locked
- **Decision:** DM Mono Regular (OFL) ships with the app as "Vlc2 DM Mono", like Inter.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-018 — Playlist management actions
- **Status:** locked
- **Decision:** the playlist context menu gets Rename and Delete; a playlist's entries get "Remove from playlist" in their file menu. Figma shows none of them; they use the existing menu and dialog styles.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-019 — Menu rows without a feature
- **Status:** locked
- **Decision:** rows of menus and panels whose feature is not built stay visible, dimmed and inert (as now), not hidden.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-020 — Open questions are decided, not asked
- **Status:** locked
- **Decision:** when a design question comes up, the agent picks the recommended option, records it here (as an assumption) and keeps going; The maintainer reviews afterwards.
- **Confirmed by / date:** the maintainer, 2026-10-14

## D-021 — What a profile is
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's "Profiles" menu (6648:20666) shows Movies, Shows, Music, Work and New but not what a profile holds. A profile is a named set of the Settings window's values; switching keeps the current values under the old profile and loads the new one's; New copies the current values. The four Figma profiles exist from the start, Movies first.
- **Reopen criteria:** the maintainer wants profiles to cover something else (shortcuts, theme only, per-folder use).

## D-022 — The light player is frameless
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's dark player (247:445) holds the video in a rounded frame between opaque bars; its only light player (2425:13624) shows the picture full-bleed under 75 % bars with no frame. Each theme follows its frame: dark framed, light frameless. Also from that frame: no 20 % shade over the volume meter in light, and the library list keeps its fixed greys in both themes.
- **Reopen criteria:** the maintainer prefers one layout for both themes, or Figma adds a framed light player.

## D-023 — What the compact Home lists
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's `sidebar` variant "home" (1106:5633) shows five groups of three. Continue Watching, Listen Again and Frequently Visited Folders are the full Home's shelves. "Frequently Visited Playlists" are the playlists whose entries were played most (no separate visit count is kept), "Frequently Listened Artists" the artist tags with the most plays; an artist row plays that artist's songs. A heading's chevron opens the matching section (Recent, Music, Videos, Playlists, Music); empty groups are left out; the item count is the number of files in the library. The "TV Channels" group below the frame's edge is not built (there are no channels).
- **Reopen criteria:** the maintainer wants playlist visits counted, an artist page, or the channels group.

## D-024 — The mini-player moves between the bottom corners
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma shows the mini-player bottom-left in the list view (970:3792) and bottom-right in the same view with the add button (970:3308), with nothing saying what decides the corner. Dragging its picture sideways moves it; on release it goes to the nearer bottom corner, which is remembered (`library/mini-player/left`). Bottom-right is the default.
- **Reopen criteria:** the maintainer wants the corner tied to something else (view mode, sidebar state) or free placement.

## D-025 — The bars hide after 3 s until "Hide after" is set
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's Interface settings draw the "Hide after" slider (0 to 10 s, 20 ticks) with its thumb at about 0.45 s. Hiding the floating bars that fast would make them hard to reach, so while the row is untouched they hide after 3 s (as since W-021); once moved, the slider decides (0 to 10 s, at least 0.5 s; wired in `Main.qml`). The slider keeps Figma's thumb until then, so the settings page still matches Figma.
- **Reopen criteria:** the maintainer wants the untouched delay to be what the slider shows.

## D-026 — Recordings: local files are cut with ffmpeg, streams are written by mpv
- **Status:** assumption (agent decision under D-020)
- **Decision:** Record (Shift+R, the player menu's Record row) starts and stops a recording into "Save recordings to" (the videos folder by default), as `vlc2-record-<time>.mkv`. mpv's `stream-record` only writes what its demuxer reads after recording starts (it reads ahead), and on MKV sources it writes broken timestamps. mpv's encoder cannot copy streams either. So for a local file, the span between the positions where recording started and stopped is copied out of the file with the `ffmpeg` program (`vlc2_core::clip`, stream copy from the keyframe at or before the start), when recording stops or the file ends. A stream, or a local file when `ffmpeg` is not installed, is written by mpv's `stream-record` while it plays. "Record without re-encoding when possible" is always the case, so the row only stores its value.
- **Consequences:** `ffmpeg` becomes an optional runtime dependency (packaging should recommend it). Seeking while recording a local file records the whole span between the two positions, not what was watched.
- **Reopen criteria:** a libavformat binding in the build (remux in process), or the maintainer wants recordings to follow seeks.

## D-027 — Network lists the playlists of streams
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's `sidebar` variant "network" (858:5294) lists "Add Network Stream", then "Podcasts" and "Radio" with the streaming icon. The Playlists variant shows other playlists, Home has a "Latest Streams" shelf ("TV Channels"), and Open Network Stream's "Playlist Name" field suggests "Favorite TV Channels". So the Network section lists the playlists whose entries are all network URLs (`Playlist::streams`), such as the ones Open Network Stream saves, with "Add Network Stream" / "+" opening that dialog. Playlists lists the other playlists. Home's compact view beside the player gains "Latest Streams" (newest stream playlists first; streams are not in the play history). There is no network share browsing (SMB, UPnP).
- **Reopen criteria:** the maintainer wants network shares or service discovery under Network.

## D-028 — Info icons explain their row in a tooltip
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma puts an info icon after 149 settings labels but draws no tooltip. Resting the pointer on an icon for 0.4 s shows a box under it (`controls/HoverTip`, D-030): the menus' tokens (bgB2 with a bgA4 border, radius 6), 13 px fgA2 text wrapped at 280 px. The texts (`settings/SettingsHelp.js`) say in one sentence what the row does in this app; rows with nothing behind them yet end with "Not available yet."
- **Reopen criteria:** the maintainer or Figma gives a tooltip design or other wording.

## D-029 — "Properties & Metadata" is a read-only dialog of its own
- **Status:** assumption (agent decision under D-020)
- **Decision:** Figma's file menu has "Properties & Metadata" but no frame for it. It opens a 640 x 560 dialog in the shell of the Figma dialogs (`DialogFrame`): File (name, folder, size, modified), Media (title, artist, length, format, last played) and a section per stream (codec, picture size and frame rate, channels and sample rate, language, name), as label / value rows in the settings' greys. The streams come from a private mpv that opens the file paused (`vlc2_core::probe`, on a worker thread); nothing in it can be edited.
- **Reopen criteria:** a Figma frame for it, or the maintainer wants tags editable.

## D-030 — Visible hover and press, tooltips on icon buttons, one-click folders
- **Status:** decided (the maintainer, 2026-10-18: "Buttons doesn't have any hover states", "a tooltip that tells the user what that button title is", "it should only need a single left mouse click")
- **Decision:** D-012's hover (transparent → bgA4, 1.1:1 against the #0E0E0E window) could not be seen. Hovered controls now step to `hoverBack` (bgA1) and pressed ones to `pressBack`; hovered icons and labels lift 40 % toward fg1 (`Theme.lift`); pressed icons shrink to 92 %. Colours fade in 120 ms, ease-out. Every icon-only control shows its accessible name in a `HoverTip` after 0.5 s: below it, or above where the window ends. Library cards get a light veil on hover; file cards also show a play button that plays them with one click. Folders and playlists open on a single click; files still play on a double click. A folder does not open within a double-click interval of the previous one (`library/OpenGuard.js`), so a habitual double-click opens one folder, not two. Durations follow KDE's animation speed (`AnimationDurationFactor`; 0 turns them off), and are 0 in `--screenshot` runs. Qt's own dialogs (the colour picker) use the Basic style, because KDE's Breeze style fails on them.
- **Reopen criteria:** Figma adds hover or pressed frames, or the maintainer wants files to play on one click too.

## D-031 — Shared information sheets and queue sorting
- **Status:** assumption (agent decision under D-020, 2026-10-18)
- **Decision:** extend D-029's 640 x 560 read-only dialog into `InfoDialog`, shared by file properties, About, folder Info and playlist Properties. About shows the app version, design credit, runtime mpv / FFmpeg / Qt versions and settings folder; the licence remains undecided under D-010. Folder Info reads recursive indexed video, song and folder counts and known duration, without walking the filesystem. Playlist Properties shows count, file/stream kind, known duration and entries in their saved order. Unknown totals, creation dates and scan dates are not invented. A failed folder query shows an error instead of zero counts. File names and metadata are plain text.
- **Decision:** both queue headers use `QueueSortMenu`: Title A-Z / Z-A (case-insensitive, digit runs compared numerically), Shortest First (unknown durations last), By Folder (full path). Equal keys retain their order; moves preserve the playing entry. The menu uses the existing `OptionMenu` style; Figma draws the button but no menu for it.
- **Reopen criteria:** a Figma design for these sheets or sort choices, or the maintainer wants different fields/orders.

## D-032 — Stereo Mode Test uses a separate audio-only player
- **Status:** assumption (agent decision under D-020, 2026-10-19)
- **Decision:** the audio panel's existing Test button plays 1.4 s of quiet signal: 440 Hz in the left source channel for 0.6 s, a 0.2 s gap, then 660 Hz in the right for 0.6 s. A private libmpv instance generates it locally through lavfi, using the configured output driver/device, speaker layout, audio filters (including Stereo Mode), volume limit, volume and mute captured after preceding playback commands. No asset, download, new dependency or external program is needed. Playback and its queue keep their state; sound can mix with the current media. Reverse swaps the source channels; Mono sends both to both speakers. Mute remains silent.
- **Decision:** only one test may run; the button dims until completion. Worker playback is bounded to five seconds after initialization; failures are logged and shown through the player's existing on-screen messages. The worker is joined on engine shutdown. Output/filter changes made during a test apply to the next test.
- **Reopen criteria:** the maintainer wants media paused/ducked during the test, spoken channel labels, cancellation, or a different test signal.

## D-033 — Link attachments remain responsive and preserve existing tracks
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** download subtitle/audio links on a worker; apply the result and library changes on the Qt thread. The existing name prompt stays open with progress, disables repeat submission and retains a failed address for retry. Closing it invalidates the request, so a late result cannot attach tracks or reopen the prompt; the bounded download may finish in the cache.
- **Decision:** cache each URL in its own stable hash directory, preserving its decoded file name for folder/playlist matching. Reject decoded separators and control characters. Write to a unique partial file and rename only after success; a failed retry preserves the previous download. Curl remains limited to HTTP(S), including redirects, 30 seconds and 20 MB. Existing cached attachments remain readable.
- **Decision:** refresh the open attachment form when the library changes. Saving folder/playlist matches adds to existing tracks; single-file checkboxes retain their explicit selection. The browser grid reads its saved preference declaratively; only choosing a view writes it, avoiding a startup binding loop.
- **Reopen criteria:** concurrent link prompts, a download manager, or the maintainer wants cancellation to terminate network transfer rather than discard its result.

## D-034 — The system log rows use syslog, read at start
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the app's own messages go to syslog through `libc` (journald stores them with identity and facility), not a journald-only crate, so the Facility row means something. The facility list is User, Daemon and Local 0-7 (Figma shows only "User"). Settings are read once at start; a change applies after a restart, as the help tips say. mpv's messages stay in the log file.
- **Reopen criteria:** the maintainer wants the change applied live, more facilities, or mpv's messages in the system log too.

## D-035 — Track popups go through notify-send
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the desktop notification is sent by the `notify-send` program (libnotify), like `curl` and `ffmpeg` elsewhere, instead of a new D-Bus crate. Choices: Never, When minimized (default, as Figma shows), Always. Title or file name, then the artist; icon name `vlc`; 4 s.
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
- **Decision:** next, in order: Log details, Deinterlacing method, Pause when another app uses audio, album / track / disc sorting, thumbnails while scrubbing. The whole tree is formatted with `cargo fmt --all` in its own commit.
- **Reopen criteria:** the maintainer changes any of these, or Figma adds the waiting designs.

## D-038 — The app writes the log file itself
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** mpv's `log-file` always records at `-v -v`, so "Log details" could not work through it. The core writes both formats from `mpv_request_log_messages` at the chosen level (Errors only `error`, Warnings `warn`, Everything `debug`). Plain lines are `[level][prefix] text`, without mpv's timestamps.
- **Reopen criteria:** the maintainer wants timestamps or mpv's exact log format back.

## D-039 — Deinterlacing methods
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the Method list is Automatic, Bwdif, Yadif, Yadif (2x): the FFmpeg deinterlacers mpv can run. VLC 3's Discard, Blend, Mean, Linear, X, Phosphor and IVTC have no FFmpeg filter of the same meaning and are left out (Figma shows only "Automatic").
- **Reopen criteria:** the maintainer wants more methods (for example `w3fdif` or `estdif`).

## D-040 — Album, track and disc orders
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** after a scan the worker probes each song not read yet (library v9 `tags_read`) for album, track and disc tags; the first number counts ("3/12" is 3). Album orders keep disc then track order inside an album and put untagged songs first, like the artist orders; track and disc orders put untagged songs last. A song is read once; a changed file is not read again until it is removed and added back.
- **Reopen criteria:** the maintainer wants untagged songs placed differently, or tags refreshed when a file changes.

## D-041 — Pause when another app uses audio
- **Status:** decided by the maintainer (2026-10-20)
- **Decision:** pause only when another app plays sound for 2 s or longer; ignore system and notification sounds; never resume by itself; off by default. Figma shows the switch on; the default differs on purpose.
- **How (agent, 2026-10-20):** every 0.4 s while the row is on, `pactl -f json list sink-inputs` (PulseAudio or PipeWire's Pulse server) lists the playback streams. A stream counts when it is not paused, belongs to another process, and its `media.role` is not `event`, `notification`, `a11y` or `test`; after 2 s of it, playback pauses once. The same stream counts again only after it stops. Without `pactl` the row does nothing and the log says so. The row shows off until set (`SettingsOptions.defaults`).
- **Reopen criteria:** the maintainer changes the default or wants auto-resume.

## D-042 — Seek bar pictures
- **Status:** assumption (agent decision under D-020, 2026-10-20)
- **Decision:** the bar has 100 places; pointing at or dragging over a place asks for its picture, taken at the keyframe before that time (fast, not exact), 320 px wide and shown at 160 px in the time bubble above the time (the bubble's look is derived: Figma draws only the time). One worker makes the newest wanted picture and drops older wishes. Pictures are kept in the cache under `scrub/<file key>/<place>.jpg`, keyed by path, size and change time; nothing trims that folder yet. Local video files only: music, streams and discs get the time alone. On by default, as in Figma.
- **The maintainer (2026-10-21):** keep this bubble layout until Figma has a frame for it.
- **Reopen criteria:** Figma gains a frame for the bubble; The maintainer wants exact frames, more places, or a cache size limit.

## D-043 — Video item stays a framebuffer object item (D-009 unchanged)
- **Status:** agent decision, the maintainer asked for the trial (2026-10-21)
- **Decision:** keep `QQuickFramebufferObject` on OpenGL. A `QQuickRhiItem` prototype (local branch `rhi-video-item`, 039c0f1, OpenGL backend) passed every check but used the same CPU in the 5-minute 4K60 runs (10 % vs 10 % for H.264 and AV1). It moved about 0.5-1 point from the main thread to the render thread, with no total gain. Qt still syncs the scene on the main thread for every video frame with either item.
- **Reopen criteria:** a Vulkan path, or a render path that does not update the item for every video frame; Qt changes `QQuickRhiItem`.

## D-044 — Files opened from the file manager go to the open window (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** "Apply to files opened from the file manager" keeps VLC 3's meaning: with it on, a launch from the desktop entry (`vlc2 --from-file-manager %F`, `packaging/vlc2.desktop`) hands its files to the running window even when "Only allow one VLC window" is off; other launches open their own window. Either setting makes a window listen on the D-036 socket; a later listening window takes the socket over. Like D-036 it applies from the next start.
- **Decision:** Figma draws the row dimmed (opacity 0.3); it is a normal, usable row (`SettingsHelp.usable`). The visual case `Settings@6542:15251` masks that row (230,150,800,42); the rest of the frame still compares (0.140 %).
- **Reopen criteria:** a sandbox without the shared runtime directory, or a file manager that launches without the desktop entry.

## D-045 — First-run folder falls back to home (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** the first-run page proposes the desktop's Videos folder, or the home folder when the desktop names none (it was empty before).

## D-046 — Window decorations and "Play video inside main window" are dropped rows (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** both rows stay, dimmed and inert like the D-037 drops, their tips saying "Not available" and why: the app draws its own frameless title bar (Figma), and it has a single window, so video always plays inside it.

## D-047 — "Collect playback statistics" opens the statistics overlay at start (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** with the row on, the player opens mpv's statistics overlay (the playback panel's "Show Statistics") as soon as the video item is ready; the panel's switch shows it on and still closes it. Nothing is written to disk.

## D-048 — Favorites (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** "Favorite" in the file and playlist menus marks or unmarks; the row shows Figma's filled `favorite-active` icon while marked. Storage: `favorited_at` on `media` and `playlists` (migration v10), the last marked first; a file is keyed by its path, so rescans keep the mark and a removed file drops out; clearing the history keeps favorites. Home gets a "Favorites" shelf in the existing shelf layout (not in Figma; The maintainer, 2026-10-21).
  - Unit C2 implementation: LibraryBridge.setFavorite/isFavorite/setPlaylistFavorite/isPlaylistFavorite; menu rows re-read the mark on each library revision.
  - Unit C3: Home "Favorites" shelf after Listen Again, in the Listen Again layout: marked media (last marked first), then marked playlists, 12 at most. Its heading opens nothing yet (no Favorites section in Figma).

## D-049 — Confirmation and error dialogs (2026-10-21)
- **Status:** decided (the maintainer, 2026-10-21)
- **Decision:** with "Show confirmation and error dialogs" on (off by default, as in Figma), Delete Playlist and Clear History Now ask first in a `DialogFrame` dialog with Cancel and the action; a file that cannot be played shows a dialog with OK only, reading "“<file>” could not be opened." (the maintainer, 2026-10-22: the player's own reason only repeated it). With the row off, both actions run at once, and the player's own failure notice is the only error shown.

## D-050 — System tray icon (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22)
- **Decision:** the app object is a `QApplication` (Qt Widgets), so Qt.labs.platform's `SystemTrayIcon` can use its widget fallback; `qtbridge-runtime` 0.3.0 is vendored under `vendor/` with that one change (`QApp::new`) and patched in through `[patch.crates-io]`.
- **Decision:** with "Show a system tray icon" on (the default) and a tray on the desktop (`SystemTrayIcon.available`), the icon (`vlc` theme icon) carries the desktop's native menu: Show/Hide, Play/Pause, Previous, Next, Quit; Play, Previous and Next are disabled with nothing loaded. A left click raises the window. "Start minimized to the tray" hides the window at start only while the icon is really there, so with no tray the window starts shown and no icon is made. Closing the window still quits.
- **Reopen criteria:** qtbridge gains a way to choose the application class (drop the vendored copy), or the maintainer wants closing to hide to the tray.

## D-051 — Spatial audio after VLC 3 (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "do it like VLC 3, adapted to mpv")
- **VLC 3:** the `spatialaudio` module renders binaural sound on headphones from an HRTF `.sofa` file (`hrtf-file`, bundled), or decodes for loudspeakers; the `headphone` channel mixer places virtual speakers in a room without a file.
- **Revised (the maintainer, 2026-10-22: "must work on any Linux distro"):** the filter is chosen at runtime from what the libavfilter loaded with mpv actually has (`vlc2_core::has_filter`: `avfilter_get_by_name` looked up in-process, so it is mpv's own library, not the `ffmpeg` CLI; if the symbol cannot be found, only filters with no external library are assumed). Nothing is hardcoded to one machine. This matters because an `af` that names a missing filter leaves mpv with no sound at all.
- **Decision:** "Spatial audio" on adds one filter to mpv's `af` lavfi chain, after the colouring effects (stereo modes, equalizer, karaoke, widening, chorus) and before the compressors. Each mode walks its list and takes the first filter the library has; the last step is `pan`, present in every build, so it never silently does nothing. The modes (the Figma row shows "Headphone virtualization"; the list is ours):
  - **Headphone virtualization:** `sofalizer` (needs libmysofa) with the first `.sofa` in `~/.local/share/vlc2/hrtf/` or libmysofa's `/usr/share/libmysofa/` → `headphone` with the first multichannel HRIR `.wav` in `~/.local/share/vlc2/hrtf/` (fed through `amovie` inside the graph, `hrir=multich`) → `bs2b=profile=cmoy` (needs libbs2b), the closest file-free stand-in for VLC 3's headphone mixer → `crossfeed` → a `pan` crossfeed (a fifth of each side into the other).
  - **Crossfeed:** `crossfeed` → `bs2b` → the `pan` crossfeed.
  - **Speakers (5.1 upmix):** `surround=chl_out=5.1` (VLC 3's loudspeaker side) → a `pan` 5.1 upmix.
  - A file path the graph cannot hold unescaped (spaces, `:` and the like) skips that step.
- **Tests:** `spatial_audio_picks_the_best_filter_the_library_has` runs the choice against fake filter lists (it fails on the old fixed `bs2b` choice); `mpv_plays_each_fallback_spatial_chain` plays the `pan`-only chains through real mpv.
- **Reopen criteria:** the maintainer wants a SOFA or HRIR file bundled or picked in Settings (no Figma row today), or a different mode list.

## D-052 — Visualizer after VLC 3 (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "do it like VLC 3, adapted to mpv")
- **VLC 3:** the visualization replaces the video of an audio-only file (Spectrometer, Scope, Spectrum, VU meter, Goom, projectM).
- **Decision:** the Figma row's choices (Disabled, Spectometer, Scope, Spectrum, Waveform) map to libavfilter through mpv's `lavfi-complex` (the first audio track is split: one branch to the speakers, the other drawn): Spectometer `showcqt` (VLC's spectrometer, as notes), Scope `showwaves` line (VLC's scope), Spectrum `showfreqs` bars on log scales (VLC's spectrum), Waveform `showwaves` filled, one channel above the other; VLC orange where the filter takes a colour. Goom and projectM have no libavfilter counterpart and are not offered (the row's list is Figma's).
- **Decision:** only audio-only files are visualized (the `music` media flag): while a visualizer is on they play in the video layout, as in VLC 3; "Disabled" brings back the music layout. "Visualization size" (Small / Match window / Large) is the drawing's resolution, 640×360 / 1280×720 / 1920×1080; mpv always scales it to fill the player.
- **Revised (2026-10-22, with D-051):** the analysers have no external library but a distro can still disable a filter, so the graph is checked the same way: a missing analyser gives way to the next one the library has (the chosen one, then Spectrum `showfreqs`, Spectrometer `showcqt`, Scope `showwaves`); with none, or no `asplit`/`format`, there is no visualizer and the file stays in the music layout. Test: `a_visualizer_gives_way_to_one_the_library_has`.
- **Known limit:** mpv applies a changed `lavfi-complex` only when a file starts, so turning the visualizer on or off (and the first video after a visualized song) restarts the current file where it was; the restart takes a fraction of a second.
- **Reopen criteria:** the maintainer wants the visualizer inside the music layout (needs a Figma frame), or other modes.

## D-053 — Pitch shift only where libavfilter can do it (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "skip the pitch filter and show a short on-screen note")
- **VLC 3:** its `scaletempo_pitch` audio filter is built in, so VLC never lacks a pitch shifter.
- **Decision:** "Pitch shift" goes through libavfilter's `rubberband` (`lavfi=[rubberband=pitch=…]`, last in the `af` chain), chosen like D-051 from what the linked library has. Without it (FFmpeg built without librubberband) the pitch filter is left out, so the rest of the chain still plays, and mpv's on-screen text says "Pitch shift unavailable: this FFmpeg has no rubberband" for 3 s, once per pitch value asked for. This replaces mpv's own `rubberband` audio filter, whose librubberband is a separate build choice of mpv.
- **Reopen criteria:** a pitch shifter out of always-present filters (`asetrate`+`atempo` needs the input rate), or a note in the Settings row instead of the picture.

## D-054 — Artwork from the file, or also from its folder (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "W-063 artwork dropdown list")
- **VLC 3:** besides the file's own picture, its `folder` art finder (`modules/meta_engine/folder.c`) takes `Folder.jpg`, `AlbumArt.jpg`, `cover.jpg`, `front.jpg` and the like beside the file; downloading art from the internet is a separate "Album art policy".
- **Decision:** "Fetch titles and artwork" lists "From the file only" (Figma's value, the default) and "From the file and its folder". With the second, a music file without cover art gets the first of VLC 3's names in its folder (case ignored) as its library picture (`vlc2_library::folder_artwork`); its thumbnail is cached apart, so switching back shows the file's own picture again. Titles always come from the file. No internet choice: nothing fetches metadata online.
- **Reopen criteria:** an online artwork source, or folder art in the player's music layout too.

## D-055 — The app ends without libc's exit handlers (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "find the root cause of the intermittent vlc2 segfault ... fix it")
- **Evidence:** gdb on a stress loop of the app flows (2 crashes in 4 runs): `std::process::exit` ran libc's exit handlers, freeing Qt's statics (`QThreadStorageData`, font database) while QSGRenderThread was still in `QRhi::endFrame`. Dropping the engine first instead crashed in Qt's own teardown (`~QQuickWindow` → `QQuickItemPrivate::derefWindow`).
- **Decision:** after `exec` returns, `main` flushes stdio and calls `_exit`. Settings, library and logs are already written by then, and Rust destructors never ran at exit before either. Stress loop after the fix: 10 runs, 0 crashes.
- **Reopen criteria:** something that must run at exit (a final save, a lock file), which then goes before `quit_now`.

## D-056 — Open Disc: DVD, Blu-ray or audio CD from a udisks drive (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "Open Disc picker: the Open Network Stream dialog layout, a drive DropdownMenu from udisks, and a Disc type segmented control")
- **VLC 3:** "Open Media → Disc" offers DVD, Blu-ray, Audio CD and SVCD/VCD, a "No disc menus" box, a device field and starting title / chapter / audio and subtitle track.
- **Decision:** the dialog in Open Network Stream's layout: "Disc Type" (DVD / Blu-ray / Audio CD; mpv plays no VCD and no DVD menus, so neither is offered) and "Disc Device", the optical drives udisks reports (`busctl --system ... GetManagedObjects`, drives whose media compatibility is optical). Play opens `dvd:///dev/srN`, `bd:///dev/srN` or `cdda:///dev/srN` from the first title or track; without a drive the field says "No disc drive found" and Play is off. The segmented control and the closed dropdown are now shared controls (`SegmentedControl`, `DropdownField`), drawn as in Settings. Ctrl+D opens it, as the menu says.
- **Reopen criteria:** starting title, chapter or track; DVD menus once mpv has them; a drive appearing while the dialog is open.

## D-057 — Open Capture Device: a V4L2 camera and a PipeWire audio source (2026-10-22)
- **Status:** decided (the maintainer, 2026-10-22: "Capture Device: the same dialog with v4l2 video and PipeWire audio dropdowns")
- **VLC 3:** "Open Media → Capture Device" in "Video camera" mode names a video device (`v4l2://`, `/dev/video0` by default) and an audio device (none by default), with advanced options (standard, size, frame rate).
- **Decision:** Open Network Stream's layout with "Video Device" (each V4L2 device's first node in `/sys/class/video4linux`) and "Audio Device" (PipeWire `Audio/Source` nodes from `pw-dump`), each with "None". Defaults as VLC 3: the first camera, no sound. A camera plays as `av://v4l2:/dev/videoN`; its sound as `av://pulse:<node>` through PipeWire's Pulse server, added as an `audio-file` option for that file only (mpv `loadfile ... replace -1 <options>`, `Player::open_with`), so the next file has none. Sound alone plays by itself. No advanced options. Ctrl+C opens it as in VLC 3; a focused text field still copies.
- **Reopen criteria:** size, frame rate or standard choices; TV tuners; devices appearing while the dialog is open.

## D-058 — The playback panel's Audio Visualizer is D-052's setting (2026-10-23)
- **Status:** decided (agent, within D-052; Figma 2372:8639 draws the dropdown)
- **Decision:** the playback panel's Audio Visualizer row is the Settings row "audio/visualization/visualizer" shown in the player: the same five choices, and a choice there is stored and applied like one made in Settings. Its open list draws Figma's two-tone icon before each visualizer (none before Disabled, as Figma hides it); the shared `DropdownMenu` takes an optional icon per row for it.

## D-059 — Subtitle timeline on the seek bar (2026-10-23)
- **Status:** assumption (agent decision under D-020; Figma draws the bar once, 3744:12361, and the switch in the playback panel)
- **Reading of Figma:** both time labels carry "*" (01:50* and 02:40*) with the handle in the middle, so the bar shows a stretch of the file, not all of it; at that scale the marks are 0.5–4.6 s long, the length of subtitles. "+" / "-" zoom and "<" / ">" move the stretch.
- **Decision:** with "Show Subtitle Timeline on Seekbar" on (stored as `player/playback/subtitle-timeline`, off by default as drawn) and a selected subtitle track that has cues, the video control bar shows Figma's "sub timeline" bar: each cue a mark (white 14 %), the window's start and end in the time labels with "*". It opens on one minute and turns the page when the position leaves it; "+" halves the span (to 10 s), "-" doubles it until it is the whole file, where the labels show position and length again; "<" / ">" move half a span and stop the page turning until the next seek. Music keeps its waveform bar.
- **Cues:** `vlc2_core::subtitle_cues` asks `ffprobe` (installed with ffmpeg, which recording already needs) for the track's packet times, by mpv's `ff-index`, in the media file or in the external subtitle file; on a worker thread, local files only. Packets without a duration (PGS) last until the next one, and tiny ones (≤ 64 bytes) only clear the screen.
- **Reopen criteria:** the maintainer reads the frame differently (e.g. the whole file with marks), or streams need marks.

## D-060 — No PipeWire probe without a PipeWire server (2026-10-23)
- **Status:** assumption (agent decision under D-020)
- **Evidence:** in a session with libpipewire but no PipeWire server, plain mpv 0.41 (libpipewire 1.6.10) never answered in 15 of 100 device-list requests and 10 of 60 file opens with its default outputs; with `ao=pulse,alsa` 0 of 60. The core thread waits in `pw_thread_loop_stop` (VALIDATION.md, 2026-10-23). Systems with PulseAudio as the server and libpipewire installed (common on older Ubuntu and Debian) are in this case.
- **Decision:** at start the player connects to the socket libpipewire would use (`PIPEWIRE_REMOTE`, `PIPEWIRE_RUNTIME_DIR` or `XDG_RUNTIME_DIR`, `pipewire-0`). If nothing answers, mpv's `ao` is `pulse,alsa,jack` and the device list is not observed, so "Output device" and the audio panel list no devices there; playback goes to the server's default. With `VLC2_AO` (the tests) the device list is not observed either.
- **Reopen criteria:** an mpv or libpipewire release without the stall (re-run the bare-mpv loop), or a device list that does not go through mpv's PipeWire probe.

## D-061 — The video "waveform" control bar waits for Customize Player (2026-10-23)
- **Status:** assumption (agent decision under D-020; The maintainer was asked on 2026-10-23 and did not choose)
- **Decision:** Figma's "waveform" Controls variant (2139:8124) for video has no switch outside "Player - customize" (L-001, post-MVP), so it is not offered before Customize Player. Music keeps its waveform bar.
- **Reopen criteria:** the maintainer wants it sooner (a playback panel switch would be UI not in Figma).

## D-062 — Zero-copy hardware decoding stays the default (2026-10-23)
- **Status:** decided (the maintainer, 2026-10-23: "keep as recommended")
- **Decision:** VA-API decoding keeps mapping frames straight into GL (CPU ~10 % at 4K60). The Intel driver crash on switching files while a video still decodes (about once in 70–140 such switches, VALIDATION.md "Soak") is accepted for now and reported upstream; copy-back (43–58 % CPU at 4K60, dropped frames) is not used. Draft report: `docs/upstream/mpv-vaapi-render-api-crash.md`.
- **Reopen criteria:** the crash shows up in the maintainer's daily-use trial, a fixed mpv or driver release (re-run `tests/soak/run.sh`), or a workaround found in the render path.

## D-063 — MPRIS2 for the desktop's media controls (2026-10-23)
- **Status:** assumption (agent decision under D-020; The maintainer asked to fill VLC 3's gaps, docs/project/GAPS_VLC3.md)
- **VLC 3:** its `dbus` control module serves MPRIS2, so media keys, Plasma's and GNOME's media controls, the lock screen and `playerctl` drive it.
- **Decision:** a new Qt-free crate `vlc2-mpris` (module `mpris` of `vlc2-desktop` since D-067; zbus 6, its own runtime threads) serves `org.mpris.MediaPlayer2` and `.Player` at `/org/mpris/MediaPlayer2` under `org.mpris.MediaPlayer2.vlc2` (a second instance adds `.instance<pid>`). Identity "VLC", desktop entry `vlc2`. It reports status, track id per file, URL, title, artist, length, position, volume, rate (0.25–2) and whether there is a next / previous entry, and announces seeks; Play, Pause, PlayPause, Stop, Next, Previous, Seek, SetPosition, OpenUri, Volume, Rate, Raise and Quit act through the player as the app's own controls do. No track list interface (VLC 3 has none either). Without a session bus the app runs without it.
- **Workspace:** zbus 6.1 needs Rust 1.89, so the workspace's `rust-version` is 1.89 (D-013).
- **Tests:** `vlc2-mpris` unit tests on a private `dbus-daemon`; `tests/mpris/run.sh` drives the running app with `busctl`.

## D-064 — VLC 3's command-line options (2026-10-23)
- **Status:** assumption (agent decision under D-020; GAPS_VLC3.md)
- **Decision:** `vlc2` takes VLC 3's names: `-f/--fullscreen`, `--start-time`, `--stop-time`, `--no-audio`, `--no-video` and `--sub-file` act on the files given (mpv options for those files alone: `start`, `end`, `aid=no`, `vid=no`, `sub-files`, the path quoted so commas survive); `-L/--loop`, `-R/--repeat` and `-Z/--random` set the session (`loop-playlist`, `loop-file`, `shuffle`) and win over the Repeat and Shuffle settings; `--play-and-exit` quits when the queue has played, like "When playback finishes: Quit".
- **Tests:** `args` unit tests; `tests/cli/run.sh` starts the app with them and asks mpv.

## D-065 — VLC 3's other player hotkeys (2026-10-23)
- **Status:** assumption (agent decision under D-020; GAPS_VLC3.md)
- **Decision:** 19 more rebindable actions with VLC 3's default keys: very short / medium / long jumps (`Shift` / `Ctrl` / `Ctrl+Alt` + arrows, the Controls settings' skip amounts), faster / slower / normal speed (`]` `[` `=`, 0.1x steps within the playback panel's 0.25x–2x), audio delay up / down (`K` `J`) and subtitle delay up / down (`H` `G`, 50 ms each), cycle aspect ratio (`A`), crop (`C`) and zoom (`Z`), deinterlacing on / off (`D`), A-B loop (`Shift+L`: A, B, off; it ends with the file, as in VLC 3) and go to time (`Ctrl+T`, the current time's input). Each moves the matching row of the playback, video, audio or subtitle panel, so the panels show what the key did, and gives on-screen feedback. The Keyboard Shortcuts dialog lists them in its sections plus "Video" and "Subtitles". `Shortcuts` is now declared by one macro (struct, defaults, `ACTIONS`, `get`, `set`).
- **Also:** media information (`Ctrl+I`) opens Properties & Metadata for the file or stream playing.
- **Not taken:** VLC 3's `L` (loop): `L` is Figma's file browser key.

## D-066 — Playlist files, XSPF included (2026-10-23)
- **Status:** assumption (agent decision under D-020; GAPS_VLC3.md)
- **Evidence:** mpv 0.41 opens M3U, PLS and CUE but answers "Failed to recognize file format" for XSPF, VLC 3's own playlist format.
- **Decision:** files opened anywhere (Open File, the command line, the file manager, drag and drop) that end in `.xspf` play as their tracks' locations, in order, relative ones resolved against the playlist's folder (`vlc2_library::xspf`, roxmltree); other playlists go to mpv as before. Open File gains a "Playlists" filter (`*.m3u *.m3u8 *.pls *.xspf *.cue`) and more media extensions; the desktop entry also claims `application/xspf+xml` and `application/x-cue`. Export Playlist still writes M3U.

## D-067 — Keep the screen on and the computer awake through the desktop portal (2026-10-23)
- **Status:** assumption (agent decision under D-020; found while comparing with VLC 3)
- **Evidence:** "Stop the screensaver during playback" set mpv's `stop-screensaver`, which needs a window of mpv's; with the embedded video (`vo=libmpv`) it did nothing, and nothing kept the computer from suspending during music. VLC 3 inhibits both while it plays.
- **Decision:** while that row is on (as Figma draws it), the app asks the desktop portal's Inhibit (`org.freedesktop.portal.Inhibit`, every desktop with xdg-desktop-portal) to keep the screen awake while a video plays and the computer from suspending while anything plays, and closes the request when playback pauses, stops or the row is turned off. Asked on a thread of its own (`vlc2_desktop::inhibit`), only when the wish changes. The D-Bus crate is now `vlc2-desktop` (modules `mpris` and `inhibit`).
- **Reopen criteria:** a desktop without the Inhibit portal (then `org.freedesktop.ScreenSaver` / logind as fallbacks).

## D-068 — Opened effect sections, presets, and the small leftovers (2026-10-28)
- **Status:** assumption (agent decision under D-020; the agent queue in `TASKS_LIST.md`)
- **Decision:** "Expand Settings" opens the Figma component set for that section (Essential, Crop, Colors, Equalizer, Compressor, Spatializer, Stereo Widener). Geometry, Overlay and Advanced stay closed: Figma does not draw their opened sections.
- **Decision:** Essential's hue, brightness, contrast, saturation and gamma are the settings picture rows. Sharpen is mpv `sharpen`, neutral in the middle of the bar. The equalizer bands and preamp are the settings equalizer, and moving one turns the equalizer on. The compressor bars scale from the position Figma draws to the number it prints, and become one `acompressor=…` line while Compressor is on. Crop's four edges set mpv `video-crop` in pixels of the current picture; the link icons (on until turned off) keep top with bottom and left with right.
- **Decision:** Colors, Spatializer and Stereo Widener open and the sliders move, but they do not add a filter. Figma does not say which mpv filter a "cartoon" or a "room size" is, and a guessed one would change the sound.
- **Decision:** "Default Preset" lists Default, the presets saved for that panel, and Save. A preset is the panel's stored rows, kept under `player/presets/<panel>` in settings.toml. Save asks for a name in the existing name dialog.
- **Decision:** The profile menu gains Rename and Delete after New (the Profiles frame does not draw them; same idea as playlist rename in D-018). Delete is off when one profile is left. Switching profiles resets mpv options the new profile never stored, back to the values in `SettingsEffects.optionDefault`, so the previous profile does not linger until restart.
- **Decision:** Inside a playlist, the file menu gains Move Up and Move Down. The new-playlist thumbnail well opens a picture picker; the path is `playlists.image` (library v11). A double-click on a bookmark renames it. Streams are written into Recent the same way local files are.
- **Reopen criteria:** the maintainer wants a filter for Colors, Spatializer or Stereo Widener, or the profile menu to match a new Figma frame.

## D-069 — Screens that have no Figma frame (2026-10-28)
- **Status:** decided (the maintainer, 2026-10-28: build the screens that have no frame, and keep them consistent with the others)
- **Decision:** the library sidebar collapses to the 50 px icon rail already used beside the player. The chevron sits at the bottom and is hidden at rest while the sidebar is expanded, so the Figma sidebar still matches. The choice is `library/view/sidebar-collapsed`.
- **Decision:** the Home Favorites heading opens a Favorites browser, the same grid and list as Videos, listing marked files then marked playlists. The compact Home beside the player gains the same heading when there is anything marked.
- **Decision:** inside an open playlist, View Options gains Tree. Entries group under their folder, drawn as the library's folder rows; a click hides or shows that folder's files. Streams stay ungrouped. The choice is `library/view/playlist-tree`, shared by both libraries.
- **Reopen criteria:** Figma adds a frame for any of these. That frame replaces this.

## D-070 — Geometry, Overlay and Advanced open without a frame (2026-10-28)
- **Status:** decided (the maintainer, 2026-10-28: keep going, and keep new screens consistent with the ones that exist)
- **Decision:** the three closed video rows open in the same collapse header, labels and controls as Essential and Crop. Geometry is the panel's Flip, Rotate, Zoom and Aspect ratio. Overlay asks for a short line of text and draws it with `drawtext` at the top, centre or bottom, using the bundled Inter face. Advanced is a noise-reduction bar (`hqdn3d`), off at the left. Wall, puzzle and a logo file are not offered.
- **Reopen criteria:** Figma draws the opened sections, or the text filter blanks the picture on a machine whose FFmpeg has no `drawtext`.

## D-071 — A second subtitle on the existing list (2026-10-28)
- **Status:** assumption (agent decision under D-020; the track panel has no second list in Figma)
- **Decision:** mpv `secondary-sid` shows one more subtitle with the selected one. On the subtitle rows, a dim check at the right sets or clears it. It is hidden until the pointer is on the row or a second subtitle is on, so the Figma frame (one accent check) still matches at rest. Choosing the subtitle that is already selected, or the second one again, clears it.
- **Reopen criteria:** Figma adds a second subtitle list.


## D-072 — RUNE in place of Qt (2026-12-05)
- **Status:** rejected by the maintainer, 2026-12-05. Qt stays; D-002 and D-009 stand.
- **Context:** the maintainer asked whether RUNE (`anomalyco/rune`) can replace Qt 6 QML, `qtbridge` and the C++ video item.
- **Proposal:** do not migrate now. Run the Phase 0 video spike in `docs/project/RUNE_EVALUATION.md` first, and migrate only if its gate passes.
- **Rationale:** RUNE renders only with Vulkan on Linux, and libmpv's render API only with OpenGL. The video needs a home-built OpenGL-to-dmabuf bridge into RUNE's one supported import (linear ARGB8888, one GPU copy per frame). RUNE has no release, and D-002's reopen criteria are not met.
- **Evidence:** RUNE_EVALUATION.md (RUNE `dev` at `ab1a2a6`).
- **Spike result (2026-12-05):** the video path works (VA-API, OpenGL into linear dmabufs, Vulkan import; blur, mini-player swap, AT-SPI and 125 % scaling pass). The gate fails: RUNE drops unread frames without telling mpv, so mpv cannot count drops or sync to the display, and the GPU render load at 4K is 2.5 times Qt's. Recommendation: reject. Evidence: RUNE_EVALUATION.md, Phase 0 result; VALIDATION.md.
- **Reopen criteria:** RUNE tells a native-surface producer when each frame is shown or skipped, or RUNE ships a release with an OpenGL interop or YUV dmabuf import (issue #23 closed).
