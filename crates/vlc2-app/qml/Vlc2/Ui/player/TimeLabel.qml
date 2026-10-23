pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "Clock.js" as Clock

// Figma components "Current Time" (1904:7238) and "Duration" (1905:7312):
// hh:mm:ss in a 76x28 pill. `textY` differs between the two in Figma (5.5 / 5).
// "Current Time" darkens on hover and turns into an input when clicked.
Item {
    id: root

    property real seconds: 0
    property real textY: 5.5
    property string prefix
    // "*" while the subtitle timeline shows only part of the file (D-059).
    property string suffix
    property bool hoverable: false
    property bool editing: false

    signal clicked()
    signal edited(real seconds)

    // "1:02:03", "2:03" or "123" -> seconds; NaN if it is not a time.
    function parse(text) {
        const parts = text.trim().split(":").map(Number)
        if (parts.length > 3 || parts.some(n => !Number.isFinite(n) || n < 0))
            return NaN
        return parts.reduce((total, n) => total * 60 + n, 0)
    }

    function edit() {
        input.text = Clock.format(seconds)
        editing = true
        input.selectAll()
        input.forceActiveFocus()
    }

    implicitWidth: 76
    implicitHeight: 28

    RoundRect {
        anchors.fill: parent
        radius: 6
        color: Theme.bgB2
        visible: root.editing || (root.hoverable && hover.hovered)
    }

    UiText {
        id: label

        x: (root.width - width) / 2
        y: root.textY
        visible: !root.editing
        text: root.prefix + Clock.format(root.seconds) + root.suffix
        color: Theme.fgA2
        font.pixelSize: 15
    }

    TextInput {
        id: input

        x: Math.floor(label.x)
        y: Math.floor(root.textY)
        width: root.width - 2 * x
        visible: root.editing
        color: Theme.fgA2
        selectionColor: Theme.bgAccentBright
        selectedTextColor: Theme.fg1
        font.family: Theme.fontFamily
        font.pixelSize: 15
        inputMethodHints: Qt.ImhTime
        cursorDelegate: Rectangle {
            width: 1
            color: Theme.accentMain
            visible: input.cursorVisible
        }
        onAccepted: {
            const seconds = root.parse(text)
            if (!Number.isNaN(seconds))
                root.edited(seconds)
            root.editing = false
        }
        onActiveFocusChanged: if (!activeFocus) root.editing = false
        Keys.onEscapePressed: root.editing = false
    }

    HoverHandler { id: hover }
    TapHandler { enabled: !root.editing; onTapped: root.clicked() }
    Accessible.role: Accessible.Button
    Accessible.name: root.prefix + Clock.format(root.seconds)
}
