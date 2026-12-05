pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Dialogs
import QtQuick.Shapes
import Vlc2.Ui

// Figma dialog "new playlist" (6259:14954): a title and the files to put in
// the playlist. `accepted` carries the name and the chosen files.
DialogFrame {
    id: root

    // Paths or URLs, in the order they were added.
    property list<string> files
    // Picture for the playlist, a file URL, or empty.
    property string thumbnail: ""

    signal accepted(string name, var files)
    signal filesRequested()

    function focusName() {
        nameField.forceActiveFocus()
    }

    function add(urls) {
        const next = files.slice()
        for (const url of urls) {
            const path = decodeURIComponent(url.toString().replace(/^file:\/\//, ""))
            if (path !== "" && !next.includes(path))
                next.push(path)
        }
        files = next
    }

    component Heading: UiText {
        x: 20
        lineHeight: 28
        color: Theme.fg2
        font.pixelSize: 16
    }
    component Hint: UiText {
        x: 20
        lineHeight: 25
        color: Theme.fgA3
        font.pixelSize: 14
    }
    component Well: RoundRect {
        radius: 6
        color: Theme.bgB2
        borderWidth: 2
        borderColor: Theme.bgA4
    }
    component AddMark: RoundRect {
        height: 30
        radius: 5
        color: Theme.markBack

        Icon {
            x: (parent.width - width) / 2
            y: 3
            name: "add"
        }
    }

    implicitWidth: 713
    implicitHeight: 589
    title: qsTr("New Playlist")

    Heading { y: 22; text: qsTr("Playlist Details") }
    Hint { y: 55; text: qsTr("The playlist will be saved and displayed with this title and thumbnail.") }

    InputField {
        id: nameField

        x: 20
        y: 102
        width: 541
        placeholder: qsTr("e.g., Favorite Videos")
        onAccepted: saveButton.clicked()
    }

    Well {
        x: root.width - 132
        y: 29
        width: 112
        height: 112

        Image {
            anchors.fill: parent
            anchors.margins: 2
            visible: root.thumbnail !== ""
            source: root.thumbnail
            fillMode: Image.PreserveAspectCrop
        }
        AddMark { x: 41; y: 41; width: 30; visible: root.thumbnail === "" }
        TapHandler { onTapped: thumbnailDialog.open() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Playlist thumbnail")
    }
    FileDialog {
        id: thumbnailDialog

        title: qsTr("Playlist thumbnail")
        nameFilters: [qsTr("Pictures (*.png *.jpg *.jpeg *.webp)")]
        onAccepted: root.thumbnail = selectedFile
    }

    Heading { y: 181; text: qsTr("Select Files") }
    Hint { y: 214; text: qsTr("These files will be added to the playlist.") }

    Well {
        id: box

        x: 20
        y: 259
        width: root.width - 40
        height: 186
        borderWidth: 0

        // Figma: a dashed 2 px inside stroke, 4 on, 4 off.
        Shape {
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                strokeWidth: 2
                strokeColor: drop.containsDrag ? Theme.accentDim : Theme.wellBorder
                strokeStyle: ShapePath.DashLine
                dashPattern: [2, 2]
                fillColor: "transparent"

                PathRectangle { x: 1; y: 1; width: box.width - 2; height: box.height - 2; radius: 5 }
            }
        }

        // The box pads 12 px on the left and 18 px on the right.
        UiText {
            x: (parent.width - width) / 2 - 3
            y: 59.5
            visible: root.files.length === 0
            text: qsTr("Drag files into the box or click here to select files.")
            color: Theme.fgA4
            font.pixelSize: 14
        }
        AddMark {
            x: (parent.width - width) / 2 - 3
            y: 96.5
            width: 84
            visible: root.files.length === 0
        }

        ListView {
            x: 12
            y: 10
            width: parent.width - 24
            height: parent.height - 20
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: root.files

            delegate: UiText {
                required property string modelData

                width: Math.min(implicitWidth, ListView.view.width)
                lineHeight: 25
                text: modelData.substring(modelData.lastIndexOf("/") + 1)
                color: Theme.fgA1
                elide: Text.ElideRight
                font.pixelSize: 14
            }
        }

        TapHandler { onTapped: root.filesRequested() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Select files")
        DropArea {
            id: drop

            anchors.fill: parent
            keys: ["text/uri-list"]
            onDropped: drop => root.add(drop.urls)
        }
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
        onClicked: root.accepted(nameField.text.trim(), root.files)
    }
}
