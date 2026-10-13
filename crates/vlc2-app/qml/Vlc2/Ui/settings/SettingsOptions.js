// Choices of the settings dropdowns, by row key. Figma only draws each
// dropdown closed (its current value is the first entry here, or among them);
// the lists are the app's own, except the equalizer presets (Figma `EQ
// presets` 2372:8487) and the visualizers (`Audio Visualizer` 2372:8639).
// A dropdown without a list here does not open.
.pragma library

const options = {
    "playback/startup/continue-where-you-left-off": ["Always", "Never"],
    "playback/order/repeat": ["Off", "One", "All"],
    "video/deinterlacing/deinterlacing": ["Automatic", "On", "Off"],
    "video/framing/aspect-ratio": ["Automatic", "16:9", "16:10", "4:3", "5:4", "1:1", "2.21:1", "2.35:1", "2.39:1"],
    "video/snapshots/format": ["PNG", "JPEG", "WebP"],
    "audio/loudness/replay-gain": ["Off", "Track", "Album"],
    "audio/effects/equalizer-preset": ["None", "Flat", "Classical", "Club", "Dance", "Full base", "Full base & treble", "Full treble", "Headphones",
        "Large hall", "Live", "Party", "Pop", "Reggae", "Rock", "Ska", "Soft", "Soft rock", "Techno"],
    "audio/visualization/visualizer": ["Disabled", "Spectometer", "Scope", "Spectrum", "Waveform"],
    "general/diagnostics/log-details": ["Errors only", "Warnings", "Everything"],
}
