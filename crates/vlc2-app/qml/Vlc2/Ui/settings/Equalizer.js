// The equalizer's numbers: bands are stored as slider levels 0..1 under
// `prefix` + the band's slug, and sound as gains from -range to +range dB.
.pragma library
.import "SettingsData.js" as SettingsData

const range = 20
const prefix = "audio/effects/equalizer/"

// Labels of the equalizer editor's bands (and preamp), as Figma draws them.
function labels() {
    return Object.values(SettingsData.frames)
        .map(frame => frame.items.find(item => item.type === "equalizer" && item.open))
        .find(editor => editor).bands.map(band => band.label)
}

function key(label) {
    return prefix + label.toLowerCase().replace(/[^a-z0-9]+/g, "-")
}

function gain(level) {
    return Math.round((level * 2 - 1) * range * 10) / 10
}
