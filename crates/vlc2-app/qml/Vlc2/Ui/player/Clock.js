.pragma library

// Seconds as "hh:mm:ss", the player's time format (Figma "Current Time" 1904:7238).
function format(s) {
    const total = Math.max(0, Math.floor(s))
    const pad = n => String(n).padStart(2, "0")
    return pad(Math.floor(total / 3600)) + ":" + pad(Math.floor(total / 60) % 60) + ":" + pad(total % 60)
}
