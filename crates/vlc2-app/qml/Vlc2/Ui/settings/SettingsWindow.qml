import QtQuick
import Vlc2.Ui
import vlc2_app
import "Equalizer.js" as Equalizer
import "SettingsData.js" as SettingsData

// Figma "Settings - …" frames (e.g. 999:5047): a search box and the page
// title over a sidebar of categories and the page of the chosen one.
Item {
    id: root

    // Label of the chosen category.
    property string category: "General"
    // Figma frame whose rows fill the page; by default the fullest frame of the category,
    // or the one with the equalizer as `equalizerOpen` says.
    property string frame: withEqualizer(category, equalizerOpen) ?? fullest(category)
    property bool equalizerOpen: false
    property alias page: page
    // Reads and writes the settings file; off, the controls show Figma's values.
    property bool live: false
    readonly property var pageData: SettingsData.frames[frame]

    signal closeRequested()
    signal moveRequested()

    function fullest(label) {
        const ids = Object.keys(SettingsData.frames).filter(id => SettingsData.frames[id].category === label)
        return ids.reduce((best, id) => SettingsData.frames[id].items.length > SettingsData.frames[best].items.length ? id : best, ids[0])
    }

    // The frame of a category that draws its equalizer open or closed, if it has one.
    function withEqualizer(label, open) {
        return Object.keys(SettingsData.frames).find(id => SettingsData.frames[id].category === label
            && SettingsData.frames[id].items.some(item => item.type === "equalizer" && item.open === open))
    }

    implicitWidth: 1048
    implicitHeight: 865

    RoundRect {
        anchors.fill: parent
        radius: 14
        color: Theme.overlay(Theme.bgB1Transparent)
    }

    RoundRect {
        width: root.width
        height: 50
        topRadius: 14
        bottomRadius: 0
        color: Theme.bgB2

        DragHandler {
            target: null
            onActiveChanged: if (active) root.moveRequested()
        }

        RoundRect {
            x: 8
            y: 8
            width: 200
            height: 34
            radius: 6
            color: Theme.bgA5

            Icon { x: 8; y: 5; name: "search" }
            UiText {
                x: 42
                y: 8.5
                text: qsTr("Search")
                color: Theme.fgA4
                font.pixelSize: 14
            }
        }
        UiText {
            x: 240
            y: 15.5
            text: root.pageData.title
            color: Theme.fgA1
            font.pixelSize: 16
        }
        IconButton {
            x: root.width - 46
            y: 9
            width: 32
            height: 32
            iconName: "close"
            Accessible.name: qsTr("Close")
            onClicked: root.closeRequested()
        }
    }

    RoundRect {
        id: sidebar

        x: 8
        y: 58
        width: 200
        height: root.height - 66
        radius: 6
        color: Theme.overlay(Theme.bgA4)

        Column {
            x: 6
            y: 6
            spacing: 8

            Repeater {
                model: SettingsData.groups

                Column {
                    id: group

                    required property var modelData

                    spacing: 8

                    Item {
                        width: 188
                        height: 33

                        UiText {
                            x: 10
                            y: 8
                            text: group.modelData.label
                            color: Theme.fgA3
                            font.pixelSize: 14
                        }
                    }
                    Repeater {
                        model: group.modelData.categories

                        RoundRect {
                            id: entry

                            required property var modelData
                            readonly property bool current: modelData.label === root.category

                            width: 188
                            height: 40
                            radius: 2
                            color: current ? Theme.bgA1 : entryHover.hovered ? Theme.bgA4 : "transparent"

                            Icon {
                                x: 8
                                y: 8
                                name: entry.current ? entry.modelData.icon + "-active" : entry.modelData.icon
                            }
                            UiText {
                                x: 44
                                y: 11.5
                                text: entry.modelData.label
                                color: entry.current ? Theme.fg1 : Theme.fgA2
                                font.pixelSize: 14
                            }
                            HoverHandler { id: entryHover }
                            TapHandler { onTapped: root.category = entry.modelData.label }
                            Accessible.role: Accessible.PageTab
                            Accessible.name: entry.modelData.label
                        }
                    }
                }
            }
        }
    }

    SettingsPage {
        id: page

        x: 240
        y: 70
        width: 784
        height: root.height - y
        items: root.pageData.items
        valueOf: row => {
            const stored = root.live && SettingsBridge.revision >= 0 ? SettingsBridge.value(row.key) : ""
            return stored === "" ? undefined : JSON.parse(stored)
        }
        onEqualizerToggled: root.equalizerOpen = !root.equalizerOpen
        onChanged: (row, value) => {
            if (!root.live)
                return
            SettingsBridge.setValue(row.key, JSON.stringify(value))
            if (row.key === Equalizer.presetKey) {
                const labels = SettingsData.frames[root.withEqualizer(root.category, true)].items.find(item => item.type === "equalizer").bands.map(band => band.label)
                for (const [key, level] of Equalizer.presetLevels(value, labels))
                    SettingsBridge.setValue(key, JSON.stringify(level))
            }
        }
    }
}
