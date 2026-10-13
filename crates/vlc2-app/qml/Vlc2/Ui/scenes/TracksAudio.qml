import QtQuick
import Vlc2.Ui

// Figma "Controls", variant "audio": panel 496:2523 with its mock tracks.
TracksPanel {
    tab: "audio"
    tracks: [
        { id: 1, kind: "audio", title: "English", selected: false, external: false },
        { id: 2, kind: "audio", title: "Japanese", selected: true, external: false },
    ]
    audioDevices: [
        { name: "speakers", description: "Speakers", selected: false },
        { name: "headphones", description: "Headphones", selected: true },
    ]
}
