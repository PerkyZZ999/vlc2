pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Tab strip of the playback and settings panels (Figma "Controls", variants
// playback 2238:9432, video / audio / subtitle settings): Playback, Video,
// Audio, Subtitles.
Item {
    id: root

    // "playback", "video", "audio" or "subtitle".
    property string current
    readonly property var tabs: [
        { kind: "playback", x: 6, w: 108, icon: "playback", selected: "playback-selected-twotone", label: qsTr("Playback") },
        { kind: "video", x: 114, w: 85, icon: "video", selected: "video-twotone", label: qsTr("Video") },
        { kind: "audio", x: 200, w: 85, icon: "audio", selected: "audio-twotone", label: qsTr("Audio") },
        { kind: "subtitle", x: 286, w: 108, icon: "subtitles", selected: "subtitles-twotone", label: qsTr("Subtitles") },
    ]

    signal requested(string kind)

    width: 400
    height: 50

    RoundRect {
        anchors.fill: parent
        topRadius: 10
        bottomRadius: 0
        color: Theme.bgB2
    }

    Repeater {
        model: root.tabs

        Item {
            id: tab

            required property var modelData
            readonly property bool current: modelData.kind === root.current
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
                color: tab.current ? figmaColor : tabHover.hovered ? Theme.lift(Theme.fgA4) : Theme.fgA4

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            UiText {
                id: tabLabel

                x: tab.contentX + 28
                y: 16.5
                text: tab.modelData.label
                color: tab.current ? Theme.fgA2 : tabHover.hovered ? Theme.lift(Theme.fgA3) : Theme.fgA3
                font.pixelSize: 12

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            HoverHandler { id: tabHover }
            TapHandler {
                enabled: !tab.current
                onTapped: root.requested(tab.modelData.kind)
            }
            KeyTarget { radius: 4; enabled: !tab.current; onActivated: root.requested(tab.modelData.kind) }
            Accessible.role: Accessible.PageTab
            Accessible.name: tab.modelData.label
        }
    }
    // The underline slides to the chosen tab.
    Rectangle {
        readonly property var tab: root.tabs.find(t => t.kind === root.current)

        x: (tab?.x ?? 0) + 8
        y: 48
        width: (tab?.w ?? 16) - 16
        height: 2
        color: Theme.accentMain
        visible: tab !== undefined

        Behavior on x { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        Behavior on width { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
    }
}
