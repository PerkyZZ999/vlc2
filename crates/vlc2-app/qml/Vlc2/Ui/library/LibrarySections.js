.pragma library

// Files added one at a time live under this root (vlc2_library::LOOSE_ROOT).
const loose = "vlc2:files"

// Home is hidden when the media library is off. The other rows stay, including Add.
function visible(rows, home) {
    return home ? rows : rows.filter(row => row.section !== "home")
}

// A folder's label. The loose root is "Files"; anything else is its own name.
function title(path) {
    return path === loose ? qsTr("Files") : path.substring(path.lastIndexOf("/") + 1)
}
