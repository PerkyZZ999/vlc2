import QtQuick
import Vlc2.Ui
import "Clock.js" as Clock
import "SliderKeys.js" as SliderKeys

// Seek bar of the Figma "Controls" bar (491:1780, "Frame 21"): the played part
// ends in an 8 px handle. Dragging reports `seekRequested(0..1)`. With a
// `duration`, hovering shows the time under the pointer (D-030); with
// `previews` the bubble also shows `picture`, asked for by `previewWanted` (D-042).
Item {
    id: root

    property real value: 0
    property bool handleVisible: true
    property real duration: 0
    // Fraction of the bar per arrow key. The control bar sets this from the short skip.
    property real step: 0.05
    // "Show thumbnail while scrubbing": ask for pictures and show them in the bubble.
    property bool previews: false
    // File URL of the picture under the pointer; empty while it is being made.
    property string picture
    readonly property real shown: drag.active ? drag.fraction : Math.max(0, Math.min(1, value))

    signal seekRequested(real fraction)
    signal previewWanted(real fraction)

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

    Rectangle {
        x: Math.max(2, Math.min(root.width - 4, drag.mouseX - 1))
        y: 2
        width: 2
        height: root.height - 4
        color: Theme.fgA2
        opacity: drag.containsMouse && !drag.pressed ? 0.6 : 0

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast } }
    }

    RoundRect {
        id: bubble

        x: Math.max(0, Math.min(root.width - width, drag.mouseX - width / 2))
        y: -height - 8
        readonly property bool pictured: root.previews && preview.status === Image.Ready

        width: pictured ? preview.width + 8 : bubbleText.implicitWidth + 16
        height: pictured ? preview.height + 30 : 26
        radius: 6
        color: Theme.bgB2
        borderWidth: 1
        borderColor: Theme.bgA4
        visible: root.duration > 0 && opacity > 0
        opacity: drag.containsMouse ? 1 : 0

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast } }

        Image {
            id: preview

            x: 4
            y: 4
            width: 160
            height: sourceSize.width > 0 ? Math.round(width * sourceSize.height / sourceSize.width) : 90
            visible: bubble.pictured
            source: root.previews ? root.picture : ""
            asynchronous: true
            cache: false
            fillMode: Image.PreserveAspectFit
        }

        UiText {
            id: bubbleText

            x: (bubble.width - implicitWidth) / 2
            y: bubble.height - 21
            text: Clock.format(drag.fraction * root.duration)
            color: Theme.fgA2
            font.pixelSize: 12
        }
    }

    MouseArea {
        id: drag

        readonly property bool active: pressed
        readonly property real fraction: Math.max(0, Math.min(1, (mouseX - 2 - handle.width / 2) / (root.width - 4 - handle.width)))

        anchors.fill: parent
        hoverEnabled: true
        onPressed: root.seekRequested(fraction)
        onPositionChanged: {
            if (pressed)
                root.seekRequested(fraction)
            if (root.previews && root.duration > 0)
                root.previewWanted(fraction)
        }
    }

    KeyTarget {
        stepping: true
        horizontal: true
        onStepped: direction => root.seekRequested(SliderKeys.moved(root.value, direction, root.step, 0, 1))
    }

    Accessible.role: Accessible.Slider
    Accessible.name: qsTr("Position")
    Accessible.description: Math.round(root.shown * 100) + " %"
}
