// Choices of the settings dropdowns, by row key. Figma only draws each
// dropdown closed (its current value is the first entry here, or among them);
// the lists are the app's own, except the equalizer presets (Figma `EQ
// presets` 2372:8487) and the visualizers (`Audio Visualizer` 2372:8639).
// A dropdown without a list here does not open. The output devices are mpv's, the screens Qt's.
.pragma library

// Languages mapped to mpv codes in player/preferences/options.rs.
const languages = ["System language", "English", "French", "German", "Spanish", "Italian", "Portuguese", "Russian", "Japanese", "Korean", "Chinese"]

const options = {
    "playback/startup/continue-where-you-left-off": ["Always", "Never"],
    "playback/order/repeat": ["Off", "One", "All"],
    "video/deinterlacing/deinterlacing": ["Automatic", "On", "Off"],
    "video/deinterlacing/method": ["Automatic", "Bwdif", "Yadif", "Yadif (2x)"],
    "video/framing/aspect-ratio": ["Automatic", "16:9", "16:10", "4:3", "5:4", "1:1", "2.21:1", "2.35:1", "2.39:1"],
    "video/snapshots/format": ["PNG", "JPEG", "WebP"],
    "video/snapshots/size": ["Same as video", "Same as window"],
    "audio/loudness/replay-gain": ["Off", "Track", "Album"],
    "audio/effects/equalizer-preset": ["None", "Flat", "Classical", "Club", "Dance", "Full base", "Full base & treble", "Full treble", "Headphones",
        "Large hall", "Live", "Party", "Pop", "Reggae", "Rock", "Ska", "Soft", "Soft rock", "Techno"],
    // D-051: VLC 3's headphone virtualization and binaural modes, a crossfeed, and its speaker mode.
    "audio/effects/spatial-audio-mode": ["Headphone virtualization", "Crossfeed", "Speakers (5.1 upmix)"],
    "audio/visualization/visualizer": ["Disabled", "Spectometer", "Scope", "Spectrum", "Waveform"],
    // D-054: VLC 3 takes cover art from the file, then the folder (cover.jpg, Folder.jpg, ...).
    "library/metadata-artwork/fetch-titles-and-artwork": ["From the file only", "From the file and its folder"],
    "general/diagnostics/log-details": ["Errors only", "Warnings", "Everything"],
    "general/diagnostics/log-format": ["Plain text", "JSON"],
    "interface/notifications-and-system-tray/show-a-popup-when-the-track-changew": ["Never", "When minimized", "Always"],
    "general/developer-options/system-log-facility": ["User", "Daemon", "Local 0", "Local 1", "Local 2", "Local 3", "Local 4", "Local 5", "Local 6", "Local 7"],
    "subtitles/appearance/font-size": ["Automatic", "Small", "Large", "Larger"],
    "subtitles/appearance/outline-thickness": ["None", "Thin", "Normal", "Thick"],
    "subtitles/appearance/shadow-distance": ["None", "Small", "Medium", "Large"],
    "subtitles/appearance/background": ["None", "Translucent", "Opaque"],
    "subtitles/appearance/vertical-position": ["Bottom", "Center", "Top"],
    "subtitles/tracks-languages/preferred-language": languages,
    "subtitles/tracks-languages/text-encoding": ["Automatic", "UTF-8", "Windows-1252", "ISO-8859-15", "Windows-1251", "Shift_JIS", "GB18030", "Big5"],
    "subtitles/loading-subtitles/file-name-matching": ["Exact title", "Title with extra characters", "Any file in the folder"],
    "audio/tracks/preferred-audio-language": languages,
    "video/framing/zoom": ["Fit", "Fill", "Original size"],
    "video/framing/position-in-the-window": ["Center", "Top", "Bottom", "Left", "Right"],
    "performance/decoding/hardware-accelerated-decoding": ["Automatic", "Off"],
    "performance/decoding/skip-the-h-264-loop-filter": ["Never", "Non-reference frames", "Always"],
    "network/buffering/buffering": ["Low", "Normal", "High"],
    "interface/playback-controls/auto-hide-the-controls": ["Always", "In fullscreen only", "Never"],
    "controls/mouse/single-click-on-the-video": ["Play / Pause", "Toggle fullscreen", "Nothing"],
    "controls/mouse/double-click-on-the-video": ["Toggle fullscreen", "Play / Pause", "Nothing"],
    "controls/mouse/scroll-wheel": ["Volume", "Seek", "Nothing"],
    "controls/mouse/horizontal-scroll": ["Seek", "Volume", "Nothing"],
    "audio/output/speaker-setup": ["Automatic", "Stereo", "5.1", "7.1"],
    "playback/order/when-playback-finishes": ["Stop", "Quit"],
    "interface/window/resize-window-to-fit-video": ["Never", "When a video starts"],
    "library/opening-files/when-opening-a-folder": ["Include subfolders", "Only this folder"],
    "playback/tracks/preferred-video-quality": ["Best available", "2160p", "1440p", "1080p", "720p", "480p"],
    "audio/visualization/visualization-size": ["Small", "Match window", "Large"],
    "audio/visualization/resampling-quality": ["Fast", "Balanced", "High"],
    "video/framing/crop": ["None", "16:9", "16:10", "4:3", "5:4", "1:1", "2.35:1", "2.39:1"],
    "performance/decoding/video-post-processing": ["Off", "Low", "Medium", "High"],
    "performance/developer/clock-synchronisation": ["Default", "Resample to the display", "Repeat or drop frames"],
    "playback/files-discs/repair-damaged-avi-files": ["Ask", "Always", "Never"],
    "playback/files-discs/time-shift-buffer-size": ["Small", "Medium", "Large"],
    "video/snapshots/time-shift-buffer-size": ["Small", "Medium", "Large"],
    "subtitles/on-screen-messages/visualization-size": ["Small", "Match window", "Large"],
    "audio/visualization/media-role": ["Video", "Automatic"],
    "interface/playlist/bring-vlc-to-the-front-when-playback-starts": ["Never", "Video", "Always"],
}

// The rows whose text adds ratios to a list (Video > Snapshots "Custom aspect ratios" / "Custom crop ratios").
const customRatios = {
    "video/framing/aspect-ratio": "video/snapshots/custom-aspect-ratios",
    "video/framing/crop": "video/snapshots/custom-crop-ratios",
}

// "21:9, 32:9" -> ["21:9", "32:9"]; anything that is not a ratio is left out.
function ratios(text) {
    return String(text ?? "").split(/[\s,;]+/).filter(ratio => /^\d+(\.\d+)?:\d+(\.\d+)?$/.test(ratio))
}

// `list` followed by the ratios of `text` it does not have yet.
function withRatios(list, text) {
    return list.concat(ratios(text).filter((ratio, i, all) => !list.includes(ratio) && all.indexOf(ratio) === i))
}

// The list of a dropdown row; `audioDevices` is PlayerBridge.audioDevices (JSON), `screens` the screens' names,
// `stored(key)` a row's stored value, `discDrives()` AppContext.discDrives (JSON, asked only for its row).
function choices(key, audioDevices, screens, stored, discDrives) {
    if (customRatios[key])
        return withRatios(options[key], stored(customRatios[key]))
    if (key === "interface/window/open-fullscreen-on")
        return ["Current screen"].concat(screens)
    if (key === "audio/output/output-device") {
        // mpv lists a device once per audio API under the same description; the first is the one used.
        const descriptions = JSON.parse(audioDevices || "[]").filter(device => device.name !== "auto").map(device => device.description)
        return ["System default"].concat(descriptions.filter((description, i) => descriptions.indexOf(description) === i))
    }
    if (key === "playback/files-discs/default-optical-drive")
        return ["-"].concat(JSON.parse(discDrives()).map(drive => drive.name))
    return options[key] ?? []
}

// Defaults that differ on purpose from the value Figma draws.
const defaults = {
    // D-041: off until the user turns it on.
    "playback/startup/pause-when-another-app-uses-audio": false,
}

// The value a row shows while it was never changed.
function initial(key, drawn) {
    return key in defaults ? defaults[key] : drawn
}
