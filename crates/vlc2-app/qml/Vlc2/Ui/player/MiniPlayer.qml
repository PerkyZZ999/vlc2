pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Vlc2.Ui

// Figma `Miniplayer` (970:3091): what is playing, shown in a corner of the
// library. Variants Default and Variant3 (hover: transport controls over the
// dimmed picture and a handle on the seek bar), and Variant2/4 with the queue
// on top. The video item is the child.
Item {
    id: root

    default property alias video: pictureBox.data
    // Where the video item goes while the mini-player shows it.
    readonly property Item videoSlot: pictureBox
    property string title
    property string folder
    property string artist
    property real progress: 0
    // Fraction of the bar per arrow key. The library sets this from the short skip.
    property real seekStep: 0.05
    property bool playing: false
    property bool queueOpen: false
    property alias queue: queue
    // Tallest the panel may get; the queue list shrinks to fit.
    property real maxHeight: 690
    // The panel grows upwards by this much when the queue opens.
    readonly property real queueHeight: queueOpen ? Math.max(180, Math.min(351, maxHeight - 339)) : 0
    readonly property bool hovered: hover.hovered

    signal closeRequested()
    signal expandRequested()
    signal previousRequested()
    signal nextRequested()
    signal playPauseRequested()
    signal seekRequested(real fraction)
    signal queueRequested()
    // The picture was dragged sideways and let go (the screen snaps it to a corner).
    signal dropped()

    implicitWidth: 391
    implicitHeight: 339 + queueHeight

    RectangularShadow {
        anchors.fill: parent
        radius: 14
        blur: 11.8
        color: Theme.miniPlayerShadow
    }
    RoundRect {
        anchors.fill: parent
        radius: 14
        color: Theme.bgA3
    }

    QueueList {
        id: queue

        width: root.width
        height: root.queueHeight - 12
        visible: root.queueOpen
    }

    Item {
        id: pictureBox

        x: 8
        y: 8 + root.queueHeight
        width: root.width - 16
        height: width * 9 / 16
    }

    Rectangle {
        x: pictureBox.x
        y: pictureBox.y
        width: pictureBox.width
        height: pictureBox.height
        visible: root.hovered
        color: Theme.miniPlayerShade
    }

    // The picture's 6 px corners and its 2 px inner border, drawn over the video.
    Shape {
        x: pictureBox.x
        y: pictureBox.y
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            strokeWidth: -1
            fillColor: Theme.bgA3
            fillRule: ShapePath.OddEvenFill

            PathRectangle { width: pictureBox.width; height: pictureBox.height }
            PathRectangle { width: pictureBox.width; height: pictureBox.height; radius: 6 }
        }
    }
    RoundRect {
        x: pictureBox.x
        y: pictureBox.y
        width: pictureBox.width
        height: pictureBox.height
        radius: 6
        color: "transparent"
        borderWidth: 2
        borderColor: Theme.bgB2
    }

    component Control: Item {
        id: control

        required property string iconName
        property real size: 24
        property string name

        signal clicked()

        width: size
        height: size
        visible: root.hovered

        Icon {
            anchors.fill: parent
            name: control.iconName
            color: Theme.fg1
            scale: controlTap.pressed ? Theme.pressScale : controlHover.hovered ? 1.08 : 1

            Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        }
        HoverHandler { id: controlHover }
        TapHandler {
            id: controlTap

            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: control.clicked()
        }
        HoverTip { text: control.name; suppressed: controlTap.pressed }
        Accessible.role: Accessible.Button
        Accessible.name: control.name
    }

    Item {
        x: pictureBox.x
        y: pictureBox.y
        width: pictureBox.width
        height: pictureBox.height

        TapHandler {
            gesturePolicy: TapHandler.ReleaseWithinBounds
            onDoubleTapped: root.expandRequested()
        }
        DragHandler {
            target: root
            yAxis.enabled: false
            onActiveChanged: if (!active) root.dropped()
        }
    }

    Control { x: 24; y: pictureBox.y + 16; iconName: "close"; name: qsTr("Stop"); onClicked: root.closeRequested() }
    Control { x: root.width - 49; y: pictureBox.y + 16; iconName: "open"; name: qsTr("Open the player"); onClicked: root.expandRequested() }
    Control {
        x: pictureBox.x + (pictureBox.width - width) / 2 - 77.215
        y: pictureBox.y + (pictureBox.height - height) / 2
        size: 42.857
        iconName: "previous"
        name: qsTr("Previous")
        onClicked: root.previousRequested()
    }
    Control {
        x: pictureBox.x + (pictureBox.width - width) / 2
        y: pictureBox.y + (pictureBox.height - height) / 2
        size: 42.857
        iconName: root.playing ? "pause" : "play"
        name: root.playing ? qsTr("Pause") : qsTr("Play")
        onClicked: root.playPauseRequested()
    }
    Control {
        x: pictureBox.x + (pictureBox.width - width) / 2 + 72.785
        y: pictureBox.y + (pictureBox.height - height) / 2
        size: 42.857
        iconName: "next"
        name: qsTr("Next")
        onClicked: root.nextRequested()
    }

    SeekBar {
        x: 8
        y: pictureBox.y + pictureBox.height + 4
        width: root.width - 16
        height: 16
        value: root.progress
        handleVisible: root.hovered
        step: root.seekStep
        onSeekRequested: fraction => root.seekRequested(fraction)
    }

    UiText {
        x: 16
        y: root.height - 77
        width: Math.min(implicitWidth, root.width - 32)
        text: root.title
        color: Theme.fgA1
        elide: Text.ElideRight
        font.pixelSize: 16
    }

    Row {
        x: 16
        y: root.height - 40
        spacing: 20

        component Tag: Row {
            property alias iconName: icon.name
            property alias text: label.text

            spacing: 8
            visible: text !== ""

            Icon { id: icon; name: "" }
            UiText {
                id: label

                y: 2.5
                width: Math.min(implicitWidth, 110)
                color: Theme.fgA1
                elide: Text.ElideRight
                font.pixelSize: 16
            }
        }

        Tag { iconName: "folder"; text: root.folder }
        Tag { iconName: "artist"; text: root.artist }
    }

    IconButton {
        x: root.width - 46
        y: root.height - 44
        iconName: root.queueOpen ? "lists-active" : "lists"
        Accessible.name: qsTr("Queue")
        onClicked: root.queueRequested()
    }

    HoverHandler { id: hover }
}
