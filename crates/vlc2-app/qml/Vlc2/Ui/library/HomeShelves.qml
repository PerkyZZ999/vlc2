pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Home view of the library (Figma screen 6261:15078): one shelf of cards per
// heading. Entries are `{ kind, path, title, subtitle?, thumbnail?, progress }`.
Flickable {
    id: root

    property var watching: []
    property var listening: []
    property list<var> favorites: []
    property var folders: []

    signal activated(var entry)
    signal shelfRequested(string shelf)

    contentHeight: shelves.height + 20
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    component Shelf: Item {
        id: shelf

        property string heading
        property string name
        property var entries: []
        property real cardWidth: 200
        property real pictureHeight: 200
        property real cardHeight: 268
        property bool resuming: false

        width: root.width
        height: 20 + 24 + 20 + cardHeight + 40
        visible: entries.length > 0

        UiText {
            id: headingText

            y: 20
            lineHeight: 24
            text: shelf.heading
            color: headingHover.hovered ? Theme.lift(Theme.fgA1) : Theme.fgA1
            font.pixelSize: 20

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            HoverHandler { id: headingHover }
            TapHandler { onTapped: root.shelfRequested(shelf.name) }
            KeyTarget { radius: 4; onActivated: root.shelfRequested(shelf.name) }
            Accessible.role: Accessible.Button
            Accessible.name: shelf.heading
        }
        Icon {
            x: headingText.width + (headingHover.hovered ? 9 : 5)
            y: 20
            name: "chevron-right"
            color: headingText.color

            Behavior on x { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        }

        Row {
            y: 64
            spacing: 20

            Repeater {
                model: shelf.entries

                MediaCard {
                    required property var modelData

                    width: shelf.cardWidth
                    pictureHeight: shelf.pictureHeight
                    title: modelData.title
                    subtitle: modelData.subtitle ?? ""
                    kind: modelData.kind
                    thumbnail: modelData.thumbnail ?? ""
                    progress: modelData.progress
                    resuming: shelf.resuming
                    onActivated: root.activated(modelData)
                }
            }
        }
    }

    Column {
        id: shelves

        spacing: 17

        Shelf {
            heading: qsTr("Continue Watching")
            name: "watching"
            entries: root.watching
            cardWidth: 316
            pictureHeight: 177.75
            cardHeight: 216.75
            resuming: true
        }
        Shelf {
            heading: qsTr("Listen Again")
            name: "listening"
            entries: root.listening
        }
        // Not in Figma; approved by the maintainer (D-048): the Listen Again shelf layout.
        Shelf {
            heading: qsTr("Favorites")
            name: "favorites"
            entries: root.favorites
        }
        Shelf {
            heading: qsTr("Frequently Visited Folders")
            name: "folders"
            entries: root.folders
            cardHeight: 239
        }
    }
}
