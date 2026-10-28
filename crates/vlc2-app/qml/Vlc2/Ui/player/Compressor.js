// The compressor section's bars (Figma "Audio - Compressor Settings").
// Each bar is drawn at `drawn` for the number `label`. Dragging scales from that.
.pragma library

const anchors = {
    "fm5-peak": [0.1424, 0.2],
    "attack": [0.0696, 25],
    "release": [0.1519, 100],
    "threshold": [0.6297, -11],
    "ratio": [0.3038, 4],
    "knee-radius": [0.4873, 5],
    "makeup-gain": [0.3228, 7],
}

function value(band, position) {
    const spec = anchors[band]
    if (!spec)
        return 0
    return spec[0] > 0 ? position / spec[0] * spec[1] : spec[1]
}

function text(band, position) {
    const number = value(band, position).toFixed(1)
    if (band === "attack" || band === "release")
        return number + " ms"
    if (band === "ratio")
        return number + " : 1"
    if (band === "threshold" || band === "makeup-gain" || band === "knee-radius")
        return number + " dB"
    return number
}

// ffmpeg's acompressor line, or "" when the section was never touched.
// `levelOf(band)` is the stored slider 0..1, or undefined.
function graph(levelOf) {
    const bands = Object.keys(anchors)
    if (!bands.some(band => levelOf(band) !== undefined))
        return ""
    const at = band => value(band, levelOf(band) ?? anchors[band][0])
    const threshold = Math.pow(10, at("threshold") / 20)
    const detection = at("fm5-peak") >= 0.1 ? "peak" : "rms"
    return "acompressor=threshold=" + threshold.toFixed(4)
        + ":ratio=" + at("ratio").toFixed(2)
        + ":attack=" + at("attack").toFixed(1)
        + ":release=" + at("release").toFixed(1)
        + ":knee=" + at("knee-radius").toFixed(2)
        + ":makeup=" + at("makeup-gain").toFixed(2)
        + ":detection=" + detection
}
