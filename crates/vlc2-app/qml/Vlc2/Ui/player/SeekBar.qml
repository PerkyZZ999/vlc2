pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import Vlc2.Ui
import "Clock.js" as Clock
import "SliderKeys.js" as SliderKeys
import "SubTimeline.js" as SubTimeline

// Seek bar of the Figma "Controls" bar (491:1780, "Frame 21"): the played part
// ends in an 8 px handle. Dragging reports `seekRequested(0..1)`. With a
// `duration`, hovering shows the time under the pointer (D-030); with
// `previews` the bubble also shows `picture`, asked for by `previewWanted` (D-042).
// With `timeline` it is Figma's "sub timeline" bar (3744:12361, D-059): subtitle
// cues as marks, the part of the file from `from` to `to`, and zoom / move buttons.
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
    // The part of the file the bar shows, as fractions of it.
    property real from: 0
    property real to: 1
    property bool timeline: false
    // Start, end, start, end… in seconds of the subtitles.
    property list<real> cues
    readonly property real windowStart: from * duration
    readonly property real windowSpan: (to - from) * duration
    readonly property list<real> shownCues: timeline ? SubTimeline.shown(cues, windowStart, windowSpan) : []
    // Where `shown` sits in the bar, 0..1 while it is in view.
    readonly property real place: (shown - from) / (to - from)

    signal seekRequested(real fraction)
    signal previewWanted(real fraction)
    // "+" (1) or "-" (-1), and ">" (1) or "<" (-1).
    signal zoomRequested(int direction)
    signal panRequested(int direction)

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
        visible: root.place >= 0
    }

    Repeater {
        model: root.shownCues.length / 2

        Rectangle {
            required property int index
            readonly property real perSecond: (root.width - 4) / root.windowSpan
            readonly property real startX: 2 + Math.max(0, (root.shownCues[2 * index] - root.windowStart) * perSecond)
            readonly property real endX: Math.min(root.width - 2, 2 + (root.shownCues[2 * index + 1] - root.windowStart) * perSecond)

            x: startX
            y: 2
            width: Math.max(1, endX - startX)
            height: root.height - 4
            radius: 1
            color: Theme.cueMark
        }
    }

    RoundRect {
        id: handle

        x: 2 + Math.max(0, Math.min(1, root.place)) * (root.width - 4 - width)
        y: 2
        width: 8
        height: root.height - 4
        radius: 4
        color: Theme.accentMain
        visible: root.handleVisible && root.place >= 0 && root.place <= 1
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
        readonly property real fraction: root.from + (root.to - root.from)
            * Math.max(0, Math.min(1, (mouseX - 2 - handle.width / 2) / (root.width - 4 - handle.width)))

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

    // A zoom or move button of the subtitle timeline: Accent/Dim with a dark outline and mark.
    component EdgeButton: RoundRect {
        id: edge

        default property alias mark: face.data
        property string name
        property real faceWidth: 18

        signal clicked()

        y: 0
        width: faceWidth + 4
        height: root.height
        radius: 6
        color: Theme.bgB2
        visible: root.timeline

        RoundRect {
            id: face

            x: 2
            y: 2
            width: edge.faceWidth
            height: edge.height - 4
            radius: 4
            color: Theme.accentDim
        }
        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onClicked: edge.clicked()
        }
        KeyTarget { onActivated: edge.clicked() }
        Accessible.role: Accessible.Button
        Accessible.name: edge.name
    }
    component Chevron: Shape {
        id: chevron

        property bool pointsRight: false

        x: pointsRight ? 8 : 7
        y: 6
        width: 4
        height: 12
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            strokeWidth: 2
            strokeColor: Theme.bgB2
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            startX: chevron.pointsRight ? 0 : 4
            startY: 0
            PathLine { x: chevron.pointsRight ? 4 : 0; y: 6 }
            PathLine { x: chevron.pointsRight ? 0 : 4; y: 12 }
        }
    }
    // A 2 px stroke with round caps.
    component Bar: Rectangle {
        radius: 1
        color: Theme.bgB2
    }

    EdgeButton {
        x: 0
        name: qsTr("Earlier")
        onClicked: root.panRequested(-1)
        Chevron {}
    }
    EdgeButton {
        x: 20
        name: qsTr("Zoom out")
        onClicked: root.zoomRequested(-1)
        faceWidth: 22
        Bar { x: 5; y: 11; width: 12; height: 2 }
    }
    EdgeButton {
        x: root.width - 44
        name: qsTr("Zoom in")
        onClicked: root.zoomRequested(1)
        faceWidth: 22
        Bar { x: 5; y: 11; width: 12; height: 2 }
        Bar { x: 10; y: 6; width: 2; height: 12 }
    }
    EdgeButton {
        x: root.width - 20
        name: qsTr("Later")
        onClicked: root.panRequested(1)
        Chevron { pointsRight: true }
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
