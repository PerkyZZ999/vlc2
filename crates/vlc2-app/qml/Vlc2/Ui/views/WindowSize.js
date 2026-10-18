.pragma library

// Size forced when the window opens, or null to keep the remembered size.
// Compact mode is the smallest size whose controls still fit.
function opened(compact, minimumWidth, minimumHeight) {
    if (!compact)
        return null
    return { width: minimumWidth, height: minimumHeight }
}
