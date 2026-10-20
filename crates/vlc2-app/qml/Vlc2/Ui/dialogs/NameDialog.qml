import QtQuick
import Vlc2.Ui

// Not in Figma: asks for a name (a playlist's new name, D-018; a new
// profile), in the style of the "new playlist" dialog (6259:14954).
DialogFrame {
    id: root

    property string name
    property string heading
    property string note: ""
    property string confirmLabel: qsTr("Save")
    property bool busy: false

    signal accepted(string name)

    function focusName() {
        nameField.forceActiveFocus()
        nameField.text = root.name
    }

    implicitWidth: 581
    implicitHeight: note === "" ? 262 : 318

    UiText {
        x: 20
        y: 22
        lineHeight: 28
        text: root.heading
        color: Theme.fg2
        font.pixelSize: 16
    }

    InputField {
        id: nameField

        enabled: !root.busy
        x: 20
        y: 62
        width: root.width - 40
        onAccepted: saveButton.clicked()
    }

    UiText {
        x: 20
        y: 114
        width: root.width - 40
        visible: root.note !== ""
        wrap: true
        text: root.note
        textFormat: Text.PlainText
        color: Theme.fgA3
        font.pixelSize: 14
    }

    TextButton {
        x: 20
        y: root.height - 50 - 52
        text: qsTr("Cancel")
        onClicked: root.closeRequested()
    }

    TextButton {
        id: saveButton

        x: root.width - 120
        y: root.height - 50 - 52
        primary: true
        enabled: !root.busy && nameField.text.trim() !== ""
        text: root.busy ? qsTr("Adding…") : root.confirmLabel
        onClicked: root.accepted(nameField.text.trim())
    }
}
