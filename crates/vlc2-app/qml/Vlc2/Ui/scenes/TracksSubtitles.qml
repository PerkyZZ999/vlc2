import QtQuick
import Vlc2.Ui

// Figma "Controls", variant "subtitles": panel 491:2243 with its mock tracks.
TracksPanel {
    tab: "subtitle"
    tracks: [
        { id: 1, kind: "subtitle", title: "English", selected: true, external: false },
        { id: 2, kind: "subtitle", title: "Japanese", selected: false, external: false },
        { id: 3, kind: "subtitle", title: "The_Wand_S01_EN.srt", selected: false, external: true },
    ]
}
