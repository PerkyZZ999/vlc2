import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma `Miniplayer`, variant Default (970:3090), with its mock content.
MiniPlayer {
    title: "The Wand_S01E11.mp4"
    folder: "S01"
    artist: "S01"
    progress: 88 / 363

    Image {
        anchors.fill: parent
        source: AppContext.fixture("library/mini.png")
    }
}
