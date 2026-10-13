import QtQuick
import QtQuick.Shapes
import Vlc2.Ui

// Figma screen "Player" (247:445): video inside a rounded frame between the
// title bar and the control bar. `video` is the item shown in the frame.
Item {
    id: root

    property alias topBar: topBar
    property alias controls: controls
    default property alias video: videoArea.data

    implicitWidth: 1920
    implicitHeight: 1080

    Item {
        id: videoArea

        x: 10
        y: topBar.height + 1
        width: root.width - 20
        height: root.height - topBar.height - 1 - controls.height
    }

    // "Frame 312": everything around the video, with 9 px inner corners.
    Shape {
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            strokeWidth: -1
            fillColor: Theme.bgA3
            fillRule: ShapePath.OddEvenFill

            PathRectangle { width: root.width; height: root.height }
            PathRectangle {
                x: videoArea.x
                y: videoArea.y
                width: videoArea.width
                height: videoArea.height
                radius: 9
            }
        }
    }

    TopBar {
        id: topBar

        width: root.width
    }

    ControlBar {
        id: controls

        y: root.height - height
        width: root.width
    }
}
