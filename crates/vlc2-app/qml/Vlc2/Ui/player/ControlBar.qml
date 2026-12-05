pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "SubTimeline.js" as SubTimeline

// Bottom bar of the Figma "Player" screens ("Controls" 491:1780). The "music"
// variant adds ±15 s buttons, shows the waveform and drops the video buttons;
// the "sub timeline" variant shows a stretch of the file with its subtitles (D-059).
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
    property list<real> peaks
    property string waveformNote: ""
    readonly property real seekX: music ? 330 : 254
    // "Show Subtitle Timeline on Seekbar", and the subtitles' start, end, start, end… in seconds.
    property bool subtitleTimeline: false
    property list<real> cues
    readonly property bool timeline: subtitleTimeline && cues.length > 0 && duration > 0 && !music
    property real timelineSpan: SubTimeline.defaultSpan
    property real timelineStart: 0
    // Off after "<" or ">" until the next seek, so the window stays where it was moved.
    property bool timelineFollows: true
    readonly property real span: Math.min(timelineSpan, duration)
    readonly property bool zoomed: timeline && span < duration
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

    function follow() {
        if (timeline && timelineFollows)
            timelineStart = SubTimeline.followed(timelineStart, span, position, duration)
    }
    function seekTo(seconds) {
        timelineFollows = true
        seekRequested(seconds)
    }

    onPositionChanged: follow()
    onTimelineChanged: follow()
    onSpanChanged: follow()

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

    // Go to time (Ctrl+T): the current time turns into its input.
    function editTime() {
        currentTime.edit()
    }

    TimeLabel {
        id: currentTime

        x: root.seekX - 84
        y: 13
        seconds: root.zoomed ? root.timelineStart : root.position
        suffix: root.zoomed ? "*" : ""
        hoverable: true
        Accessible.name: root.zoomed ? qsTr("Start of the timeline") : qsTr("Current time")
        onClicked: edit()
        onEdited: seconds => root.seekTo(Math.min(seconds, root.duration))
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
        timeline: root.timeline
        cues: root.cues
        from: root.zoomed ? root.timelineStart / root.duration : 0
        to: root.zoomed ? (root.timelineStart + root.span) / root.duration : 1
        onSeekRequested: fraction => root.seekTo(fraction * root.duration)
        onZoomRequested: direction => root.timelineSpan = SubTimeline.zoomed(root.span, direction, root.duration)
        onPanRequested: direction => {
            root.timelineFollows = false
            root.timelineStart = SubTimeline.panned(root.timelineStart, root.span, direction, root.duration)
        }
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
        seconds: root.zoomed ? root.timelineStart + root.span : root.showRemaining ? root.duration - root.position : root.duration
        prefix: root.showRemaining && !root.zoomed ? "-" : ""
        suffix: root.zoomed ? "*" : ""
        Accessible.name: root.zoomed ? qsTr("End of the timeline") : root.showRemaining ? qsTr("Remaining time") : qsTr("Duration")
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

    // Placed by their distance from the right edge.
    component PanelButton: IconButton {
        property real fromRight
        x: root.width - fromRight
        y: 11
    }
    PanelButton {
        fromRight: root.music ? 100 : 184
        iconName: root.openPanel === "audio" ? "audio-active" : "audio"
        Accessible.name: qsTr("Audio")
        onClicked: root.audioRequested()
    }
    PanelButton {
        fromRight: 142
        visible: !root.music
        iconName: root.openPanel === "subtitle" ? "subtitles-active" : "subtitles"
        Accessible.name: qsTr("Subtitles")
        onClicked: root.subtitlesRequested()
    }
    PanelButton {
        fromRight: 100
        visible: !root.music
        iconName: "playback-settings"
        Accessible.name: qsTr("Playback settings")
        onClicked: root.settingsRequested()
    }
    PanelButton {
        fromRight: 50
        iconName: root.openPanel === "queue" ? "lists-active" : "lists"
        Accessible.name: qsTr("Queue")
        onClicked: root.playlistRequested()
    }
}
