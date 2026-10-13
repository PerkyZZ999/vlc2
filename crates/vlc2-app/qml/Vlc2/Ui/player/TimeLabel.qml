import QtQuick
import Vlc2.Ui

// Figma components "Current Time" (1904:7238) and "Duration" (1905:7312):
// hh:mm:ss in a 76x28 pill. `textY` differs between the two in Figma (5.5 / 5).
Item {
    id: root

    property real seconds: 0
    property real textY: 5.5

    function format(s) {
        const total = Math.max(0, Math.floor(s))
        const pad = n => String(n).padStart(2, "0")
        return pad(Math.floor(total / 3600)) + ":" + pad(Math.floor(total / 60) % 60) + ":" + pad(total % 60)
    }

    implicitWidth: 76
    implicitHeight: 28

    UiText {
        x: (root.width - width) / 2
        y: root.textY
        text: root.format(root.seconds)
        color: Theme.fgA2
        font.pixelSize: 15
    }
}
