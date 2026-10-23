import QtQuick
import Vlc2.Ui

// Figma "Controls", variant "sub timeline" (3744:12361): 01:50 to 02:40 of a 25:40
// file with the position in the middle; the cues are Figma's marks in seconds.
ControlBar {
    width: 1920
    position: 135
    duration: 1540
    volume: 50
    subtitleTimeline: true
    timelineSpan: 50
    timelineStart: 110
    cues: [110.142, 110.952, 111.763, 112.249, 112.816, 114.072, 114.923, 118.246, 119.704, 123.067, 124.485, 125.904,
        130.604, 131.455, 135.588, 140.166, 141.017, 143.975, 146.447, 149.121, 150.255, 152.241, 154.753, 156.738]
}
