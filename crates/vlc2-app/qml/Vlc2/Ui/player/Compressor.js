.pragma library

function text(band, value) {
    const number = value.toFixed(1)
    if (band === "attack" || band === "release")
        return number + " ms"
    if (band === "ratio")
        return number + " : 1"
    if (band === "threshold" || band === "makeup-gain" || band === "knee-radius")
        return number + " dB"
    return number
}
