import QtQuick
import Vlc2.Ui

// Figma `View Options` 858:3290.
OptionList {
    options: [
        { label: "Grid View", icon: "grid" },
        { label: "List View", icon: "list", checked: true },
    ]
}
