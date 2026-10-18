import QtQuick
import Vlc2.Ui

// Backing of a clickable row, tab or chip: `rest` (none by default) turning to
// `hover` while hovered and `pressBack` while pressed (D-030).
RoundRect {
    property bool hovered
    property bool pressed
    property color rest: Qt.alpha(hover, 0)
    property color hover: Theme.hoverBack

    anchors.fill: parent
    color: pressed ? Theme.pressBack : hovered ? hover : rest

    Behavior on color { ColorAnimation { duration: Theme.motionFast } }
}
