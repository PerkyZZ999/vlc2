pragma ComponentBehavior: Bound

import QtQuick
import Vlc2.Ui
import vlc2_app
import "Equalizer.js" as Equalizer
import "SettingsData.js" as SettingsData
import "SettingsRows.js" as SettingsRows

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
    // Text of the search box; not empty, the page lists the matching rows of every category.
    property alias filter: search.text
    readonly property var found: filter.trim() === "" ? null : matches(filter.trim().toLowerCase())

    signal closeRequested()
    signal moveRequested()
    signal shortcutsRequested()

    function fullest(label) {
        const ids = Object.keys(SettingsData.frames).filter(id => SettingsData.frames[id].category === label)
        return ids.reduce((best, id) => SettingsData.frames[id].items.length > SettingsData.frames[best].items.length ? id : best, ids[0])
    }

    // The frame of a category that draws its equalizer open or closed, if it has one.
    function withEqualizer(label, open) {
        return Object.keys(SettingsData.frames).find(id => SettingsData.frames[id].category === label
            && SettingsData.frames[id].items.some(item => item.type === "equalizer" && item.open === open))
    }

    // Rows whose label contains `text`, under a heading per category, laid out like a page.
    function matches(text) {
        const items = []
        let y = 10
        for (const group of SettingsData.groups) {
            for (const category of group.categories) {
                const rows = SettingsData.frames[fullest(category.label)].items.filter(item => item.type === "row" && item.label.toLowerCase().includes(text))
                if (rows.length === 0)
                    continue
                items.push({ type: "heading", text: category.label, x: 0, y: y, w: 784, h: 19 })
                y += 34
                for (const row of rows) {
                    const shift = y - row.y
                    items.push(Object.assign({}, row, { y: y, labelY: row.labelY + shift, opacity: 1, control: Object.assign({}, row.control, { y: row.control.y + shift }) }))
                    y += row.h + 8
                }
                y += 20
            }
        }
        return items
    }

    // Asks before an action that cannot be undone (D-049); Main passes its dialog.
    property var confirm: (title, message, label, run) => run()

    // What the buttons of the pages do, by row key.
    readonly property var actions: ({
        "video/picture/reset-picture": () => ["hue", "brightness", "contrast", "saturation", "gamma"].map(name => "video/picture/" + name)
            .forEach(key => SettingsBridge.setValue(key, JSON.stringify(SettingsRows.row(key).control.value))),
        "privacy/history/clear-history-now": () => root.confirm(qsTr("Clear History"), qsTr("Clear the playback history? Favorites stay."),
                                                                qsTr("Clear"), () => LibraryBridge.clearHistory()),
        "general/diagnostics/open-configurations-folder": () => Qt.openUrlExternally(SettingsBridge.configFolder()),
        "general/diagnostics/reset-all-settings": () => SettingsBridge.resetValues(),
        "controls/keyboard-shortcuts/reset-all-shortcuts": () => SettingsBridge.resetShortcuts(),
        "controls/keyboard-shortcuts/defaults": () => root.shortcutsRequested(),
    })

    function equalizerLabels() {
        const editor = Object.values(SettingsData.frames).map(frame => frame.items.find(item => item.type === "equalizer" && item.open)).find(item => item)
        return editor.bands.map(band => band.label)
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
                visible: search.text === ""
                text: qsTr("Search")
                color: Theme.fgA4
                font.pixelSize: 14
            }
            TextInput {
                id: search

                x: 42
                y: 8
                width: parent.width - 50
                clip: true
                color: Theme.fg2
                selectionColor: Theme.bgAccentBright
                selectedTextColor: Theme.fg1
                font.family: Theme.fontFamily
                font.pixelSize: 14
                Accessible.name: qsTr("Search")
            }
        }
        UiText {
            x: 240
            y: 15.5
            text: root.found ? (root.found.length > 0 ? qsTr("Search Results") : qsTr("No Settings Found")) : root.pageData.title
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
                            readonly property bool current: !root.found && modelData.label === root.category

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
                            TapHandler {
                                onTapped: {
                                    search.text = ""
                                    root.category = entry.modelData.label
                                }
                            }
                            KeyTarget {
                                radius: 2
                                walking: true
                                onActivated: {
                                    search.text = ""
                                    root.category = entry.modelData.label
                                }
                            }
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
        items: root.found ?? root.pageData.items
        valueOf: row => {
            const stored = root.live && SettingsBridge.revision >= 0 ? SettingsBridge.value(row.key) : ""
            return stored === "" ? undefined : JSON.parse(stored)
        }
        onEqualizerToggled: root.equalizerOpen = !root.equalizerOpen
        onPressed: row => {
            const action = root.actions[row.key]
            if (root.live && action)
                action()
        }
        onChanged: (row, value) => {
            if (!root.live)
                return
            SettingsBridge.setValue(row.key, JSON.stringify(value))
            if (row.key === Equalizer.presetKey) {
                for (const [key, level] of Equalizer.presetLevels(value, root.equalizerLabels()))
                    SettingsBridge.setValue(key, JSON.stringify(level))
            }
        }
    }
}
