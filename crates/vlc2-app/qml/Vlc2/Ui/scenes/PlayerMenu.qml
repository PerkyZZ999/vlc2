import QtQuick
import Vlc2.Ui

// Figma `right-click menu` 6065:13616.
OptionList {
    width: 292
    options: [
        { label: "Play", icon: "playback-twotone", shortcut: "Space" },
        { label: "Stop", icon: "stop-twotone", shortcut: "S" },
        { label: "Previous Item", icon: "previous-twotone", shortcut: "P" },
        { label: "Next Item", icon: "next-twotone", shortcut: "N" },
        { label: "Record", icon: "record-twotone", shortcut: "R" },
        { label: "Hide UI", icon: "ui", shortcut: "Ctrl + \\", spaceBefore: 1 },
        { label: "Playback", icon: "playback-selected-twotone", more: true, spaceBefore: 1 },
        { label: "Video", icon: "video-twotone", more: true },
        { label: "Audio", icon: "audio-twotone", more: true },
        { label: "Subtitle", icon: "subtitles-twotone", more: true },
        { label: "More Settings", icon: "settings-twotone", more: true, spaceBefore: 1 },
        { label: "Playlist", icon: "playlist-twotone", more: true },
        { label: "Open Media", icon: "file-twotone", more: true },
        { label: "Quit MediaCone", icon: "quit-twotone", shortcut: "Ctrl + Q" },
    ]
}
