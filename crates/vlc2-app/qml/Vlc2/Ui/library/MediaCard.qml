import QtQuick
import QtQuick.Effects
import Vlc2.Ui
import "OpenGuard.js" as OpenGuard

// Library card (Figma screens 970:2703 and 6261:15078): a rounded picture with
// the name underneath. Videos are 16:9 with the watch progress along the bottom
// edge and a dimmed name once started; songs are square with the artist as a
// second line; folders and playlists show an icon instead of a picture.
Item {
    id: root

    property string title
    property string subtitle
    // "folder", "playlist", "video" or "audio"
    property string kind: "video"
    // A playlist of network streams.
    property bool streams: false
    property url thumbnail
    // Watched share, 0..1; 0 = not started.
    property real progress: 0
    property real pictureHeight: width * 177.75 / 316
    // On the Home shelf "Continue Watching" every card is started; Figma keeps their names bright there.
    property bool resuming: false
    readonly property bool folder: kind === "folder" || kind === "playlist" || kind === "artist"

    signal activated()
    // `position` is in this item's coordinates.
    signal menuRequested(point position)

    implicitWidth: 316
    implicitHeight: pictureHeight + 39 + (subtitle !== "" ? 29 : 0)
    scale: tap.pressed ? 0.98 : 1

    Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }

    // The picture is composed in a 4x texture with a 1 px transparent margin:
    // cards sit on fractional pixels (16:9 heights), and the margin lets the
    // texture filter anti-alias the edges the way Figma does.
    Item {
        id: picture

        width: root.width + 2
        height: root.pictureHeight + 2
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
                color: root.folder ? Theme.folderBack : Theme.thumbnailBack
            }
            Image {
                anchors.fill: parent
                fillMode: Image.PreserveAspectCrop
                mipmap: true
                source: root.thumbnail
            }
            // Figma shades video stills by 20 %; covers and folders are left as they are.
            Rectangle {
                anchors.fill: parent
                visible: root.kind === "video"
                color: Theme.thumbnailShade
            }
            Rectangle {
                y: parent.height - 3.75
                width: root.kind === "video" ? root.progress * parent.width : 0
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

    RoundRect {
        width: root.width
        height: root.pictureHeight
        radius: 12
        color: hover.hovered ? Theme.pictureHover : Qt.alpha(Theme.pictureHover, 0)

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
    }

    // Folders, and files whose picture is not ready yet, show an icon.
    Icon {
        x: (root.width - width) / 2
        y: Math.round((root.pictureHeight - height) / 2)
        width: 48
        height: 48
        visible: root.thumbnail.toString() === ""
        name: root.streams ? "streaming" : root.kind === "playlist" ? "playlist" : root.kind === "artist" ? "artist" : root.folder ? "folder" : root.kind === "audio" ? "songs" : "video"
        color: root.folder ? figmaColor : Theme.fgA3
    }

    // Files play on a double click, or on one click here.
    RoundRect {
        x: (root.width - width) / 2
        y: (root.pictureHeight - height) / 2
        width: 44
        height: 44
        radius: 22
        visible: !root.folder && opacity > 0
        opacity: hover.hovered ? 1 : 0
        scale: playTap.pressed ? Theme.pressScale : hover.hovered ? 1 : 0.85
        color: playHover.hovered ? Qt.lighter(Theme.accentButton, 1.12) : Theme.accentButton

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast } }
        Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        Behavior on color { ColorAnimation { duration: Theme.motionFast } }

        Icon {
            x: 11
            y: 10
            name: "play"
            color: Theme.fgB1
        }
        HoverHandler { id: playHover }
        TapHandler {
            id: playTap

            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: root.activated()
        }
        HoverTip { text: qsTr("Play"); suppressed: playTap.pressed }
    }

    UiText {
        readonly property color rest: root.progress > 0 && root.kind === "video" && !root.resuming ? Theme.fgA3 : Theme.fgA1

        y: root.pictureHeight + 20
        width: Math.min(implicitWidth, root.width)
        text: root.title
        color: hover.hovered ? Theme.lift(rest) : rest
        elide: Text.ElideRight
        font.pixelSize: 16

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
    }

    UiText {
        y: root.pictureHeight + 49
        width: Math.min(implicitWidth, root.width)
        visible: root.subtitle !== ""
        text: root.subtitle
        color: Theme.fgA3
        elide: Text.ElideRight
        font.pixelSize: 16
    }

    HoverHandler { id: hover }
    // Folders and playlists open on one click; files play on a double click.
    TapHandler {
        id: tap

        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: if (root.folder && OpenGuard.allows(Qt.styleHints.mouseDoubleClickInterval)) root.activated()
        onDoubleTapped: if (!root.folder) root.activated()
    }
    TapHandler {
        acceptedButtons: Qt.RightButton
        onTapped: point => root.menuRequested(point.position)
    }
    KeyTarget { onActivated: root.activated() }
    Accessible.role: Accessible.ListItem
    Accessible.name: root.title
}
