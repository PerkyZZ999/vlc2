pragma ComponentBehavior: Bound
import QtQuick

// Invisible resize grips around a frameless window.
Item {
    id: root

    property int thickness: 5

    anchors.fill: parent
    visible: Window.visibility === Window.Windowed

    Repeater {
        model: [
            Qt.TopEdge, Qt.BottomEdge, Qt.LeftEdge, Qt.RightEdge,
            Qt.TopEdge | Qt.LeftEdge, Qt.TopEdge | Qt.RightEdge, Qt.BottomEdge | Qt.LeftEdge, Qt.BottomEdge | Qt.RightEdge,
        ]

        MouseArea {
            required property int modelData
            readonly property bool horizontal: modelData & (Qt.LeftEdge | Qt.RightEdge)
            readonly property bool vertical: modelData & (Qt.TopEdge | Qt.BottomEdge)
            readonly property int grip: horizontal && vertical ? root.thickness * 2 : root.thickness

            x: modelData & Qt.RightEdge ? root.width - width : 0
            y: modelData & Qt.BottomEdge ? root.height - height : 0
            width: horizontal ? grip : root.width
            height: vertical ? grip : root.height
            cursorShape: !horizontal ? Qt.SizeVerCursor : !vertical ? Qt.SizeHorCursor
                : (modelData & Qt.TopEdge) === (modelData & Qt.LeftEdge ? Qt.TopEdge : 0) ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor
            onPressed: root.Window.window.startSystemResize(modelData)
        }
    }
}
