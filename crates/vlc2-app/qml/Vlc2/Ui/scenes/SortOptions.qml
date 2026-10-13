import QtQuick
import Vlc2.Ui

// Figma `Sorting Options` 856:2215.
OptionList {
    options: ["Unwatched First", "Watched First", "Newest First", "Oldest First", "Title A-Z", "Title Z-A", "Artist A-Z", "Artist Z-A",
        "Album A-Z", "Album Z-A", "Track Number Ascending", "Track Number Descending", "URI Ascending", "URI Descending",
        "Disc Number Ascending", "Disc Number Descending"].map((label, index) => ({ label: label, checked: index === 0 }))
}
