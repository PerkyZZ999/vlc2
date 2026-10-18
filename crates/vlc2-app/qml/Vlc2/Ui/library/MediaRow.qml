import QtQuick
import QtQuick.Effects
import Vlc2.Ui
import "OpenGuard.js" as OpenGuard

// Row of the library's list view (Figma `media` 2404:9167 in screen 970:3792):
// a small picture and the name; started files are dimmed with their progress
// under the picture, the playing one is in the accent colour.
Item {
    id: root

    property string title
    // "folder", "playlist", "video" or "audio"
    property string kind: "video"
    // A playlist of network streams.
    property bool streams: false
    property url thumbnail
    // Watched share, 0..1; 0 = not started.
    property real progress: 0
    property bool playing: false
    readonly property bool hovered: hover.hovered
    readonly property bool folder: kind === "folder" || kind === "playlist"

    signal activated()
    // `position` is in this item's coordinates.
    signal menuRequested(point position)

    implicitWidth: 406
    implicitHeight: 32

    Item {
        id: picture

        width: 32
        height: 32
        visible: false
        layer.enabled: true
        layer.smooth: true
        layer.mipmap: true
        layer.textureSize: Qt.size(width * 4, height * 4)

        Rectangle {
            anchors.fill: parent
            color: Theme.rowThumbnailBack
        }
        Image {
            anchors.fill: parent
            fillMode: Image.PreserveAspectCrop
            mipmap: true
            source: root.thumbnail
        }
        Rectangle {
            anchors.fill: parent
            visible: root.playing
            color: Theme.playingShade
        }
        Rectangle {
            anchors.fill: parent
            visible: root.playing
            color: Theme.playingTint
        }
        Rectangle {
            y: 29
            width: root.kind === "video" ? root.progress * parent.width : 0
            height: 3
            color: Theme.accentMain
        }
    }

    Item {
        id: mask

        width: 32
        height: 32
        visible: false
        layer.enabled: true
        layer.smooth: true
        layer.textureSize: Qt.size(width * 4, height * 4)

        RoundRect {
            anchors.fill: parent
            radius: 2
            color: "black"
        }
    }

    MultiEffect {
        width: 32
        height: 32
        source: picture
        autoPaddingEnabled: false
        maskEnabled: true
        maskSource: mask
    }

    Icon {
        x: 4
        y: 4
        visible: root.playing || root.thumbnail.toString() === ""
        name: root.playing ? "playback" : root.streams ? "streaming" : root.kind === "folder" || root.kind === "playlist" ? root.kind : root.kind === "audio" ? "songs" : "video"
        color: root.playing ? Theme.accentMain : Theme.fgA3
    }

    UiText {
        x: 42
        y: 7.5
        width: Math.min(implicitWidth, root.width - x - (root.hovered ? 34 : 0))
        text: root.title
        color: root.playing ? Theme.accentMain : root.hovered ? Theme.fg2 : root.progress > 0 && root.kind === "video" ? Theme.fgA3 : Theme.fgA1
        elide: Text.ElideRight
        font.pixelSize: 14
    }

    IconButton {
        x: root.width - 27
        width: 30
        visible: root.hovered
        iconName: "more"
        Accessible.name: qsTr("More")
        onClicked: root.menuRequested(Qt.point(x, y + height))
    }

    HoverHandler { id: hover }
    // Folders and playlists open on one click; files play on a double click.
    TapHandler {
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
