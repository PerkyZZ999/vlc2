pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Bottom bar of the Figma "Player" screens ("Controls" 491:1780). The "music"
// variant adds ±15 s buttons, shows the waveform and drops the video buttons.
Rectangle {
    id: root

    property real position: 0
    property real duration: 0
    property bool playing: false
    property real volume: 100
    property bool muted: false
    // Seconds per arrow key on the seek bar (the short skip), and percent on the volume meter.
    property real seekStep: 10
    property real volumeStep: 5
    readonly property real seekFraction: duration > 0 ? seekStep / duration : 0.05
    // The duration label shows the time left instead (Figma "Duration", state=click).
    property bool showRemaining: false
    property alias seekBar: seekBar
    // Floating over the video (hide-UI mode) instead of docked below it.
    property bool overlay: false
    // Panel that is open above the bar: "", "video", "audio", "subtitle" or "queue".
    property string openPanel
    property bool music: false
    // Loudness samples for the waveform (see WaveformSeekBar).
    property var peaks: []
    property string waveformNote: ""
    readonly property real seekX: music ? 330 : 254
    readonly property real seekRight: music ? 344 : 428

    signal previousRequested()
    signal nextRequested()
    signal playPauseRequested()
    signal seekRequested(real seconds)
    signal skipRequested(real seconds)
    signal volumeRequested(real percent)
    signal muteRequested()
    signal audioRequested()
    signal subtitlesRequested()
    signal settingsRequested()
    signal playlistRequested()

    implicitWidth: 1920
    implicitHeight: 54
    color: overlay ? Theme.barOverlay : Theme.bgA3
    border.width: overlay ? 1 : 0
    border.color: Theme.dividerDim

    OverVideo {}

    IconButton {
        x: 20
        y: 13
        height: 28
        iconName: "previous"
        Accessible.name: qsTr("Previous")
        onClicked: root.previousRequested()
    }

    IconButton {
        x: 58
        y: 13
        height: 28
        visible: root.music
        iconName: "backward-15-sec"
        Accessible.name: qsTr("Back 15 seconds")
        onClicked: root.skipRequested(-15)
    }

    IconButton {
        x: 158
        y: 13
        height: 28
        visible: root.music
        iconName: "forward-15-sec"
        Accessible.name: qsTr("Forward 15 seconds")
        onClicked: root.skipRequested(15)
    }

    PlayButton {
        x: root.music ? 96 : 58
        y: 13
        playing: root.playing
        Accessible.name: root.playing ? qsTr("Pause") : qsTr("Play")
        onClicked: root.playPauseRequested()
    }

    IconButton {
        x: root.music ? 196 : 120
        y: 13
        height: 28
        iconName: "next"
        Accessible.name: qsTr("Next")
        onClicked: root.nextRequested()
    }

    TimeLabel {
        x: root.seekX - 84
        y: 13
        seconds: root.position
        hoverable: true
        Accessible.name: qsTr("Current time")
        onClicked: edit()
        onEdited: seconds => root.seekRequested(Math.min(seconds, root.duration))
    }

    SeekBar {
        id: seekBar

        x: root.seekX
        y: 13
        width: root.width - root.seekX - root.seekRight
        visible: !root.music
        value: root.duration > 0 ? root.position / root.duration : 0
        duration: root.duration
        step: root.seekFraction
        onSeekRequested: fraction => root.seekRequested(fraction * root.duration)
    }

    WaveformSeekBar {
        x: root.seekX
        y: 13
        width: seekBar.width
        visible: root.music
        value: seekBar.value
        peaks: root.peaks
        note: root.waveformNote
        step: root.seekFraction
        onSeekRequested: fraction => root.seekRequested(fraction * root.duration)
    }

    TimeLabel {
        x: root.width - root.seekRight + 8
        y: 13
        textY: 5
        seconds: root.showRemaining ? root.duration - root.position : root.duration
        prefix: root.showRemaining ? "-" : ""
        Accessible.name: root.showRemaining ? qsTr("Remaining time") : qsTr("Duration")
        onClicked: root.showRemaining = !root.showRemaining
    }

    IconButton {
        x: root.width - (root.music ? 243 : 327)
        y: 11
        iconName: root.muted || root.volume <= 0 ? "close-none" : root.volume < 25 ? "close-low" : root.volume < 50 ? "close-medium" : "volume-high"
        Accessible.name: root.muted ? qsTr("Unmute") : qsTr("Mute")
        onClicked: root.muteRequested()
    }

    VolumeMeter {
        x: root.width - (root.music ? 208 : 292)
        y: 13
        volume: root.muted ? 0 : root.volume
        level: root.volume
        step: root.volumeStep
        onVolumeRequested: percent => root.volumeRequested(percent)
    }

    Repeater {
        model: [
            { right: root.music ? 100 : 184, icon: root.openPanel === "audio" ? "audio-active" : "audio", name: qsTr("Audio"), action: () => root.audioRequested() },
            { right: 142, video: true, icon: root.openPanel === "subtitle" ? "subtitles-active" : "subtitles", name: qsTr("Subtitles"), action: () => root.subtitlesRequested() },
            { right: 100, video: true, icon: "playback-settings", name: qsTr("Playback settings"), action: () => root.settingsRequested() },
            { right: 50, icon: root.openPanel === "queue" ? "lists-active" : "lists", name: qsTr("Queue"), action: () => root.playlistRequested() },
        ]

        IconButton {
            required property var modelData

            x: root.width - modelData.right
            y: 11
            visible: !(root.music && modelData.video)
            iconName: modelData.icon
            Accessible.name: modelData.name
            onClicked: modelData.action()
        }
    }
}
