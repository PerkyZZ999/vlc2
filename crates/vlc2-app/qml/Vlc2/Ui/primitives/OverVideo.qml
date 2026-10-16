import QtQuick

// Keeps presses and wheel turns on a panel over the video from reaching the video
// underneath (where the wheel sets the volume). Goes first in the panel, under its content.
Item {
    anchors.fill: parent

    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds }
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.NoButton
        onWheel: event => event.accepted = true
    }
}
