.pragma library

// Folders open on a single click. Someone used to double-clicking them would
// have the second click land on whatever the new folder shows at that spot, so
// a folder does not open within a double-click interval of the previous one.
let opened = 0

function allows(interval) {
    const now = Date.now()
    if (now - opened < interval)
        return false
    opened = now
    return true
}
