import QtQuick
import Vlc2.Ui

// Not in Figma (D-018): a new name for a playlist, in the style of the
// "new playlist" dialog (6259:14954) and with its title field.
DialogFrame {
    id: root

    property string name

    signal accepted(string name)

    function focusName() {
        nameField.forceActiveFocus()
        nameField.text = root.name
    }

    implicitWidth: 581
    implicitHeight: 262
    title: qsTr("Rename Playlist")

    UiText {
        x: 20
        y: 22
        lineHeight: 28
        text: qsTr("Playlist Name")
        color: Theme.fg2
        font.pixelSize: 16
    }

    InputField {
        id: nameField

        x: 20
        y: 62
        width: root.width - 40
        onAccepted: saveButton.clicked()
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
        enabled: nameField.text.trim() !== ""
        text: qsTr("Save")
        onClicked: root.accepted(nameField.text.trim())
    }
}
