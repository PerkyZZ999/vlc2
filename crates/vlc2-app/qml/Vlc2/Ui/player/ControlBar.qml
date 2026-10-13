import QtQuick
import Vlc2.Ui

// Bottom bar of the Figma "Player" screens ("Controls" 491:1780).
Rectangle {
    id: root

    property real position: 0
    property real duration: 0
    property bool playing: false
    property real volume: 100
    property bool muted: false
    // The duration label shows the time left instead (Figma "Duration", state=click).
    property bool showRemaining: false
    property alias seekBar: seekBar
    // Floating over the video (hide-UI mode) instead of docked below it.
    property bool overlay: false
    // Track panel tab that is open above the bar: "", "video", "audio" or "subtitle".
    property string openPanel

    signal previousRequested()
    signal nextRequested()
    signal playPauseRequested()
    signal seekRequested(real seconds)
    signal volumeRequested(real percent)
    signal muteRequested()
    signal audioRequested()
    signal subtitlesRequested()
    signal settingsRequested()
    signal playlistRequested()

    implicitWidth: 1920
    implicitHeight: 54
    color: overlay ? Theme.overlay(Theme.bgA3Transparent) : Theme.bgA3
    border.width: overlay ? 1 : 0
    border.color: Theme.dividerDim

    // Takes the press so it does not fall through to the video underneath.
    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds }

    IconButton {
        x: 20
        y: 13
        height: 28
        iconName: "previous"
        Accessible.name: qsTr("Previous")
        onClicked: root.previousRequested()
    }

    PlayButton {
        x: 58
        y: 13
        playing: root.playing
        Accessible.name: root.playing ? qsTr("Pause") : qsTr("Play")
        onClicked: root.playPauseRequested()
    }

    IconButton {
        x: 120
        y: 13
        height: 28
        iconName: "next"
        Accessible.name: qsTr("Next")
        onClicked: root.nextRequested()
    }

    TimeLabel {
        x: 170
        y: 13
        seconds: root.position
        hoverable: true
        Accessible.name: qsTr("Current time")
        onClicked: edit()
        onEdited: seconds => root.seekRequested(Math.min(seconds, root.duration))
    }

    SeekBar {
        id: seekBar

        x: 254
        y: 13
        width: root.width - 254 - 428
        value: root.duration > 0 ? root.position / root.duration : 0
        onSeekRequested: fraction => root.seekRequested(fraction * root.duration)
    }

    TimeLabel {
        x: root.width - 420
        y: 13
        textY: 5
        seconds: root.showRemaining ? root.duration - root.position : root.duration
        prefix: root.showRemaining ? "-" : ""
        Accessible.name: root.showRemaining ? qsTr("Remaining time") : qsTr("Duration")
        onClicked: root.showRemaining = !root.showRemaining
    }

    IconButton {
        x: root.width - 327
        y: 11
        iconName: root.muted || root.volume <= 0 ? "close-none" : root.volume < 25 ? "close-low" : root.volume < 50 ? "close-medium" : "volume-high"
        Accessible.name: root.muted ? qsTr("Unmute") : qsTr("Mute")
        onClicked: root.muteRequested()
    }

    VolumeMeter {
        x: root.width - 292
        y: 13
        volume: root.muted ? 0 : root.volume
        onVolumeRequested: percent => root.volumeRequested(percent)
    }

    Repeater {
        model: [
            { right: 184, icon: root.openPanel === "audio" ? "audio-active" : "audio", name: qsTr("Audio"), action: () => root.audioRequested() },
            { right: 142, icon: root.openPanel === "subtitle" ? "subtitles-active" : "subtitles", name: qsTr("Subtitles"), action: () => root.subtitlesRequested() },
            { right: 100, icon: "playback-settings", name: qsTr("Playback settings"), action: () => root.settingsRequested() },
            { right: 50, icon: "lists", name: qsTr("Playlist"), action: () => root.playlistRequested() },
        ]

        IconButton {
            required property var modelData

            x: root.width - modelData.right
            y: 11
            iconName: modelData.icon
            Accessible.name: modelData.name
            onClicked: modelData.action()
        }
    }
}
