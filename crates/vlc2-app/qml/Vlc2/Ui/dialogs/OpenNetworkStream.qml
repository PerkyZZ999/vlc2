import QtQuick
import Vlc2.Ui

// Figma dialog "Open network stream" (6216:13614). `accepted` carries the
// entered URLs, one per line, and the optional playlist name.
DialogFrame {
    id: root

    readonly property list<string> urls: urlField.text.split(/\s+/).filter(url => url !== "")

    signal accepted(var urls, string playlistName)

    function focusUrl() {
        urlField.forceActiveFocus()
    }

    implicitWidth: 1048
    implicitHeight: 631
    title: qsTr("Open Network Stream")

    UiText {
        x: 20
        y: 22
        lineHeight: 28
        text: qsTr("Network URL")
        color: Theme.fg2
        font.pixelSize: 16
    }

    UiText {
        x: 20
        y: 55
        lineHeight: 25
        text: qsTr("You can enter multiple links to load.")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    InputField {
        id: urlField

        x: 20
        y: 100
        width: root.width - 40
        height: 194
        multiline: true
        placeholder: qsTr("e.g., https://www.example.com/stream.avi")
    }

    RoundRect {
        x: 20
        y: 313.5
        width: root.width - 40
        height: 1
        color: Theme.dividerDim
    }

    UiText {
        id: nameLabel

        x: 20
        y: 334
        lineHeight: 28
        text: qsTr("Playlist Name")
        color: Theme.fg2
        font.pixelSize: 16
    }

    UiText {
        x: nameLabel.x + nameLabel.width + 5
        y: 334
        lineHeight: 28
        text: qsTr("(optional)")
        color: Theme.fgA3
        font.pixelSize: 16
    }

    UiText {
        x: 20
        y: 367
        lineHeight: 25
        text: qsTr("The playlist will be saved and displayed with this title.")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    InputField {
        id: nameField

        x: 20
        y: 414
        width: root.width - 40
        placeholder: qsTr("e.g., Favorite TV Channels")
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
        enabled: root.urls.length > 0
        text: qsTr("Save")
        onClicked: root.accepted(root.urls, nameField.text.trim())
    }
}
