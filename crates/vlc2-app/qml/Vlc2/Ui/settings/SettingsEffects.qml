import QtQuick
import vlc2_app
import "Equalizer.js" as Equalizer
import "SettingsData.js" as SettingsData
import "SettingsRows.js" as SettingsRows

// Makes stored settings act on playback: each key below maps its value to an
// mpv option. Only rows the user changed are applied; untouched ones leave
// mpv's own defaults alone. Sliders store 0..1 along their Figma scale.
QtObject {
    id: root

    readonly property var mpvOptions: ({
        "playback/seeking/seek-precisely": on => ["hr-seek", on ? "yes" : "no"],
        "video/picture/hue": position => ["hue", root.around("video/picture/hue", position)],
        "video/picture/brightness": position => ["brightness", root.around("video/picture/brightness", position)],
        "video/picture/contrast": position => ["contrast", root.around("video/picture/contrast", position)],
        "video/picture/saturation": position => ["saturation", root.around("video/picture/saturation", position)],
        "video/picture/gamma": position => ["gamma", root.around("video/picture/gamma", position)],
        "audio/volume/maximum-volume": position => ["volume-max", Math.round(100 + position * 200)],
        "audio/loudness/replay-gain": choice => ["replaygain", ({ Track: "track", Album: "album" })[choice] ?? "no"],
        "video/deinterlacing/deinterlacing": choice => ["deinterlace", ({ On: "yes", Off: "no" })[choice] ?? "auto"],
        "video/framing/aspect-ratio": choice => ["video-aspect-override", choice === "Automatic" ? "-1" : choice],
        "audio/tracks/audio-delay": seconds => ["audio-delay", Number(seconds) || 0],
        "subtitles/tracks-languages/enable-subtitles": on => ["sub-visibility", on ? "yes" : "no"],
        "subtitles/loading-subtitles/load-subtitle-files-automatically": on => ["sub-auto", on ? "fuzzy" : "no"],
        "subtitles/appearance/bold": on => ["sub-bold", on ? "yes" : "no"],
        "subtitles/timing/subtitle-delay": position => ["sub-delay", root.centred(position, 5)],
        "subtitles/on-screen-messages/ignore-styling-in-ass-and-ssa-subtitles": on => ["sub-ass-override", on ? "strip" : "scale"],
    })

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

    // "Repeat" needs two mpv options.
    function applyRepeat() {
        const choice = stored("playback/order/repeat")
        if (choice === undefined)
            return
        PlayerBridge.setOption("loop-file", choice === "One" ? "inf" : "no")
        PlayerBridge.setOption("loop-playlist", choice === "All" ? "inf" : "no")
    }

    readonly property var bandLabels: Object.values(SettingsData.frames)
        .map(frame => frame.items.find(item => item.type === "equalizer" && item.open))
        .find(editor => editor).bands.map(band => band.label)

    function applyAudioFilters() {
        const equalizer = stored("audio/effects/equalizer", false) ? JSON.stringify(Equalizer.gains(bandLabels, key => stored(key))) : ""
        PlayerBridge.setAudioFilters(stored("audio/loudness/normalize-loudness", false), equalizer)
    }

    // Sends every changed setting to mpv; call once the player exists and after each change.
    function apply() {
        applyRepeat()
        applyAudioFilters()
        for (const key in mpvOptions) {
            const value = stored(key)
            if (value === undefined)
                continue
            const [name, text] = mpvOptions[key](value)
            PlayerBridge.setOption(name, String(text))
        }
    }

    property Connections changes: Connections {
        target: SettingsBridge
        function onChanged() { root.apply() }
    }
}
