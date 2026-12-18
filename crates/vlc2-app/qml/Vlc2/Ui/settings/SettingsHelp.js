// What the settings rows with an info icon do, by row key; shown when the
// pointer rests on the icon. Figma draws the icons, not the texts.
.pragma library

const later = " Not available yet."

// Rows that cannot work on Linux / Wayland or with mpv (AUDIT_DIMMED "Drop", D-037):
// shown dimmed, their tip says why.
const dropped = {
    "general/startup/check-for-updates-automatically": "Distribution packages update the app; there is no release feed to check.",
    "general/diagnostics/developer-mode": "There are no hidden options for it to show.",
    "interface/skin/use-a-custom-skin": "VLC 3 skins cannot draw this design; the app always uses its own look.",
    "interface/skin/skin-file": "VLC 3 skins cannot draw this design; the app always uses its own look.",
    "interface/window/keep-window-above-other-windows": "Wayland does not let an app keep its window above others.",
    "interface/window/show-window-decorations": "The app draws its own title bar and borders.",
    "interface/window/play-video-inside-main-window": "The app has one window, so video always plays inside it.",
    "playback/tracks/preferred-menu-language": "mpv plays discs without their menus.",
    "video/output/play-video-as-desktop-wallpaper": "Wayland does not let an app draw behind the desktop.",
    "audio/visualization/detect-dolby-surround": "mpv has no Dolby Surround detection.",
    "subtitles/on-screen-messages/shadow-angle": "mpv's shadow has a distance but no direction.",
    "subtitles/on-screen-messages/text-direction": "Subtitles already follow the direction of their script.",
    "subtitles/on-screen-messages/monospace-font": "mpv draws its messages in a single font.",
    "network/security/cipher-preference": "mpv offers no choice of encryption.",
    "performance/developer/decoder": "Decoding always goes through FFmpeg; hardware decoding has its own row.",
    "performance/developer/clock-jitter": "A VLC 3 clock option with no equivalent in mpv.",
    "performance/developer/clock-reference-averaging": "A VLC 3 clock option with no equivalent in mpv.",
}

// Rows Figma draws dimmed that work here, in the normal row style (D-044).
const usable = ["library/opening-files/apply-to-files-opened-from-the-file-manager"]

function isUsable(key) {
    return usable.includes(key)
}

function unavailable(key) {
    return " Not available: " + dropped[key]
}

function isDropped(key) {
    return dropped[key] !== undefined
}

const help = {
    "general/startup/show-confirmation-and-error-dialogs": "Ask before deleting a playlist or clearing the history, and show playback errors in a dialog.",
    "general/startup/check-for-updates-automatically": "Look for a newer version of the app when it starts." + unavailable("general/startup/check-for-updates-automatically"),
    "general/diagnostics/developer-mode": "Show extra options meant for finding problems." + unavailable("general/diagnostics/developer-mode"),
    "general/diagnostics/save-a-log": "Write what the player does to a log file, to help find problems.",
    "general/diagnostics/log-file": "Where the log goes. Without a file, it is written next to the settings file.",
    "general/diagnostics/log-details": "How much the log records: errors only, warnings too, or everything mpv reports.",
    "general/diagnostics/show-minor-warnings": "Also report small problems that do not stop playback.",
    "general/diagnostics/additional-command-line-options": "Extra mpv options, such as --deband or --no-osc, applied as you type them.",
    "general/diagnostics/log-format": "Plain text writes one line per message, with its level and prefix. JSON writes one object per line, with the prefix, level and text.",
    "general/diagnostics/collect-playback-statistics": "Show the statistics over the picture (dropped frames, buffering, decoder) from the start.",
    "general/diagnostics/open-configurations-folder": "Open the folder that holds the settings file.",
    "general/diagnostics/reset-all-settings": "Put every setting back to how it was first.",
    "general/developer-options/write-to-the-system-log": "Send the app's messages to the system log (the journal) as well. Takes effect after a restart.",
    "general/developer-options/include-debug-messages-in-the-system-log": "Also send the detailed debug messages to the system log. Takes effect after a restart.",
    "general/developer-options/system-log-identity": "The name the messages carry in the system log; empty is vlc2. Takes effect after a restart.",
    "general/developer-options/system-log-facility": "The system log category the messages go to. Takes effect after a restart.",

    "interface/skin/use-a-custom-skin": "Draw the app with a skin file instead of its own look." + unavailable("interface/skin/use-a-custom-skin"),
    "interface/skin/skin-file": "The skin to use." + unavailable("interface/skin/skin-file"),
    "interface/window/play-video-inside-main-window": "Play videos in the main window rather than in a window of their own." + unavailable("interface/window/play-video-inside-main-window"),
    "interface/window/resize-window-to-fit-video": "Size the window to the video when it starts, within the screen.",
    "interface/window/keep-window-above-other-windows": "Keep the window on top of others." + unavailable("interface/window/keep-window-above-other-windows"),
    "interface/window/show-window-decorations": "Show the title bar and borders of the system." + unavailable("interface/window/show-window-decorations"),
    "interface/window/show-the-file-name-in-the-title-bar": "Show the name of what is playing in the title bar.",
    "interface/window/open-fullscreen-on": "The screen fullscreen playback uses.",
    "interface/playback-controls/start-in-compact-mode": "Open the player at its smallest size, where the controls still fit.",
    "interface/playback-controls/auto-hide-the-controls": "When the controls slide away while you watch.",
    "interface/playback-controls/show-controls-in-fullscreen": "Bring the controls back when you move the pointer in fullscreen.",
    "interface/notifications-and-system-tray/show-a-system-tray-icon": "Keep an icon in the system tray: click it to bring the window back; its menu shows or hides the window, plays, pauses, skips and quits.",
    "interface/notifications-and-system-tray/start-minimized-to-the-tray": "Start hidden in the system tray (only while the tray icon is on).",
    "interface/notifications-and-system-tray/show-a-popup-when-the-track-changew": "Show a desktop notification with the title of each item that starts: never, while the window is minimized, or always.",
    "interface/playlist/show-the-playlist-as-a-tree": "Group the queue by folder." + later,
    "interface/playlist/bring-vlc-to-the-front-when-playback-starts": "Raise the window when something starts playing: never, for videos, or always. The desktop may only flash the task instead.",

    "privacy/history/save-recently-played-items": "Keep a list of what you played, for Recent and Home.",
    "privacy/history/remember-the-playback-position": "Remember where you stopped, to continue from there.",
    "privacy/history/never-remember-items-matching": "Files whose path contains one of these words (separated by commas) are kept out of the history.",
    "privacy/history/clear-history-now": "Forget what you played and where you stopped.",
    "privacy/network/fetch-titles-and-cover-art-from-the-internet": "Look up titles and covers online." + later,
    "privacy/network/submit-played-tracks-to-last-fm": "Tell Last.fm what you listen to." + later,
    "privacy/network/last-fm-username": "Your Last.fm account." + later,
    "privacy/network/last-fm-username#2": "Your Last.fm account." + later,
    "privacy/network/last-fm-submission-url": "Where Last.fm submissions go." + later,

    "playback/startup/continue-where-you-left-off": "Start a file where you stopped it last time.",
    "playback/startup/start-playing-as-soon-as-a-file-opens": "Off opens files paused.",
    "playback/startup/pause-when-another-app-uses-audio": "Pause when another app plays sound for two seconds or more. System and notification sounds do not count. Playback does not start again by itself. Off unless you turn it on.",
    "playback/tracks/preferred-video-quality": "For online videos: the best quality up to this height.",
    "playback/tracks/preferred-menu-language": "The language of disc menus." + unavailable("playback/tracks/preferred-menu-language"),
    "playback/tracks/default-audio-track": "The audio track number to start with in every file.",
    "playback/tracks/default-subtitle-track": "The subtitle track number to start with in every file.",
    "playback/order/repeat": "Play the same item again, or the whole queue.",
    "playback/order/shuffle": "Play the queue in a random order.",
    "playback/order/stop-after-each-item": "Stop at the end of each item instead of moving on.",
    "playback/order/when-playback-finishes": "What happens when the last item ends.",
    "playback/seeking/seek-precisely": "Go to the exact frame when seeking, not the nearest keyframe. Slower on some files.",
    "playback/seeking/show-thumbnail-while-scrubbing": "Show a picture of that point of the video above the seek bar while you point at it or drag it. Pictures are made the first time and kept in the cache.",
    "playback/files-discs/default-optical-drive": "The drive Open Disc chooses first; with \"-\", the first drive found.",
    "playback/files-discs/repair-damaged-avi-files": "Rebuild the index of AVI files that have a broken one.",
    "playback/files-discs/load-matching-mkv-files-from-the-same-folder": "Play linked parts of MKV files (ordered chapters) from the same folder.",
    "playback/files-discs/time-shift-buffer-folder": "Where live streams are kept for pausing and rewinding.",
    "playback/files-discs/time-shift-buffer-size": "How much of a live stream is kept.",

    "video/output/enable-video": "Off plays only the sound.",
    "video/output/start-videos-in-fullscreen": "Go fullscreen when a video starts.",
    "video/output/stop-the-screensaver-during-playback": "Keep the screen awake while a video plays.",
    "video/output/play-video-as-desktop-wallpaper": "Play the video behind your desktop icons." + unavailable("video/output/play-video-as-desktop-wallpaper"),
    "video/deinterlacing/deinterlacing": "Remove the combing of interlaced video (TV recordings, DVDs).",
    "video/deinterlacing/method": "How interlaced video is turned into whole frames: mpv's choice, Bwdif or Yadif at the field rate, or Yadif at the frame rate.",
    "video/framing/aspect-ratio": "Show the picture with this shape instead of its own.",
    "video/framing/crop": "Cut the picture down to this shape around its centre, for example to remove black bars.",
    "video/framing/scale-video-to-the-window": "Off shows the video pixel for pixel.",
    "video/framing/zoom": "Fit the picture in the window, fill the window, or show it at its own size.",
    "video/framing/position-in-the-window": "Where the picture sits when it does not fill the window.",
    "video/snapshots/save-to": "Where snapshots go.",
    "video/snapshots/file-name-prefix": "The start of snapshot file names.",
    "video/snapshots/format": "The image format of snapshots.",
    "video/snapshots/size": "Take snapshots at the video's own size, or at the size of the window.",
    "video/snapshots/number-files-sequentially": "Name snapshots 00001, 00002 … instead of with the date and time.",
    "video/snapshots/show-a-preview-after-capture": "Show the snapshot in a corner of the video for two seconds after taking it.",
    "video/snapshots/custom-aspect-ratios": "More shapes for the aspect ratio lists, such as 21:9, 32:9.",
    "video/snapshots/custom-crop-ratios": "More shapes for the crop lists, such as 21:9, 32:9.",
    "video/snapshots/monitor-pixel-aspect-ratio": "For screens whose pixels are not square.",
    "video/snapshots/time-shift-buffer-size": "How much of a live stream is kept.",

    "audio/output/enable-audio": "Off plays only the picture.",
    "audio/output/output-device": "The speakers or headphones to play through.",
    "audio/output/speaker-setup": "How many speakers the sound is made for.",
    "audio/volume/startup-volume": "The volume at start: the last one, or a fixed level.",
    "audio/volume/volume-step": "How much the volume keys change the volume.",
    "audio/loudness/normalize-loudness": "Even out the loudness between files and scenes.",
    "audio/loudness/target-level": "How loud normalized sound should be, in LUFS from -70 to -5 (-24 when left empty). Works with Normalize loudness.",
    "audio/loudness/night-mode": "Press down loud passages so speech stays clear at low volume.",
    "audio/loudness/replay-gain": "Use the loudness that music files carry, per track or per album.",
    "audio/loudness/replay-gain-preamp": "Raise or lower replay gain, in decibels.",
    "audio/effects/equalizer": "Shape the sound with the ten bands below.",
    "audio/effects/equalizer-preset": "Set the ten bands for a kind of music.",
    "audio/effects/two-pass": "Apply the equalizer twice, for a stronger effect.",
    "audio/effects/spatial-audio": "Make headphones sound like speakers around you, or spread stereo to surround speakers.",
    "audio/effects/spatial-audio-mode": "Headphone virtualization places virtual speakers around you (with an HRTF .sofa file in ~/.local/share/vlc2/hrtf when there is one); Crossfeed is lighter; Speakers spreads stereo to 5.1.",
    "audio/effects/stereo-widening": "Spread stereo sound wider.",
    "audio/effects/compressor": "Narrow the gap between quiet and loud sounds.",
    "audio/effects/pitch-shift": "Raise or lower the pitch by semitones, without changing the speed.",
    "audio/effects/chorus-flanger": "Add a chorus effect.",
    "audio/effects/karaoke": "Remove what sits in the middle of a stereo mix, usually the voice.",
    "audio/tracks/preferred-audio-language": "Choose audio in this language when a file has several.",
    "audio/tracks/audio-delay": "Play the sound earlier or later than the picture, when they do not match.",
    "audio/visualization/visualizer": "Draw a picture of the sound where the video goes when only audio plays: Spectometer shows notes, Scope the sound wave, Spectrum frequency bars, Waveform both channels.",
    "audio/visualization/pass-compressed-audio-to-the-receiver": "Send surround sound untouched to an amplifier that decodes it (S/PDIF, HDMI).",
    "audio/visualization/detect-dolby-surround": "Recognize Dolby Surround in stereo sound." + unavailable("audio/visualization/detect-dolby-surround"),
    "audio/visualization/resampling-quality": "How carefully sound is converted to the rate of your device.",
    "audio/visualization/media-role": "How the desktop treats this app's sound: always as a film's, or Automatic, where songs count as music.",
    "audio/visualization/visualization-size": "How detailed the visualizer is drawn; it always fills the player.",

    "subtitles/tracks-languages/enable-subtitles": "Show subtitles.",
    "subtitles/tracks-languages/preferred-language": "Choose subtitles in this language when a file has several.",
    "subtitles/tracks-languages/text-encoding": "The character set of subtitle files that are not UTF-8.",
    "subtitles/loading-subtitles/load-subtitle-files-automatically": "Load subtitle files found next to the video.",
    "subtitles/loading-subtitles/file-name-matching": "How closely a subtitle file's name must match the video's.",
    "subtitles/appearance/font": "The font of subtitles.",
    "subtitles/appearance/size-values": "Relative sizes follow the window; pixel sizes stay the same.",
    "subtitles/on-screen-messages/show-feedback-for-shortcuts": "Show a short message when a shortcut changes something.",
    "subtitles/on-screen-messages/show-filename-when-a-video-starts": "Show the file name for a moment when a video starts.",
    "subtitles/on-screen-messages/load-subtitles-from-these-folders": "More folders to look in for subtitle files, separated by commas; relative names start from the video's folder.",
    "subtitles/on-screen-messages/ignore-styling-in-ass-and-ssa-subtitles": "Draw styled subtitles with your settings instead of their own.",
    "subtitles/on-screen-messages/shadow-angle": "The direction of the subtitle shadow." + unavailable("subtitles/on-screen-messages/shadow-angle"),
    "subtitles/on-screen-messages/text-direction": "Right-to-left or left-to-right text." + unavailable("subtitles/on-screen-messages/text-direction"),
    "subtitles/on-screen-messages/monospace-font": "The font for messages that need fixed-width letters." + unavailable("subtitles/on-screen-messages/monospace-font"),
    "subtitles/on-screen-messages/visualization-size": "The size of on-screen messages.",

    "library/opening-files/only-allow-one-vlc-window": "Open files in the window that is already open: a second launch hands them over and closes. Takes effect after a restart.",
    "library/opening-files/apply-to-files-opened-from-the-file-manager": "Open files from the file manager in the window that is already open, even with \"Only allow one MediaCone window\" off. Takes effect after a restart.",
    "library/opening-files/add-to-the-playlist-instead-of-replacing-it": "Files opened while something plays join the queue.",
    "library/opening-files/when-opening-a-folder": "Play what is in subfolders too, or only the folder itself.",
    "library/opening-files/show-hidden-files": "Include files and folders whose names start with a dot in the library.",
    "library/metadata-artwork/fetch-titles-and-artwork": "Where titles and covers come from." + later,
    "library/metadata-artwork/use-the-media-library": "Keep a library of your media folders. Off hides Home and does not scan folders.",

    "network/buffering/buffering": "How much of a stream is loaded ahead: more is smoother, less starts sooner.",
    "network/proxy/http-proxy": "A proxy for web streams, as http://host:port.",
    "network/proxy/http-proxy-password": "The password of the proxy, for the user named in its address (http://user@host:port).",
    "network/security/verify-certificates-against-the-system-trust-store": "Refuse secure streams whose certificate the system does not trust.",
    "network/security/cipher-preference": "Which encryption to prefer for secure streams." + unavailable("network/security/cipher-preference"),

    "performance/decoding/hardware-accelerated-decoding": "Decode video on the graphics card; uses less power.",
    "performance/decoding/video-post-processing": "Smooth out banding in gradients; stronger levels cost more.",
    "performance/decoding/skip-the-h-264-loop-filter": "Faster H.264 decoding on slow computers, at some cost in quality.",
    "performance/decoding/decoding-threads": "How many threads decode video; 0 picks for you.",
    "performance/smooth-playback/process-priority": "0 is normal; up to 19 lets other programs go first. Going back to a lower number takes a restart.",
    "performance/developer/encoder": "The encoder for recordings and streaming." + later,
    "performance/developer/decoder": "The decoder to use." + unavailable("performance/developer/decoder"),
    "performance/developer/clock-synchronisation": "Keep the picture in step with the sound, or with the screen's refresh.",
    "performance/developer/clock-jitter": "How much timing irregularity is tolerated." + unavailable("performance/developer/clock-jitter"),
    "performance/developer/clock-reference-averaging": "How the stream clock is smoothed." + unavailable("performance/developer/clock-reference-averaging"),

    "recording/recording/save-recordings-to": "Where recordings (Shift+R) go.",
    "recording/casting/cast-quality": "The quality of video sent to another screen." + later,
    "recording/streaming/encoding-preset": "Speed against quality when streaming out." + later,
    "recording/streaming/tuning": "Tune streaming out for a kind of content." + later,
}

// The help text of a row, or "" when there is none.
function of(key) {
    return help[key] ?? ""
}
