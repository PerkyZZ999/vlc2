.pragma library

// Home is hidden when the media library is off. The other rows stay, including Add.
function visible(rows, home) {
    return home ? rows : rows.filter(row => row.section !== "home")
}
