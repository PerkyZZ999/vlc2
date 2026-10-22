import QtQuick
import Vlc2.Ui

// "Show confirmation and error dialogs" (D-037, D-049): a question before an
// action that cannot be undone (Cancel / the action), or an error (OK only).
DialogFrame {
    id: root

    property string message
    // Empty for an error: one OK button.
    property string confirmLabel: ""

    signal accepted()

    implicitWidth: 581
    implicitHeight: 222

    UiText {
        x: 20
        y: 22
        width: root.width - 40
        wrap: true
        lineHeight: 28
        text: root.message
        textFormat: Text.PlainText
        color: Theme.fg2
        font.pixelSize: 16
    }

    TextButton {
        x: 20
        y: root.height - 50 - 52
        visible: root.confirmLabel !== ""
        text: qsTr("Cancel")
        onClicked: root.closeRequested()
    }

    TextButton {
        id: okButton

        x: root.width - 120
        y: root.height - 50 - 52
        primary: true
        text: root.confirmLabel === "" ? qsTr("OK") : root.confirmLabel
        onClicked: root.accepted()
    }
}
