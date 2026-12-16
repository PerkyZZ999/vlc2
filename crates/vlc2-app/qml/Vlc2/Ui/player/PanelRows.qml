import QtQuick
import Vlc2.Ui
import vlc2_app
import "../settings/Equalizer.js" as Equalizer
import "../settings/SettingsOptions.js" as SettingsOptions
import "Compressor.js" as Compressor

// Display values, choices and bindings for the player's three settings panels.
QtObject {
    readonly property var rows: Object.assign({
        "audio/filters/2-pass": settingRow("audio/effects/two-pass"),
        "audio/filters/compressor": settingRow("audio/effects/compressor"),
        "audio/filters/spatializer": settingRow("audio/effects/spatial-audio"),
        "audio/filters/stereo-widener": settingRow("audio/effects/stereo-widening"),
        // Semitones, -12 to +12 across the slider.
        "audio/filters/adjust-pitch": Object.assign(settingRow("audio/effects/pitch-shift",
            text => (parseFloat(text) || 0) / 24 + 0.5, position => String(Math.round((position * 2 - 1) * 12))), { start: 0.5 }),
        "audio/filters/equalizer": {
            options: [qsTr("None")].concat(SettingsOptions.options["audio/effects/equalizer-preset"].filter(name => name !== "None" && name !== "Flat")),
            stored: () => Stored.value("audio/effects/equalizer", false) ? Stored.value("audio/effects/equalizer-preset", "Flat") : qsTr("None"),
            store: choice => SettingsBridge.selectEqualizer(choice === qsTr("None") ? "None" : choice, true),
        },
        "audio/defaults/stereo-mode#2": Object.assign(settingRow("audio/stereo-mode"), {
            options: [qsTr("Stereo"), qsTr("Mono"), qsTr("Left"), qsTr("Right"), qsTr("Reverse")],
            start: qsTr("Stereo"),
        }),
        // The settings window's subtitle font and colours; a tap on a colour opens the colour dialog.
        "subtitle/appearance/subtitle-font": Object.assign(settingRow("subtitles/appearance/font"), { text: v => v }),
        "subtitle/appearance/text-color": Object.assign(settingRow("subtitles/appearance/text-color"), { text: v => v, color: true }),
        "subtitle/appearance/outline-color": Object.assign(settingRow("subtitles/appearance/outline-color"), { text: v => v, color: true }),
        // For this session; the settings' "Crop" is the default.
        "video/defaults/crop": { options: SettingsOptions.withRatios([qsTr("Default"), "16:9", "16:10", "4:3", "5:4", "1:1", "2.35:1", "2.39:1"], Stored.value("video/snapshots/custom-crop-ratios", "")) },
        "video/defaults/hdr": {
            options: [qsTr("Auto"), qsTr("On"), qsTr("Off")],
        },
        // Streams opened through yt-dlp, as "Preferred video quality" in the settings.
        "video/defaults/resolution": {
            options: [qsTr("Best Available"), "2160p", "1440p", "1080p", "720p", "480p"],
        },
        "subtitle/synchronization/subtitle-track-delay": { start: 0.5, text: v => qsTr("%1 s").arg(((v * 2 - 1) * 10).toFixed(3)) },
        // Half to twice the speed, neutral in the middle (Figma's thumb sits at the start).
        "subtitle/synchronization/subtitle-speed": {
            start: 0.5, text: v => qsTr("%1 fps").arg(Math.pow(2, v * 2 - 1).toFixed(3)),
        },
        "audio/synchronization/audio-track-delay": { start: 0.5, text: v => qsTr("%1 s").arg(((v * 2 - 1) * 10).toFixed(3)) },
        // The settings' "Background" and "Background opacity": at 0 there is no box.
        "subtitle/appearance/background-opacity": {
            stored: () => {
                const choice = Stored.value("subtitles/appearance/background", "None")
                return choice === "None" ? 0 : Stored.value("subtitles/appearance/background-opacity", choice === "Opaque" ? 1 : 0.5)
            },
            store: opacity => SettingsBridge.setPanelLevel("subtitles/appearance/background-opacity", opacity),
        },
        // A tap raises the subtitles by 20 pixels, up to 100.
        "subtitle/appearance/subtitle-offset": {
            start: 0,
            next: v => (v + 20) % 120,
            text: v => qsTr("%1px").arg(v),
        },
        "subtitle/appearance/embedded-sub-format": { start: true },
        "video/defaults/rotate": { start: 0, next: v => (v + 90) % 360, text: v => qsTr("%1 deg").arg(v) },
        "video/defaults/zoom": {
            options: [qsTr("1:4 Quarter"), qsTr("1:2 Half"), qsTr("1:1 Original"), qsTr("2:1 Double")],
        },
        "video/defaults/aspect-ratio": {
            options: SettingsOptions.withRatios([qsTr("Default"), "16:9", "16:10", "4:3", "5:4", "1:1", "2.21:1", "2.35:1", "2.39:1"], Stored.value("video/snapshots/custom-aspect-ratios", "")),
        },
        "video/essential/hue": settingRow("video/picture/hue"),
        "video/essential/brightness": settingRow("video/picture/brightness"),
        "video/essential/contrast": settingRow("video/picture/contrast"),
        "video/essential/saturation": settingRow("video/picture/saturation"),
        "video/essential/gamma": settingRow("video/picture/gamma"),
        "video/essential/sharpen-sigma": settingRow("video/effects/sharpen"),
        "video/overlay/text": Object.assign(settingRow("video/overlay/text"), { text: v => v || qsTr("None") }),
        "video/overlay/position": Object.assign(settingRow("video/overlay/position"), {
            options: [qsTr("Bottom"), qsTr("Center"), qsTr("Top")],
            start: qsTr("Bottom"),
        }),
        "video/advanced/denoise": Object.assign(settingRow("video/advanced/denoise"), { start: 0 }),
    }, sectionRows())

    // Rows that share the same controls across the open sections.
    function sectionRows() {
        const sections = {}
        for (const edge of ["top", "bottom", "left", "right"])
            sections["video/crop/" + edge] = { start: 0, next: v => (v || 0) + 8, text: v => qsTr("%1 px").arg(v || 0) }
        for (const label of Equalizer.labels()) {
            const storedKey = Equalizer.key(label)
            const band = storedKey.slice(Equalizer.prefix.length)
            sections["audio/equalizer/" + band] = sliderRow(storedKey, value => qsTr("%1 dB").arg(Equalizer.gain(value).toFixed(1)))
        }
        for (const band of PlayerBridge.compressorBands()) {
            const key = "audio/compressor/" + band
            sections[key] = sliderRow(key, value => Compressor.text(band, PlayerBridge.compressorValue(band, value)))
        }
        return sections
    }

    function sliderRow(key, text) {
        return { stored: () => Stored.value(key), store: value => SettingsBridge.setPanelLevel(key, value), text }
    }

    // A panel row that is the settings row `key`, with `read` / `write` between the stored and the shown value.
    function settingRow(key, read = v => v, write = v => v) {
        return {
            stored: () => { const value = Stored.value(key, undefined); return value === undefined ? undefined : read(value) },
            store: value => SettingsBridge.setValue(key, JSON.stringify(write(value))),
        }
    }
}
