pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Chapters tab of the queue panel (Figma `Controls`, variant chapters
// 6321:14024): number, title and start of each chapter; a click jumps there.
// `chapters` are `{ title, time }`, time in seconds.
ListView {
    id: root

    property var chapters: []
    // Index of the chapter being played; -1 for none.
    property int current: -1

    signal chosen(int index)

    function clock(seconds) {
        const part = value => String(Math.floor(value)).padStart(2, "0")
        return "%1:%2:%3".arg(part(seconds / 3600)).arg(part(seconds / 60 % 60)).arg(part(seconds % 60))
    }

    clip: true
    leftMargin: 20
    rightMargin: 20
    topMargin: 20
    bottomMargin: 20
    spacing: 12
    boundsBehavior: Flickable.StopAtBounds
    model: chapters

    delegate: RoundRect {
        id: row

        required property var modelData
        required property int index
        readonly property bool current: index === root.current

        width: root.width - 40
        height: 32
        radius: 4
        color: rowHover.hovered ? Theme.optionBack : Qt.alpha(Theme.optionBack, 0)

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }

        UiText {
            x: 4
            y: 7.5
            text: row.index + 1
            color: Theme.accentMain
            font.pixelSize: 14
            font.weight: Font.Medium
        }
        UiText {
            x: 48
            y: 7.5
            width: parent.width - 48 - start.width - 12
            text: row.modelData.title || qsTr("Chapter %1").arg(row.index + 1)
            color: row.current ? Theme.fg2 : Theme.fgA1
            elide: Text.ElideRight
            font.pixelSize: 14
        }
        UiText {
            id: start

            x: parent.width - width - 4 // Figma ends the time 4 px inside the row
            y: 7.5
            text: root.clock(row.modelData.time)
            color: Theme.fgA3
            font.pixelSize: 14
        }
        HoverHandler { id: rowHover }
        TapHandler { onTapped: root.chosen(row.index) }
        KeyTarget { radius: 4; walking: true; onActivated: root.chosen(row.index) }
        Accessible.role: Accessible.ListItem
        Accessible.name: row.modelData.title
    }
}
