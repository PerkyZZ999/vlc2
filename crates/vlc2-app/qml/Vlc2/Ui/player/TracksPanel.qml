pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Figma panel above the control bar ("Controls" 491:1780, variants video /
// audio / subtitles): tabs over the tracks of the current file, plus the audio
// output devices or the external subtitle files.
Item {
    id: root

    // "video", "audio" or "subtitle"
    property string tab: "subtitle"
    // [{ id, kind, title, selected, external }]
    property var tracks: []
    // [{ name, description, selected }]
    property var audioDevices: []

    readonly property var shown: tracks.filter(track => track.kind === tab)
    readonly property var embedded: shown.filter(track => !track.external)
    readonly property var external: shown.filter(track => track.external)
    readonly property bool split: tab !== "video"

    signal tabRequested(string kind)
    signal trackSelected(string kind, int id)
    // A subtitle shown together with the selected one. A negative id clears it.
    signal secondarySelected(int id)
    signal audioDeviceSelected(string name)
    signal addSubtitleRequested()
    signal editSubtitlesRequested()
    signal refreshDevicesRequested()
    signal preferencesRequested()

    implicitWidth: 400
    implicitHeight: 524

    OverVideo {}

    component Row: Item {
        id: row

        property string label
        property bool selected: false
        // A second subtitle, marked with the dim check. Hidden until the pointer is there or it is on,
        // so the Figma frame (one accent check) is unchanged at rest.
        property bool secondable: false
        property bool secondary: false

        signal clicked()
        signal secondaryClicked()

        width: 360
        height: 32

        HoverFill {
            radius: 4
            hovered: rowHover.hovered
            pressed: rowTap.pressed
        }
        Icon { x: 4; y: 4; name: "check-active"; visible: row.selected }
        Icon {
            x: 332
            y: 4
            visible: row.secondable && (row.secondary || rowHover.hovered)
            name: "check-selected"
            color: row.secondary ? Theme.fgA2 : Theme.fgA4
            HoverHandler { id: secondHover }
            TapHandler { onTapped: row.secondaryClicked() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Second subtitle")
        }
        UiText {
            x: 42
            y: 7.5
            width: row.secondable ? 280 : 318
            text: row.label
            color: rowHover.hovered ? Theme.lift(Theme.fgA1) : Theme.fgA1
            elide: Text.ElideRight
            font.pixelSize: 14

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        }
        HoverHandler { id: rowHover }
        TapHandler {
            id: rowTap

            enabled: !secondHover.hovered
            onTapped: row.clicked()
        }
        KeyTarget { radius: 4; walking: true; onActivated: row.clicked() }
        Accessible.role: Accessible.RadioButton
        Accessible.name: row.label
        Accessible.checked: row.selected
    }

    component Heading: UiText {
        x: 28
        color: Theme.fgA3
        font.pixelSize: 14
    }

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
            { kind: "video", icon: "video", label: qsTr("Video") },
            { kind: "audio", icon: "audio", label: qsTr("Audio") },
            { kind: "subtitle", icon: "subtitles", label: qsTr("Subtitles") },
        ]

        Item {
            id: tabItem

            required property var modelData
            required property int index
            readonly property bool current: root.tab === modelData.kind
            readonly property real contentX: 8 + (width - 16 - 28 - tabLabel.width) / 2

            x: 6 + index * (width + 1)
            width: (root.width - 14) / 3
            height: 50

            Icon {
                x: tabItem.contentX
                y: 14
                width: 20
                height: 20
                name: tabItem.current ? tabItem.modelData.icon + "-twotone" : tabItem.modelData.icon
                color: tabItem.current ? figmaColor : tabHover.hovered ? Theme.lift(Theme.fgA4) : Theme.fgA4

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            UiText {
                id: tabLabel

                x: tabItem.contentX + 28
                y: 16.5
                text: tabItem.modelData.label
                color: tabItem.current ? Theme.fgA2 : tabHover.hovered ? Theme.lift(Theme.fgA3) : Theme.fgA3
                font.pixelSize: 12

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            HoverHandler { id: tabHover }
            TapHandler { onTapped: root.tabRequested(tabItem.modelData.kind) }
            KeyTarget { radius: 4; onActivated: root.tabRequested(tabItem.modelData.kind) }
            Accessible.role: Accessible.PageTab
            Accessible.name: tabItem.modelData.label
        }
    }

    // The underline slides to the chosen tab.
    Rectangle {
        readonly property int index: ["video", "audio", "subtitle"].indexOf(root.tab)
        readonly property real tabWidth: (root.width - 14) / 3

        x: 6 + index * (tabWidth + 1) + 8
        y: 48
        width: tabWidth - 16
        height: 2
        color: Theme.accentMain
        visible: index >= 0

        Behavior on x { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
    }

    Heading { y: 72.5; text: qsTr("Embedded Tracks") }

    ListView {
        x: 20
        y: 112
        width: 360
        height: root.split ? 138 : 339
        clip: true
        spacing: 12
        boundsBehavior: Flickable.StopAtBounds
        model: [{ id: -1, title: qsTr("None"), selected: false }].concat(root.embedded)
        delegate: Row {
            required property var modelData

            label: modelData.title
            selected: modelData.selected
            secondable: root.tab === "subtitle" && modelData.id >= 0
            secondary: !!modelData.secondary
            onClicked: root.trackSelected(root.tab, modelData.id)
            onSecondaryClicked: root.secondarySelected(modelData.secondary ? -1 : modelData.id)
        }
    }

    Heading {
        y: root.tab === "audio" ? 273.5 : 273
        visible: root.split
        text: root.tab === "audio" ? qsTr("Output Device") : qsTr("External Tracks")
    }

    IconButton {
        x: 304
        y: 269.5
        width: 24
        height: 24
        visible: root.tab === "subtitle"
        iconName: "edit"
        iconColor: Theme.fgA3
        Accessible.name: qsTr("Edit external subtitles")
        onClicked: root.editSubtitlesRequested()
    }

    IconButton {
        x: 348
        y: root.tab === "audio" ? 270 : 269.5
        width: 24
        height: 24
        visible: root.split
        iconName: root.tab === "audio" ? "refresh" : "add"
        iconColor: Theme.fgA3
        Accessible.name: root.tab === "audio" ? qsTr("Refresh output devices") : qsTr("Add subtitle file")
        onClicked: root.tab === "audio" ? root.refreshDevicesRequested() : root.addSubtitleRequested()
    }

    ListView {
        x: 20
        y: root.tab === "audio" ? 313 : 312.5
        width: 360
        height: 138
        visible: root.split
        clip: true
        spacing: 12
        boundsBehavior: Flickable.StopAtBounds
        model: root.tab === "audio" ? root.audioDevices : root.external
        delegate: Row {
            required property var modelData

            label: root.tab === "audio" ? modelData.description : modelData.title
            selected: modelData.selected
            secondable: root.tab === "subtitle" && modelData.id >= 0
            secondary: !!modelData.secondary
            onClicked: root.tab === "audio" ? root.audioDeviceSelected(modelData.name) : root.trackSelected(root.tab, modelData.id)
            onSecondaryClicked: root.secondarySelected(modelData.secondary ? -1 : modelData.id)
        }
    }

    RoundRect {
        x: 20
        y: 472
        width: 360
        height: 32
        radius: 4
        color: preferencesHover.hovered ? Theme.bgA4 : Theme.bgB2

        UiText {
            x: (parent.width - width) / 2
            y: 7.5
            text: qsTr("Show Preferences")
            color: preferencesHover.hovered ? Theme.fgA2 : Theme.fgA3
            font.pixelSize: 14
        }
        HoverHandler { id: preferencesHover }
        TapHandler { onTapped: root.preferencesRequested() }
        KeyTarget { radius: 4; onActivated: root.preferencesRequested() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Show Preferences")
    }
}
