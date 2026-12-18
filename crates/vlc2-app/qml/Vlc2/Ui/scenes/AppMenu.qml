import QtQuick
import Vlc2.Ui

// Figma `menu` 6062:13354.
OptionList {
    width: 375
    options: [
        { label: "Open File(s)", icon: "file-twotone", shortcut: "Ctrl + O" },
        { label: "Open Folder", icon: "folder-twotone", shortcut: "Ctrl + F" },
        { label: "Open Network Stream", icon: "streaming-twotone", shortcut: "Ctrl + N" },
        { label: "Open Disc", icon: "disc-twotone", shortcut: "Ctrl + D" },
        { label: "Open Capture Device", icon: "capture-device-twotone", shortcut: "Ctrl + C" },
        { label: "Convert", icon: "swap-twotone", shortcut: "Ctrl + R" },
        { label: "Open Recent", icon: "recent-twotone", more: true },
        { label: "Profile (Movies)", icon: "profile-twotone", more: true, spaceBefore: 1 },
        { label: "Keyboard Shortcuts", icon: "hotkeys-twotone" },
        { label: "Customize Player", icon: "paint-twotone" },
        { label: "Settings", icon: "settings-twotone", shortcut: "Ctrl + P" },
        { label: "About MediaCone", icon: "info-twotone", shortcut: "Shift + F1" },
    ]
}
