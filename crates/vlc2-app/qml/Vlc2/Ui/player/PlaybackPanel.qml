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
    property string sleepTimer: sleepTimers[0]
    readonly property var sleepTimers: [qsTr("Off"), qsTr("15 minutes"), qsTr("30 minutes"), qsTr("45 minutes"), qsTr("1 hour")]
    readonly property real slowest: 0.25
    readonly property real fastest: 2

    signal tabRequested(string kind)
    signal speedRequested(real speed)
    signal reverseRequested(bool on)
    signal sleepTimerRequested(string choice)

    implicitWidth: 400
    implicitHeight: 946

    // Takes the press so it does not fall through to the video underneath.
    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds }

    RoundRect {
        anchors.fill: parent
        radius: 10
        color: Theme.overlay(Theme.bgB1Transparent)
    }
    RoundRect {
        width: root.width
        height: 50
        topRadius: 10
        bottomRadius: 0
        color: Theme.bgB2
    }

    Repeater {
        model: [
            { kind: "playback", x: 6, w: 108, icon: "playback", selected: "playback-selected-twotone", label: qsTr("Playback") },
            { kind: "video", x: 114, w: 85, icon: "video", label: qsTr("Video") },
            { kind: "audio", x: 200, w: 85, icon: "audio", label: qsTr("Audio") },
            { kind: "subtitle", x: 286, w: 108, icon: "subtitles", label: qsTr("Subtitles") },
        ]

        Item {
            id: tab

            required property var modelData
            readonly property bool current: modelData.kind === "playback"
            readonly property real contentX: (width - 28 - tabLabel.width) / 2

            x: modelData.x
            width: modelData.w
            height: 50

            Icon {
                x: tab.contentX
                y: 14
                width: 20
                height: 20
                name: tab.current ? tab.modelData.selected : tab.modelData.icon
                color: tab.current ? figmaColor : Theme.fgA4
            }
            UiText {
                id: tabLabel

                x: tab.contentX + 28
                y: 16.5
                text: tab.modelData.label
                color: tab.current ? Theme.fgA2 : Theme.fgA3
                font.pixelSize: 12
            }
            Rectangle {
                x: 8
                y: 48
                width: tab.width - 16
                height: 2
                color: Theme.accentMain
                visible: tab.current
            }
            TapHandler {
                enabled: !tab.current
                onTapped: root.tabRequested(tab.modelData.kind)
            }
            Accessible.role: Accessible.PageTab
            Accessible.name: tab.modelData.label
        }
    }

    component Label: UiText {
        x: 24
        color: Theme.fgA3
        font.pixelSize: 14
    }
    // A row without a feature behind it yet.
    component Pending: Item {
        opacity: 0.4
        enabled: false
    }
    component Choice: RoundRect {
        id: choice

        property string text
        property var options: []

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
            current: choice.text
            onChosen: option => choice.chosen(option)
        }
        TapHandler { onTapped: menu.open() }
        Accessible.role: Accessible.ComboBox
        Accessible.name: choice.text
    }

    // The subtitle timeline, the statistics overlay and the visualizers are not built yet.
    Pending {
        Label { y: 78.5; text: qsTr("Show Subtitle Timeline on Seekbar") }
        Toggle { x: 312; y: 71; checked: false }
        Label { y: 130.5; text: qsTr("Show Statistics") }
        Toggle { x: 312; y: 123; checked: false }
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
        text: root.sleepTimer
        options: root.sleepTimers
        onChosen: option => root.sleepTimerRequested(option)
    }

    Pending {
        Label { y: 310.5; text: qsTr("Audio Visualizer") }
        Choice { y: 295; text: qsTr("Disabled") }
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
