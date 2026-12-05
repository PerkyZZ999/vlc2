pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Figma panel of the control bar's playback-settings button ("Controls",
// variant playback 2238:9432): tabs, then switches, the sleep timer, the
// visualizer and the playback speed. The other tabs lead to the track panels.
Item {
    id: root

    // Playback rate, 0.25 to 2.
    property real speed: 1
    property bool reverse: false
    property bool statistics: false
    property bool subtitleTimeline: false
    property string sleepTimer: sleepTimers[0]
    property string visualizer: visualizers[0]
    // The values of "audio/visualization/visualizer", as Settings shows them.
    readonly property list<string> visualizers: ["Disabled", "Spectometer", "Scope", "Spectrum", "Waveform"]
    readonly property list<string> sleepTimers: [qsTr("Off"), qsTr("15 minutes"), qsTr("30 minutes"), qsTr("45 minutes"), qsTr("1 hour")]
    readonly property real slowest: 0.25
    readonly property real fastest: 2

    signal tabRequested(string kind)
    signal speedRequested(real speed)
    signal reverseRequested(bool on)
    signal statisticsRequested(bool on)
    signal subtitleTimelineRequested(bool on)
    signal sleepTimerRequested(string choice)
    signal visualizerRequested(string choice)

    implicitWidth: 400
    implicitHeight: 946

    OverVideo {}

    RoundRect {
        anchors.fill: parent
        radius: 10
        color: Theme.overlay(Theme.bgB1Transparent)
    }
    PanelTabs {
        current: "playback"
        onRequested: kind => root.tabRequested(kind)
    }

    component Label: UiText {
        x: 24
        color: Theme.fgA3
        font.pixelSize: 14
    }
    component Choice: RoundRect {
        id: choice

        property string text
        property var options: []
        property list<string> icons
        // What the choice is about, for screen readers; the shown value is its description.
        property string label

        signal chosen(string option)

        x: 160
        width: 220
        height: 48
        radius: 6
        color: Theme.bgB2

        RoundRect {
            x: 2
            y: 2
            width: 216
            height: 44
            radius: 4
            color: Theme.bgA4

            UiText {
                x: 16
                y: 13.5
                text: choice.text
                color: Theme.fgA2
                font.pixelSize: 14
            }
            Icon { x: 180; y: 10; name: "chevron-down" }
        }
        DropdownMenu {
            id: menu

            width: choice.width
            rowHeight: 44
            options: choice.options
            icons: choice.icons
            current: choice.text
            onChosen: option => choice.chosen(option)
        }
        TapHandler { onTapped: menu.open() }
        KeyTarget { onActivated: menu.open() }
        Accessible.role: Accessible.ComboBox
        Accessible.name: choice.label || choice.text
        Accessible.description: choice.text
    }

    // D-059: the seek bar shows the subtitles' times (Controls "sub timeline").
    Label { y: 78.5; text: qsTr("Show Subtitle Timeline on Seekbar") }
    Toggle {
        x: 312
        y: 71
        checked: root.subtitleTimeline
        onToggled: root.subtitleTimelineRequested(checked)
        Accessible.name: qsTr("Show Subtitle Timeline on Seekbar")
    }

    Label { y: 130.5; text: qsTr("Show Statistics") }
    Toggle {
        x: 312
        y: 123
        checked: root.statistics
        onToggled: root.statisticsRequested(checked)
        Accessible.name: qsTr("Show Statistics")
    }

    Label { y: 182.5; text: qsTr("Reverse") }
    Toggle {
        x: 312
        y: 175
        checked: root.reverse
        onToggled: root.reverseRequested(checked)
        Accessible.name: qsTr("Reverse")
    }

    Label { y: 242.5; text: qsTr("Sleep Timer") }
    Choice {
        y: 227
        label: qsTr("Sleep Timer")
        text: root.sleepTimer
        options: root.sleepTimers
        onChosen: option => root.sleepTimerRequested(option)
    }

    // D-052's setting, from the player (2372:8639).
    Label { y: 310.5; text: qsTr("Audio Visualizer") }
    Choice {
        y: 295
        label: qsTr("Audio Visualizer")
        text: root.visualizer
        options: root.visualizers
        icons: ["", "spectometer-twotone", "scope-twotone", "spectrum-twotone", "waveform-twotone"]
        onChosen: option => root.visualizerRequested(option)
    }

    Label { y: 376.5; text: qsTr("Speed") }
    RoundRect {
        x: 240
        y: 369
        width: 140
        height: 32
        radius: 6
        color: Theme.bgB2
        borderWidth: 2
        borderColor: Theme.bgA3Transparent

        UiText {
            x: 12
            y: 7.5
            text: qsTr("%1x").arg(Math.round(range.shown * 100) / 100)
            color: Theme.fgA3
            font.pixelSize: 14
        }
    }

    Item {
        id: range

        readonly property real travel: width - 8
        readonly property real position: (shown - root.slowest) / (root.fastest - root.slowest)
        // Speeds snap to steps of 0.05.
        readonly property real shown: drag.pressed ? Math.round((root.slowest + drag.fraction * (root.fastest - root.slowest)) * 20) / 20 : root.speed

        x: 20
        y: 421
        width: 360
        height: 49

        RoundRect {
            y: 4
            width: parent.width
            height: 16
            radius: 6
            color: Theme.bgB2

            RoundRect {
                x: 2
                y: 2
                width: range.position * range.travel + 2
                height: 12
                radius: 4
                color: Theme.bgAccentBright
            }
            Repeater {
                model: 6

                Rectangle {
                    required property int index

                    x: 3 + (index + 1) / 7 * range.travel
                    y: 5
                    width: 2
                    height: 6
                    color: Theme.sliderTick
                }
            }
            RoundRect {
                x: range.position * range.travel
                y: -4
                width: 8
                height: 24
                radius: 4
                color: Theme.accentDim
            }
        }
        MouseArea {
            id: drag

            readonly property real fraction: Math.max(0, Math.min(1, (mouseX - 4) / range.travel))

            width: parent.width
            height: 24
            onReleased: root.speedRequested(range.shown)
        }
        KeyTarget {
            stepping: true
            anchors.fill: undefined
            y: 4
            width: parent.width
            height: 16
            onStepped: direction => root.speedRequested(Math.max(root.slowest, Math.min(root.fastest, Math.round((root.speed + direction * 0.05) * 20) / 20)))
        }
        Repeater {
            model: ["0.25", "0.5", "0.75", "1", "1.25", "1.5", "1.75", "2"]

            UiText {
                required property string modelData
                required property int index

                x: index === 0 ? 2 : index === 7 ? range.width - width - 2 : 4 + index / 7 * range.travel - width / 2
                y: 34
                text: modelData
                color: Theme.fgA3
                font.pixelSize: 12
            }
        }
    }
}
