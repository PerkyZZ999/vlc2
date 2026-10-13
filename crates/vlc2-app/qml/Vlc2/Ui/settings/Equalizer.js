// The equalizer's numbers: bands are stored as slider levels 0..1 under
// `prefix` + the band's slug, and sound as gains from -range to +range dB.
.pragma library

const range = 20
const prefix = "audio/effects/equalizer/"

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
