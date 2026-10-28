import QtQuick
import vlc2_app
import "Equalizer.js" as Equalizer
import "SettingsRows.js" as SettingsRows
import "Proxy.js" as Proxy
import "../player/Compressor.js" as Compressor

// Makes stored settings act on playback: each key below maps its value to an
// mpv option. Only rows the user changed are applied; untouched ones leave
// mpv's own defaults alone. Sliders store 0..1 along their Figma scale.
QtObject {
    id: root

    readonly property var mpvOptions: ({
        "playback/seeking/seek-precisely": on => ({ "hr-seek": on ? "yes" : "no" }),
        "video/picture/hue": position => ({ "hue": root.around("video/picture/hue", position) }),
        "video/picture/brightness": position => ({ "brightness": root.around("video/picture/brightness", position) }),
        "video/picture/contrast": position => ({ "contrast": root.around("video/picture/contrast", position) }),
        "video/picture/saturation": position => ({ "saturation": root.around("video/picture/saturation", position) }),
        "video/picture/gamma": position => ({ "gamma": root.around("video/picture/gamma", position) }),
        // The essential section's sharpen bar, neutral in the middle.
        "video/effects/sharpen": position => ({ "sharpen": ((position - 0.5) * 1.5).toFixed(3) }),
        "audio/volume/maximum-volume": position => ({ "volume-max": Math.round(100 + position * 200) }),
        "audio/loudness/replay-gain": choice => ({ "replaygain": ({ Track: "track", Album: "album" })[choice] ?? "no" }),
        "video/deinterlacing/deinterlacing": () => root.deinterlace(),
        "video/deinterlacing/method": () => root.deinterlace(),
        // Off by default, unlike Figma's switch (D-041).
        "playback/startup/pause-when-another-app-uses-audio": () => {
            PlayerBridge.setPauseForOthers(stored("playback/startup/pause-when-another-app-uses-audio", false))
            return {}
        },
        "video/framing/aspect-ratio": choice => ({ "video-aspect-override": choice === "Automatic" ? "-1" : choice }),
        "audio/tracks/audio-delay": seconds => ({ "audio-delay": Number(seconds) || 0 }),
        "subtitles/tracks-languages/enable-subtitles": on => ({ "sub-visibility": on ? "yes" : "no" }),
        "subtitles/loading-subtitles/load-subtitle-files-automatically": () => root.subtitleLoading(),
        "subtitles/loading-subtitles/file-name-matching": () => root.subtitleLoading(),
        // Relative sizes follow the window, pixel sizes do not.
        "subtitles/appearance/size-values": index => ({ "sub-scale-by-window": index === 1 ? "no" : "yes" }),
        // mpv looks for subtitle files in these folders too; relative ones start at the video's folder.
        "subtitles/on-screen-messages/load-subtitles-from-these-folders": text => ({
            "sub-file-paths": text.split(/[,;]/).map(folder => folder.trim()).filter(folder => folder !== "").join(":"),
        }),
        "subtitles/appearance/bold": on => ({ "sub-bold": on ? "yes" : "no" }),
        "subtitles/timing/subtitle-delay": position => ({ "sub-delay": root.centred(position, 5) }),
        "subtitles/on-screen-messages/ignore-styling-in-ass-and-ssa-subtitles": on => ({ "sub-ass-override": on ? "strip" : "scale" }),
        "subtitles/appearance/font-size": choice => ({ "sub-scale": ({ Small: 0.75, Large: 1.25, Larger: 1.5 })[choice] ?? 1 }),
        "subtitles/appearance/outline-thickness": choice => ({ "sub-outline-size": ({ None: 0, Thin: 1.5, Thick: 5 })[choice] ?? 3 }),
        "subtitles/appearance/shadow-distance": choice => ({ "sub-shadow-offset": ({ None: 0, Small: 1, Medium: 2, Large: 4 })[choice] ?? 1 }),
        "subtitles/appearance/background": () => root.subtitleBox(),
        "subtitles/appearance/background-color": () => root.subtitleBox(),
        "subtitles/appearance/background-opacity": () => root.subtitleBox(),
        "subtitles/appearance/shadow-color": () => root.subtitleBox(),
        "subtitles/appearance/text-color": () => root.subtitleText(),
        "subtitles/appearance/outline-color": hex => ({ "sub-outline-color": root.mpvColor(hex, 1) }),
        "subtitles/appearance/vertical-position": choice => ({ "sub-align-y": choice.toLowerCase() }),
        "subtitles/tracks-languages/preferred-language": choice => ({ "slang": root.languageCodes(choice) }),
        "subtitles/tracks-languages/text-encoding": choice => ({ "sub-codepage": choice === "Automatic" ? "auto" : choice }),
        "audio/tracks/preferred-audio-language": choice => ({ "alang": root.languageCodes(choice) }),
        "video/framing/zoom": () => root.framing(),
        "video/framing/scale-video-to-the-window": () => root.framing(),
        "video/framing/position-in-the-window": choice => ({
            "video-align-x": ({ Left: -1, Right: 1 })[choice] ?? 0,
            "video-align-y": ({ Top: -1, Bottom: 1 })[choice] ?? 0,
        }),
        "performance/decoding/hardware-accelerated-decoding": choice => ({ "hwdec": choice === "Off" ? "no" : "auto-safe" }),
        "performance/decoding/skip-the-h-264-loop-filter": choice => ({ "vd-lavc-skiploopfilter": ({ "Non-reference frames": "nonref", Always: "all" })[choice] ?? "default" }),
        "network/buffering/buffering": choice => ({ "cache-secs": ({ Low: 5, High: 120 })[choice] ?? 30 }),
        "audio/output/enable-audio": () => root.audioTrack(),
        "playback/tracks/default-audio-track": () => root.audioTrack(),
        "playback/tracks/default-subtitle-track": text => ({ "sid": parseInt(text) > 0 ? parseInt(text) : "auto" }),
        "video/output/enable-video": on => ({ "vid": on ? "auto" : "no" }),
        "playback/files-discs/load-matching-mkv-files-from-the-same-folder": on => ({ "ordered-chapters": on ? "yes" : "no" }),
        "audio/visualization/pass-compressed-audio-to-the-receiver": on => ({ "audio-spdif": on ? "ac3,eac3,dts,dts-hd,truehd" : "" }),
        "audio/loudness/replay-gain-preamp": text => ({ "replaygain-preamp": Math.max(-15, Math.min(15, parseFloat(text) || 0)) }),
        "network/security/verify-certificates-against-the-system-trust-store": on => ({ "tls-verify": on ? "yes" : "no" }),
        "audio/visualization/resampling-quality": choice => ({ "audio-resample-filter-size": ({ Fast: 8, High: 32 })[choice] ?? 16 }),
        // Debanding, the post-processing mpv's renderer has.
        "performance/decoding/video-post-processing": choice => ({
            "deband": choice === "Off" ? "no" : "yes",
            "deband-iterations": ({ Medium: 2, High: 4 })[choice] ?? 1,
        }),
        "performance/developer/clock-synchronisation": choice => ({
            "video-sync": ({ "Resample to the display": "display-resample", "Repeat or drop frames": "display-vdrop" })[choice] ?? "audio",
        }),
        // mpv rebuilds a broken index rather than asking; "Ask" keeps its default.
        "playback/files-discs/repair-damaged-avi-files": choice => ({ "index": choice === "Always" ? "recreate" : "default" }),
        "general/diagnostics/save-a-log": () => root.logFile(),
        "general/diagnostics/log-file": () => root.logFile(),
        "general/diagnostics/log-format": () => root.logFile(),
        "general/diagnostics/log-details": () => root.logFile(),
        "general/diagnostics/additional-command-line-options": text => root.commandLine(text),
        "playback/order/shuffle": on => ({ "shuffle": on ? "yes" : "no" }),
        // Keep each file open at its end, not only the last one: playback stops after every item.
        "playback/order/stop-after-each-item": on => ({ "keep-open": on ? "always" : "yes" }),
        "performance/smooth-playback/drop-frames-when-the-system-can-t-keep-up": on => ({ "framedrop": on ? "vo" : "no" }),
        "performance/decoding/decoding-threads": text => ({ "vd-lavc-threads": parseInt(text) || 0 }),
        "subtitles/appearance/font": text => ({ "sub-font": text === "System, sans-serif" ? "sans-serif" : text }),
        "subtitles/appearance/text-opacity": () => root.subtitleText(),
        "library/opening-files/when-opening-a-folder": choice => ({ "directory-mode": choice === "Only this folder" ? "ignore" : "recursive" }),
        "network/proxy/http-proxy": () => root.proxy(),
        "network/proxy/http-proxy-password": () => root.proxy(),
        "audio/output/speaker-setup": choice => ({ "audio-channels": choice === "Automatic" ? "auto-safe" : choice.toLowerCase() }),
        // mpv can only tell the desktop "music" (songs) or "movie" (everything else).
        "audio/visualization/media-role": choice => ({ "audio-set-media-role": choice === "Automatic" ? "yes" : "no" }),
        // D-067: through the desktop portal, since mpv's own needs a window of mpv's.
        "video/output/stop-the-screensaver-during-playback": on => {
            PlayerBridge.setKeepAwake(on)
            return {}
        },
        "video/snapshots/monitor-pixel-aspect-ratio": text => ({ "monitorpixelaspect": root.aspect(text) || 1 }),
        // Time-shift: how far back a stream can be rewound, kept on disk in the chosen folder.
        "playback/files-discs/time-shift-buffer-folder": folder => ({ "cache-on-disk": folder ? "yes" : "no", "cache-dir": folder }),
        "playback/files-discs/time-shift-buffer-size": choice => ({ "demuxer-max-back-bytes": root.timeShift(choice) }),
        "video/snapshots/time-shift-buffer-size": choice => ({ "demuxer-max-back-bytes": root.timeShift(choice) }),
        // On-screen messages are drawn by mpv; "Match window" is its own size, which follows the window.
        "subtitles/on-screen-messages/visualization-size": choice => ({ "osd-font-size": ({ Small: 40, Large: 75 })[choice] ?? 55 }),
        // Streams opened through yt-dlp: the best picture no taller than the choice.
        "playback/tracks/preferred-video-quality": choice => ({
            "ytdl-format": choice === "Best available" ? "" : "bestvideo[height<=?%1]+bestaudio/best[height<=?%1]".arg(parseInt(choice)),
        }),
    })

    function timeShift(choice) {
        return ({ Small: "50MiB", Large: "1GiB" })[choice] ?? "200MiB"
    }

    // Two rows decide which subtitle files load with a video.
    function subtitleLoading() {
        if (!stored("subtitles/loading-subtitles/load-subtitle-files-automatically", true))
            return { "sub-auto": "no" }
        const matching = stored("subtitles/loading-subtitles/file-name-matching", "Title with extra characters")
        return { "sub-auto": ({ "Exact title": "exact", "Any file in the folder": "all" })[matching] ?? "fuzzy" }
    }

    // "Original size" or not scaling to the window both show the picture pixel for pixel.
    function framing() {
        const zoom = stored("video/framing/zoom", "Fit")
        const unscaled = zoom === "Original size" || !stored("video/framing/scale-video-to-the-window", true)
        return { "panscan": zoom === "Fill" ? 1 : 0, "video-unscaled": unscaled ? "yes" : "no" }
    }

    // mpv numbers tracks from 1; anything else picks by language.
    function audioTrack() {
        if (!stored("audio/output/enable-audio", true))
            return { "aid": "no" }
        const track = parseInt(stored("playback/tracks/default-audio-track", ""))
        return { "aid": track > 0 ? track : "auto" }
    }

    // With no file chosen the log goes next to settings.toml. The core writes it, as text or one
    // JSON object per line, keeping what "Log details" asks for; mpv's own log file stays off.
    function logFile() {
        const chosen = stored("general/diagnostics/log-file", "")
        const path = chosen || SettingsBridge.configFolder().replace("file://", "") + "/vlc2.log"
        PlayerBridge.setLog(stored("general/diagnostics/save-a-log", true) ? path : "",
                            stored("general/diagnostics/log-format", "Plain text") === "JSON",
                            stored("general/diagnostics/log-details", "Errors only"))
        return { "log-file": "" }
    }

    function proxy() {
        return { "http-proxy": Proxy.url(stored("network/proxy/http-proxy", "System proxy"), stored("network/proxy/http-proxy-password", "")) }
    }

    function deinterlace() {
        PlayerBridge.setDeinterlace(stored("video/deinterlacing/deinterlacing", "Automatic"), stored("video/deinterlacing/method", "Automatic"))
        return {}
    }

    // Off, as the switch is drawn: errors only. On adds mpv's warnings.
    function applyDiagnostics() {
        PlayerBridge.setOption("msg-level", stored("general/diagnostics/show-minor-warnings", false) ? "all=warn" : "all=error")
    }

    // mpv command-line options: "--name=value", "--name" (yes) and "--no-name" (no).
    function commandLine(text) {
        const options = {}
        for (const word of text.split(/\s+/)) {
            const match = word.match(/^--(no-)?([a-z0-9-]+)(?:=(.*))?$/)
            if (match)
                options[match[2]] = match[3] ?? (match[1] ? "no" : "yes")
        }
        return options
    }

    // "Always starts at:" uses the level in its box, within the maximum volume (mpv's 130 % until that row is set).
    function startVolume() {
        const level = parseInt(SettingsRows.row("audio/volume/startup-volume").control.options[1].field.text)
        const maximum = stored("audio/volume/maximum-volume")
        return Math.min(level, maximum === undefined ? 130 : Math.round(100 + maximum * 200))
    }

    // mpv's "r/g/b/a" for a "#RRGGBB" colour and an opacity 0..1.
    function mpvColor(hex, alpha) {
        const c = Qt.color(hex)
        return [c.r, c.g, c.b, alpha].map(part => part.toFixed(3)).join("/")
    }

    function subtitleText() {
        return { "sub-color": mpvColor(stored("subtitles/appearance/text-color", "#FFFFFF"), stored("subtitles/appearance/text-opacity", 1)) }
    }

    // mpv draws either a shadow or a box behind the text, in one colour: a background other
    // than "None" is the box (in its colour and opacity), otherwise the shadow keeps its colour.
    function subtitleBox() {
        const choice = stored("subtitles/appearance/background", "None")
        if (choice === "None")
            return { "sub-border-style": "outline-and-shadow", "sub-back-color": mpvColor(stored("subtitles/appearance/shadow-color", "#000000"), 0.69) }
        const opacity = stored("subtitles/appearance/background-opacity", choice === "Opaque" ? 1 : 0.5)
        return { "sub-border-style": "background-box", "sub-back-color": mpvColor(stored("subtitles/appearance/background-color", "#000000"), opacity) }
    }

    // mpv's track language list for a language row: ISO 639-1 and -2 codes; "System language" is the UI locale's.
    function languageCodes(choice) {
        const codes = { English: "en,eng", French: "fr,fra,fre", German: "de,deu,ger", Spanish: "es,spa", Italian: "it,ita",
            Portuguese: "pt,por", Russian: "ru,rus", Japanese: "ja,jpn", Korean: "ko,kor", Chinese: "zh,zho,chi" }
        return codes[choice] ?? Qt.locale().name.split("_")[0]
    }

    // A picture slider's position 0..1 as -100..100, neutral where Figma draws the thumb.
    function around(key, position) {
        const neutral = SettingsRows.row(key).control.value
        const span = position < neutral ? neutral : 1 - neutral
        return Math.round((position - neutral) / span * 100)
    }

    // A slider position 0..1 as a value from -range to +range.
    function centred(position, range) {
        return Math.round((position * 2 - 1) * range * 100) / 100
    }

    // A stored value, or `fallback` if the row was never changed.
    function stored(key, fallback) {
        const text = SettingsBridge.revision >= 0 ? SettingsBridge.value(key) : ""
        return text === "" ? fallback : JSON.parse(text)
    }

    // Width / height of a ratio like "16:9" or "2.35:1"; 0 for anything else ("None").
    function aspect(ratio) {
        const [w, h] = String(ratio).split(":").map(Number)
        return w > 0 && h > 0 ? w / h : 0
    }

    function applyCrop() {
        const choice = stored("video/framing/crop")
        if (choice !== undefined)
            PlayerBridge.cropTo(aspect(choice))
        else if (root.switching)
            PlayerBridge.cropTo(0)
    }

    // "Repeat" needs two mpv options.
    function applyRepeat() {
        const choice = stored("playback/order/repeat")
        if (choice === undefined) {
            if (root.switching) {
                PlayerBridge.setOption("loop-file", "no")
                PlayerBridge.setOption("loop-playlist", "no")
            }
            return
        }
        PlayerBridge.setOption("loop-file", choice === "One" ? "inf" : "no")
        PlayerBridge.setOption("loop-playlist", choice === "All" ? "inf" : "no")
    }

    // A profile that never stored a row used to leave the previous profile's mpv option in place.
    property bool switching: false
    property string sentProfile: ""
    property var sentOptions: ({})
    readonly property var optionDefault: ({
        "hr-seek": "no", "hue": "0", "brightness": "0", "contrast": "0", "saturation": "0", "gamma": "0", "sharpen": "0",
        "volume-max": "130", "replaygain": "no", "video-aspect-override": "-1", "audio-delay": "0", "sub-visibility": "yes",
        "sub-delay": "0", "sub-scale": "1", "sub-bold": "no", "sub-scale-by-window": "yes", "sub-outline-size": "1",
        "sub-shadow-offset": "0", "sub-file-paths": "", "shuffle": "no", "framedrop": "no", "vid": "auto", "aid": "auto",
        "sid": "auto", "video-zoom": "0", "video-crop": "", "video-unscaled": "no", "panscan": "0",
    })

    readonly property list<string> bandLabels: Equalizer.labels()

    // The output device row stores mpv's description of the device; mpv lists the devices
    // only once it runs, and changing the device lists them again, so set it only when it differs.
    function applyAudioDevice() {
        const choice = stored("audio/output/output-device")
        if (choice === undefined)
            return
        const devices = JSON.parse(PlayerBridge.audioDevices || "[]")
        const wanted = choice === "System default" ? "auto" : devices.find(device => device.description === choice)?.name
        const current = devices.find(device => device.selected)?.name
        if (wanted && wanted !== current)
            PlayerBridge.setAudioDevice(wanted)
    }

    function applyAudioFilters() {
        const equalizer = stored("audio/effects/equalizer", false) ? JSON.stringify(Equalizer.gains(bandLabels, key => stored(key))) : ""
        const compressorParams = Compressor.graph(band => stored("audio/compressor/" + band))
        const effects = {
            // Set from the player's audio panel.
            stereoMode: stored("audio/stereo-mode", "Stereo").toLowerCase(),
            normalize: stored("audio/loudness/normalize-loudness", false),
            // LUFS typed in a field; the core keeps its default outside -70 to -5.
            loudnessTarget: parseFloat(stored("audio/loudness/target-level", "")),
            nightMode: stored("audio/loudness/night-mode", false),
            compressor: stored("audio/effects/compressor", false) || compressorParams !== "",
            compressorParams,
            stereoWidening: stored("audio/effects/stereo-widening", false),
            karaoke: stored("audio/effects/karaoke", false),
            chorus: stored("audio/effects/chorus-flanger", false),
            // Semitones, typed in a field.
            pitch: parseFloat(stored("audio/effects/pitch-shift", "0")) || 0,
            twoPass: stored("audio/effects/two-pass", false),
            // D-051: the mode only counts while "Spatial audio" is on.
            spatial: stored("audio/effects/spatial-audio", false)
                ? ({ "Headphone virtualization": "headphones", "Crossfeed": "crossfeed", "Speakers (5.1 upmix)": "speakers" })[stored("audio/effects/spatial-audio-mode", "Headphone virtualization")] ?? "headphones"
                : "",
        }
        PlayerBridge.setAudioFilters(JSON.stringify(effects), equalizer)
    }

    // Settings that only set how playback starts, applied once (later changes wait for the next start).
    readonly property var startOptions: ({
        "playback/startup/default-playback-speed": position => ({ "speed": Math.round((0.25 + position * 1.75) * 20) / 20 }),
        "audio/volume/startup-volume": choice => choice === 1 ? { "volume": root.startVolume() } : ({}),
    })
    property bool started: false

    Component.onCompleted: {
        LibraryBridge.setIncludeHidden(stored("library/opening-files/show-hidden-files", false))
        LibraryBridge.setLibraryEnabled(stored("library/metadata-artwork/use-the-media-library", true))
        LibraryBridge.setFolderArtwork(stored("library/metadata-artwork/fetch-titles-and-artwork", "From the file only") === "From the file and its folder")
    }

    // Sends every changed setting to mpv; call once the player exists and after each change.
    function apply() {
        const profile = SettingsBridge.revision >= 0 ? SettingsBridge.profile() : root.sentProfile
        root.switching = root.sentProfile !== "" && profile !== root.sentProfile
        LibraryBridge.setIncludeHidden(stored("library/opening-files/show-hidden-files", false))
        LibraryBridge.setLibraryEnabled(stored("library/metadata-artwork/use-the-media-library", true))
        LibraryBridge.setFolderArtwork(stored("library/metadata-artwork/fetch-titles-and-artwork", "From the file only") === "From the file and its folder")
        applyDiagnostics()
        applyRepeat()
        applyCrop()
        applyAudioFilters()
        PlayerBridge.setVideoExtras(stored("video/overlay/text", ""), stored("video/overlay/position", "Bottom"),
            Number(stored("video/advanced/denoise", 0)) || 0, AppContext.fontUrl("Inter-Regular.ttf").replace("file://", ""))
        // D-052: the visualizer of audio-only files.
        PlayerBridge.setVisualizer(stored("audio/visualization/visualizer", "Disabled"), stored("audio/visualization/visualization-size", "Match window"))
        // D-059: the playback panel's "Show Subtitle Timeline on Seekbar".
        PlayerBridge.setSubtitleTimeline(stored("player/playback/subtitle-timeline", false))
        applyAudioDevice()
        const next = {}
        const send = table => {
            for (const key in table) {
                const value = stored(key)
                if (value === undefined)
                    continue
                const options = table[key](value)
                for (const name in options) {
                    PlayerBridge.setOption(name, String(options[name]))
                    next[name] = String(options[name])
                }
            }
        }
        send(mpvOptions)
        if (root.switching) {
            for (const name in root.sentOptions)
                if (next[name] === undefined && root.optionDefault[name] !== undefined)
                    PlayerBridge.setOption(name, root.optionDefault[name])
        }
        root.sentOptions = next
        root.sentProfile = profile
        root.switching = false
        // -L, -R and -Z on the command line win over Repeat and Shuffle.
        for (const [name, value] of JSON.parse(AppContext.sessionOptions()))
            PlayerBridge.setOption(name, value)
        if (!started) {
            started = true
            send(startOptions)
        }
    }

    property Connections changes: Connections {
        target: SettingsBridge
        function onChanged() { root.apply() }
    }
    property Connections devices: Connections {
        target: PlayerBridge
        function onTracksChanged() { root.applyAudioDevice() }
    }
}
