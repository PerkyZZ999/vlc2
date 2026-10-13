import QtQuick
import Vlc2.Ui

// Body of a Figma menu (`View Options` 858:3290, `Sorting Options` 856:2215,
// the context menus): a rounded panel of `option` rows (2107:5935).
// Options are `{ label, icon?, checked?, enabled? }`.
Item {
    id: root

    property var options: []
    readonly property bool hasIcons: options.some(option => option.icon)

    signal chosen(int index)

    implicitWidth: 265
    implicitHeight: 8 + options.length * 48

    RoundRect {
        anchors.fill: parent
        radius: 10
        color: Theme.overlay(Theme.bgA4)
    }

    Repeater {
        model: root.options

        Item {
            id: row

            required property var modelData
            required property int index
            readonly property bool available: modelData.enabled ?? true

            x: 4
            y: 4 + index * 48
            width: root.width - 8
            height: 48
            opacity: available ? 1 : 0.5

            RoundRect {
                anchors.fill: parent
                radius: 6
                color: Theme.optionBack
                visible: row.modelData.checked || (hover.hovered && row.available)
            }
            Icon {
                x: 14
                y: 12
                visible: !!row.modelData.icon
                name: row.modelData.icon ?? ""
            }
            UiText {
                x: root.hasIcons ? 48 : 14
                y: 15.5
                width: Math.min(implicitWidth, row.width - x - 48)
                text: row.modelData.label
                color: Theme.fgA2
                elide: Text.ElideRight
                font.pixelSize: 14
            }
            Icon {
                x: row.width - 38
                y: 12
                visible: !!row.modelData.checked
                name: "check-active"
            }
            HoverHandler { id: hover }
            TapHandler {
                enabled: row.available
                onTapped: root.chosen(row.index)
            }
            Accessible.role: Accessible.MenuItem
            Accessible.name: row.modelData.label
        }
    }
}
