pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import Vlc2.Ui

// Figma dialog "Add Subtitles to Playlist/Folder" (1911:7545, 1919:8707,
// 1919:9278), also for audio tracks in the same form. "To This Folder" pairs
// each video with the file that matches its name; "To This File" lists the
// matching files to tick.
Item {
    id: root

    // "subtitle" or "audio"
    property string kind: "subtitle"
    // "folder", "file" or "playlist"
    property string target: "folder"
    // "computer" or "opensubtitles"
    property string origin: "computer"
    // Where the files are looked for, as shown ("Videos / Shows / S01").
    property string location
    // [{ title, fileTitle }], for the folder
    property var pairs: []
    // [{ title, attached }], for the file
    property var candidates: []
    property string query
    property string language: qsTr("English")

    signal closeRequested()
    signal moveRequested()
    signal targetRequested(Item pill)
    signal originRequested(Item pill)
    signal browseRequested()
    signal toggled(int index)
    signal saved()

    implicitWidth: 1048
    implicitHeight: 800

    RoundRect {
        anchors.fill: parent
        radius: 14
        color: Theme.overlay(Theme.bgB1Transparent)
    }

    component Pill: RoundRect {
        id: pill

        property string text
        property string iconName
        property bool choice: false

        signal clicked()

        y: 53
        width: 200
        height: 34
        radius: 6
        color: Theme.bgA5

        Icon { x: 8; y: 5; visible: pill.iconName !== ""; name: pill.iconName }
        UiText {
            x: pill.iconName !== "" ? 42 : 12
            y: 8.5
            width: Math.min(implicitWidth, pill.width - x - (pill.choice ? 36 : 12))
            text: pill.text
            color: Theme.fgA1
            elide: Text.ElideLeft
            font.pixelSize: 14
        }
        Icon { x: pill.width - 32; y: 5; visible: pill.choice; name: "chevron-down" }
        TapHandler { onTapped: pill.clicked() }
        KeyTarget { onActivated: pill.clicked() }
        Accessible.role: Accessible.Button
        Accessible.name: pill.text
    }

    RoundRect {
        width: root.width
        height: 96
        topRadius: 14
        bottomRadius: 0
        color: Theme.bgB2

        DragHandler {
            target: null
            onActiveChanged: if (active) root.moveRequested()
        }

        UiText {
            x: 19
            y: 16.5
            text: root.kind === "audio" ? qsTr("Add Audio Tracks") : qsTr("Add Subtitles")
            color: Theme.fgA2
            font.pixelSize: 14
        }
        IconButton {
            x: root.width - 41
            y: 9
            width: 32
            height: 32
            iconName: "close"
            Accessible.name: qsTr("Close")
            onClicked: root.closeRequested()
        }

        Pill {
            id: targetPill

            x: 9
            choice: true
            text: root.target === "playlist" ? qsTr("To This Playlist") : root.target === "folder" ? qsTr("To This Folder") : qsTr("To This File")
            onClicked: root.targetRequested(targetPill)
        }
        Pill {
            id: originPill

            x: 219
            choice: true
            text: root.origin === "computer" ? qsTr("From Computer") : qsTr("From OpenSubtitles")
            onClicked: root.originRequested(originPill)
        }
        Pill {
            x: 429
            width: root.width - 438
            visible: root.origin === "computer"
            iconName: "folder"
            text: root.location
            onClicked: root.browseRequested()
        }
        Pill {
            x: 429
            width: root.width - 648
            visible: root.origin !== "computer"
            iconName: "search"
            text: root.query
        }
        Pill {
            x: root.width - 209
            visible: root.origin !== "computer"
            choice: true
            text: root.language
        }
    }

    Flickable {
        y: 96
        width: root.width
        height: root.height - 168
        contentHeight: Math.max(root.pairs.length, root.candidates.length) * 40 + 44
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Repeater {
            model: root.target === "file" ? [] : root.pairs

            Item {
                id: pair

                required property var modelData
                required property int index

                y: 22 + index * 40
                width: root.width
                height: 36

                Icon { x: 30; y: 8; name: "video"; color: Theme.fgA3 }
                UiText {
                    id: videoName

                    x: 68
                    y: 11.5
                    width: Math.min(implicitWidth, 400)
                    text: pair.modelData.title
                    color: Theme.fgA1
                    elide: Text.ElideRight
                    font.pixelSize: 14
                }
                // Dashed link to the matching file: 8 px on, 8 px off.
                Shape {
                    visible: pair.modelData.fileTitle !== ""
                    preferredRendererType: Shape.CurveRenderer

                    // Figma's 1 px line lies on a pixel boundary: two rows at half strength.
                    // It fits a whole number of dashes of about 16 px into the line, starting
                    // and ending on half a dash; a dash takes 55 % of its period (measured).
                    ShapePath {
                        id: link

                        readonly property real length: 519 - startX
                        readonly property real period: length / Math.max(1, Math.round(length / 16))

                        strokeWidth: 2
                        strokeColor: Qt.alpha(Theme.dividerBright, 0.5)
                        strokeStyle: ShapePath.DashLine
                        dashPattern: [0.553 * period / 2, 0.447 * period / 2]
                        dashOffset: 0.553 * period / 4
                        capStyle: ShapePath.FlatCap
                        fillColor: "transparent"
                        startX: videoName.x + videoName.width + 14
                        startY: 20

                        PathLine { x: 519; y: 20 }
                    }
                }
                Icon { x: 547; y: 6; visible: pair.modelData.fileTitle !== ""; name: root.kind; color: Theme.fgA3 }
                UiText {
                    x: 585
                    y: 9.5
                    width: Math.min(implicitWidth, root.width - x - 28)
                    text: pair.modelData.fileTitle
                    color: Theme.fgA1
                    elide: Text.ElideRight
                    font.pixelSize: 14
                }
            }
        }

        Repeater {
            model: root.target === "file" ? root.candidates : []

            RoundRect {
                id: candidate

                required property var modelData
                required property int index

                x: 20
                y: 22 + index * 40
                width: root.width - 40
                height: 36
                radius: 6
                color: modelData.attached ? Theme.bgB2 : candidateHover.hovered ? Theme.bgA4 : "transparent"

                Icon { x: 8; y: 6; name: root.kind; color: Theme.fgA3 }
                UiText {
                    x: 46
                    y: 9.5
                    width: Math.min(implicitWidth, parent.width - 100)
                    text: candidate.modelData.title
                    color: Theme.fgA1
                    elide: Text.ElideRight
                    font.pixelSize: 14
                }
                Icon { x: parent.width - 32; y: 6; visible: candidate.modelData.attached; name: "check-active" }
                HoverHandler { id: candidateHover }
                TapHandler { onTapped: root.toggled(candidate.index) }
                KeyTarget { walking: true; onActivated: root.toggled(candidate.index) }
                Accessible.role: Accessible.CheckBox
                Accessible.name: candidate.modelData.title
                Accessible.checked: candidate.modelData.attached
            }
        }
    }

    TextButton {
        x: 20
        y: root.height - 52
        text: qsTr("Cancel")
        onClicked: root.closeRequested()
    }
    TextButton {
        x: root.width - 120
        y: root.height - 52
        primary: true
        text: qsTr("Save")
        onClicked: root.saved()
    }
}
