import QtQuick
import Vlc2.Ui

// Seek bar of the Figma "Controls" bar (491:1780, "Frame 21"): the played part
// ends in an 8 px handle. Dragging reports `seekRequested(0..1)`.
Item {
    id: root

    property real value: 0
    property bool handleVisible: true
    readonly property real shown: drag.active ? drag.fraction : Math.max(0, Math.min(1, value))

    signal seekRequested(real fraction)

    implicitWidth: 400
    implicitHeight: 28

    RoundRect {
        anchors.fill: parent
        radius: 6
        color: Theme.bgB2
    }

    RoundRect {
        x: 2
        y: 2
        width: handle.x + handle.width - x
        height: root.height - 4
        radius: 4
        color: Theme.bgAccentBright
    }

    RoundRect {
        id: handle

        x: 2 + root.shown * (root.width - 4 - width)
        y: 2
        width: 8
        height: root.height - 4
        radius: 4
        color: Theme.accentMain
        visible: root.handleVisible
    }

    MouseArea {
        id: drag

        readonly property bool active: pressed
        readonly property real fraction: Math.max(0, Math.min(1, (mouseX - 2 - handle.width / 2) / (root.width - 4 - handle.width)))

        anchors.fill: parent
        onPressed: root.seekRequested(fraction)
        onPositionChanged: root.seekRequested(fraction)
    }

    Accessible.role: Accessible.Slider
    Accessible.name: qsTr("Position")
    Accessible.description: Math.round(root.shown * 100) + " %"
}
