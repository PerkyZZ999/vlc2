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

// Hz of a band label ("60 Hz", "16 KHz"); NaN for the preamp.
function frequency(label) {
    return parseFloat(label) * (/k/i.test(label) ? 1000 : 1)
}

// `[preamp, [[frequency, gain], …]]` from the bands' labels and `levelOf(key)`
// (undefined for a band that was never moved).
function gains(labels, levelOf) {
    const gainOf = label => {
        const level = levelOf(key(label))
        return level === undefined ? 0 : gain(level)
    }
    const bands = labels.filter(label => !isNaN(frequency(label)))
    return [labels.length > bands.length ? gainOf(labels.find(label => isNaN(frequency(label)))) : 0, bands.map(label => [frequency(label), gainOf(label)])]
}

// Gains in dB of the ten bands, 60 Hz to 16 KHz, per preset of the "Equalizer
// preset" dropdown (VLC's 10-band tables). "None" and "Flat" are all zero.
const presets = {
    "Classical": [0, 0, 0, 0, 0, 0, -7.2, -7.2, -7.2, -9.6],
    "Club": [0, 0, 8, 5.6, 5.6, 5.6, 3.2, 0, 0, 0],
    "Dance": [9.6, 7.2, 2.4, 0, 0, -5.6, -7.2, -7.2, 0, 0],
    "Full base": [-8, 9.6, 9.6, 5.6, 1.6, -4, -8, -10.4, -11.2, -11.2],
    "Full base & treble": [7.2, 5.6, 0, -7.2, -4.8, 1.6, 8, 11.2, 12, 12],
    "Full treble": [-9.6, -9.6, -9.6, -4, 2.4, 11.2, 16, 16, 16, 16.8],
    "Headphones": [4.8, 11.2, 5.6, -3.2, -2.4, 1.6, 4.8, 9.6, 12.8, 14.4],
    "Large hall": [10.4, 10.4, 5.6, 5.6, 0, -4.8, -4.8, -4.8, 0, 0],
    "Live": [-4.8, 0, 4, 5.6, 5.6, 5.6, 4, 2.4, 2.4, 2.4],
    "Party": [7.2, 7.2, 0, 0, 0, 0, 0, 0, 7.2, 7.2],
    "Pop": [-1.6, 4.8, 7.2, 8, 5.6, 0, -2.4, -2.4, -1.6, -1.6],
    "Reggae": [0, 0, 0, -5.6, 0, 6.4, 6.4, 0, 0, 0],
    "Rock": [8, 4.8, -5.6, -8, -3.2, 4, 8.8, 11.2, 11.2, 11.2],
    "Ska": [-2.4, -4.8, -4, 0, 4, 5.6, 8.8, 9.6, 11.2, 9.6],
    "Soft": [4.8, 1.6, 0, -2.4, 0, 4, 8, 9.6, 11.2, 12],
    "Soft rock": [4, 4, 2.4, 0, -4, -5.6, -3.2, 0, 2.4, 8.8],
    "Techno": [8, 5.6, 0, -5.6, -4.8, 0, 8, 9.6, 9.6, 8.8],
}
const presetKey = "audio/effects/equalizer-preset"

// Slider level 0..1 of each band (by key) for a preset; the preamp returns to 0 dB.
function presetLevels(name, labels) {
    const gains = presets[name] ?? []
    const bands = labels.filter(label => !isNaN(frequency(label)))
    return labels.map(label => [key(label), (gains[bands.indexOf(label)] ?? 0) / (2 * range) + 0.5])
}
