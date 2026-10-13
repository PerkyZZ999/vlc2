import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Vlc2.Ui

// Figma `Miniplayer` (970:3091): what is playing, shown in a corner of the
// library. Variants Default and Variant3 (hover: transport controls over the
// dimmed picture and a handle on the seek bar). The video item is the child.
Item {
    id: root

    default property alias video: picture.data
    // Where the video item goes while the mini-player shows it.
    readonly property Item videoSlot: picture
    property string title
    property string folder
    property string artist
    property real progress: 0
    property bool playing: false
    property bool queueOpen: false
    readonly property bool hovered: hover.hovered

    signal closeRequested()
    signal expandRequested()
    signal previousRequested()
    signal nextRequested()
    signal playPauseRequested()
    signal seekRequested(real fraction)
    signal queueRequested()

    implicitWidth: 391
    implicitHeight: 339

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

    Item {
        id: picture

        x: 8
        y: 8
        width: root.width - 16
        height: width * 9 / 16
    }

    Rectangle {
        x: picture.x
        y: picture.y
        width: picture.width
        height: picture.height
        visible: root.hovered
        color: Theme.miniPlayerShade
    }

    // The picture's 6 px corners and its 2 px inner border, drawn over the video.
    Shape {
        x: picture.x
        y: picture.y
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            strokeWidth: -1
            fillColor: Theme.bgA3
            fillRule: ShapePath.OddEvenFill

            PathRectangle { width: picture.width; height: picture.height }
            PathRectangle { width: picture.width; height: picture.height; radius: 6 }
        }
    }
    RoundRect {
        x: picture.x
        y: picture.y
        width: picture.width
        height: picture.height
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
        }
        TapHandler {
            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: control.clicked()
        }
        Accessible.role: Accessible.Button
        Accessible.name: control.name
    }

    TapHandler {
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onDoubleTapped: root.expandRequested()
    }

    Control { x: 24; y: 24; iconName: "close"; name: qsTr("Stop"); onClicked: root.closeRequested() }
    Control { x: root.width - 49; y: 24; iconName: "open"; name: qsTr("Open the player"); onClicked: root.expandRequested() }
    Control {
        x: picture.x + (picture.width - width) / 2 - 77.215
        y: picture.y + (picture.height - height) / 2
        size: 42.857
        iconName: "previous"
        name: qsTr("Previous")
        onClicked: root.previousRequested()
    }
    Control {
        x: picture.x + (picture.width - width) / 2
        y: picture.y + (picture.height - height) / 2
        size: 42.857
        iconName: root.playing ? "pause" : "play"
        name: root.playing ? qsTr("Pause") : qsTr("Play")
        onClicked: root.playPauseRequested()
    }
    Control {
        x: picture.x + (picture.width - width) / 2 + 72.785
        y: picture.y + (picture.height - height) / 2
        size: 42.857
        iconName: "next"
        name: qsTr("Next")
        onClicked: root.nextRequested()
    }

    SeekBar {
        x: 8
        y: picture.y + picture.height + 4
        width: root.width - 16
        height: 16
        value: root.progress
        handleVisible: root.hovered
        onSeekRequested: fraction => root.seekRequested(fraction)
    }

    UiText {
        x: 16
        y: 262
        width: Math.min(implicitWidth, root.width - 32)
        text: root.title
        color: Theme.fgA1
        elide: Text.ElideRight
        font.pixelSize: 16
    }

    Row {
        x: 16
        y: 299
        spacing: 20

        component Tag: Row {
            property alias iconName: icon.name
            property alias text: label.text

            spacing: 8
            visible: text !== ""

            Icon { id: icon }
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
        y: 295
        iconName: root.queueOpen ? "lists-active" : "lists"
        Accessible.name: qsTr("Queue")
        onClicked: root.queueRequested()
    }

    HoverHandler { id: hover }
}
