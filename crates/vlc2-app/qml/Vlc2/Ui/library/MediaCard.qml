import QtQuick
import QtQuick.Effects
import Vlc2.Ui

// Grid card of the folder browser (Figma screen 970:2703, "Frame 43"):
// 16:9 thumbnail with rounded corners, watch progress along its bottom edge and
// the file name underneath, dimmed once the file has been started.
Item {
    id: root

    property string title
    // "folder", "video" or "audio"
    property string kind: "video"
    property url thumbnail
    // Watched share, 0..1; 0 = not started.
    property real progress: 0

    signal activated()

    implicitWidth: 316
    implicitHeight: 216.75

    // The thumbnail is composed in a 4x texture with a 1 px transparent margin:
    // cards sit on fractional pixels (16:9 heights), and the margin lets the
    // texture filter anti-alias the edges the way Figma does.
    Item {
        id: picture

        width: root.width + 2
        height: root.width * 177.75 / 316 + 2
        visible: false
        layer.enabled: true
        layer.smooth: true
        layer.mipmap: true
        layer.textureSize: Qt.size(width * 4, height * 4)

        Item {
            x: 1
            y: 1
            width: parent.width - 2
            height: parent.height - 2
            clip: true

            Rectangle {
                anchors.fill: parent
                color: Theme.thumbnailBack
            }
            Image {
                anchors.fill: parent
                fillMode: Image.PreserveAspectCrop
                mipmap: true
                source: root.thumbnail
            }
            Rectangle {
                anchors.fill: parent
                color: Theme.thumbnailShade
            }
            Rectangle {
                y: 174
                width: root.progress * parent.width
                height: 4
                color: Theme.accentMain
            }
        }
    }

    Item {
        id: mask

        width: picture.width
        height: picture.height
        visible: false
        layer.enabled: true
        layer.smooth: true
        layer.mipmap: true
        layer.textureSize: Qt.size(width * 4, height * 4)

        RoundRect {
            x: 1
            y: 1
            width: parent.width - 2
            height: parent.height - 2
            radius: 12
            color: "black"
        }
    }

    MultiEffect {
        x: -1
        y: -1
        width: picture.width
        height: picture.height
        source: picture
        autoPaddingEnabled: false
        maskEnabled: true
        maskSource: mask
    }

    // Until thumbnails exist (W-044), an icon tells folders, videos and music apart.
    Icon {
        x: (root.width - width) / 2
        y: (root.width * 177.75 / 316 - height) / 2
        width: 48
        height: 48
        visible: root.thumbnail.toString() === ""
        name: root.kind === "folder" ? "folder" : root.kind === "audio" ? "songs" : "video"
        color: Theme.fgA3
    }

    UiText {
        y: 197.75
        width: Math.min(implicitWidth, root.width)
        text: root.title
        color: root.progress > 0 ? Theme.fgA3 : Theme.fgA1
        elide: Text.ElideRight
        font.pixelSize: 16
    }

    TapHandler { onDoubleTapped: root.activated() }
    Keys.onReturnPressed: root.activated()
    Accessible.role: Accessible.ListItem
    Accessible.name: root.title
}
