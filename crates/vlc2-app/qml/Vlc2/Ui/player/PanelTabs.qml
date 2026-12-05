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

    signal requested(string kind)

    width: 400
    height: 50

    RoundRect {
        anchors.fill: parent
        topRadius: 10
        bottomRadius: 0
        color: Theme.bgB2
    }

    component Tab: Item {
        id: tab

        required property string kind
        required property string icon
        required property string selected
        required property string label
        readonly property bool current: kind === root.current
        readonly property real contentX: (width - 28 - tabLabel.width) / 2

        height: 50

        Icon {
            x: tab.contentX
            y: 14
            width: 20
            height: 20
            name: tab.current ? tab.selected : tab.icon
            color: tab.current ? figmaColor : tabHover.hovered ? Theme.lift(Theme.fgA4) : Theme.fgA4

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        }
        UiText {
            id: tabLabel

            x: tab.contentX + 28
            y: 16.5
            text: tab.label
            color: tab.current ? Theme.fgA2 : tabHover.hovered ? Theme.lift(Theme.fgA3) : Theme.fgA3
            font.pixelSize: 12

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        }
        HoverHandler { id: tabHover }
        TapHandler {
            enabled: !tab.current
            onTapped: root.requested(tab.kind)
        }
        KeyTarget { radius: 4; enabled: !tab.current; onActivated: root.requested(tab.kind) }
        Accessible.role: Accessible.PageTab
        Accessible.name: tab.label
    }

    Tab { id: playbackTab; x: 6; width: 108; kind: "playback"; icon: "playback"; selected: "playback-selected-twotone"; label: qsTr("Playback") }
    Tab { id: videoTab; x: 114; width: 85; kind: "video"; icon: "video"; selected: "video-twotone"; label: qsTr("Video") }
    Tab { id: audioTab; x: 200; width: 85; kind: "audio"; icon: "audio"; selected: "audio-twotone"; label: qsTr("Audio") }
    Tab { id: subtitleTab; x: 286; width: 108; kind: "subtitle"; icon: "subtitles"; selected: "subtitles-twotone"; label: qsTr("Subtitles") }
    // The underline slides to the chosen tab.
    Rectangle {
        readonly property Tab tab: [playbackTab, videoTab, audioTab, subtitleTab].find(t => t.current) ?? null

        x: (tab?.x ?? 0) + 8
        y: 48
        width: (tab?.width ?? 16) - 16
        height: 2
        color: Theme.accentMain
        visible: tab !== null

        Behavior on x { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        Behavior on width { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
    }
}
