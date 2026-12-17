.pragma library

// What one press of VLC 3's player hotkeys changes (D-065).

// The option after `current`, from the start again after the last one or an unknown value.
function nextOption(options, current) {
    return options[(options.indexOf(current) + 1) % options.length]
}
