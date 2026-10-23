.pragma library

// What one press of VLC 3's player hotkeys changes (D-065).

// The option after `current`, from the start again after the last one or an unknown value.
function nextOption(options, current) {
    return options[(options.indexOf(current) + 1) % options.length]
}

// A delay row's slider position (0..1 for -10..+10 s, as the panels draw it) moved by `seconds`.
function delayPosition(position, seconds) {
    const delay = Math.max(-10, Math.min(10, (position * 2 - 1) * 10 + seconds))
    return (Math.round(delay * 1000) / 1000 / 10 + 1) / 2
}

// Seconds of a delay row's slider position, to the millisecond.
function delaySeconds(position) {
    return Math.round((position * 2 - 1) * 10000) / 1000
}

// The speed one step of 0.1 faster (1) or slower (-1), within the playback panel's 0.25x to 2x.
function stepSpeed(speed, direction) {
    return Math.max(0.25, Math.min(2, Math.round((speed + direction * 0.1) * 20) / 20))
}
