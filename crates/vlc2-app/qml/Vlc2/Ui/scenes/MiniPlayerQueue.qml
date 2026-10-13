import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma `Miniplayer`, Variant2 (970:3092): the queue open, with its mock content.
MiniPlayer {
    title: "The Wand_S01E11.mp4"
    folder: "S01"
    artist: "S01"
    progress: 88 / 363
    queueOpen: true
    queue.entries: [
        { title: "The Wand_S01E11.mp4", duration: 1386 },
        { title: "The Wand_S01E12.mp4", duration: 1458 },
        { title: "The Wand_S01E13.mp4", duration: 1500 },
        { title: "The Wand_S01E14.mp4", duration: 1355 },
    ]

    Image {
        anchors.fill: parent
        source: AppContext.fixture("library/mini.png")
    }
}
