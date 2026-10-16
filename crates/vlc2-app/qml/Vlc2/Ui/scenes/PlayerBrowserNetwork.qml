import QtQuick
import Vlc2.Ui

// Figma `sidebar` variant "network" (858:5294): the library beside the player on Network.
PlayerBrowser {
    width: 427
    height: 986
    section: "network"
    crumbs: ["Network"]
    rows: [
        { kind: "add", title: "Add Network Stream" },
        { kind: "playlist", title: "Podcasts", streams: true },
        { kind: "playlist", title: "Radio", streams: true },
    ]
}
