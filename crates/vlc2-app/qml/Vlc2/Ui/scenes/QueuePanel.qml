import QtQuick
import Vlc2.Ui

// Figma "Controls", variant queue: the `Queue` panel 463:831 with its mock content.
QueuePanel {
    queue.entries: [
        { title: "The Wand_S01E11.mp4", duration: 1386 },
        { title: "The Wand_S01E12.mp4", duration: 1458 },
        { title: "The Wand_S01E13.mp4", duration: 1500 },
        { title: "The Wand_S01E14.mp4", duration: 1355 },
    ]
}
