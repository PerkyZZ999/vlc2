pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Figma dialog "Keyboard Shortcuts" (2437:14832): actions by section with
// their hotkey. `sections` are `{ title, actions: [{ id, label, keys }] }`.
// A click on a hotkey waits for the next key press; Save hands back what changed.
Item {
    id: root

    property var sections: []
    // Edits not saved yet: action id -> key sequence.
    property var edits: ({})
    // Action whose hotkey is being recorded.
    property string recording
    readonly property string filter: search.text.trim().toLowerCase()

    signal closeRequested()
    signal moveRequested()
    signal saved(var edits)

    function focusSearch() {
        search.forceActiveFocus()
    }

    // Figma writes the escape key in lower case.
    function shown(keys) {
        return keys === "Esc" ? "esc" : keys
    }

    function record(event) {
        if ([Qt.Key_Shift, Qt.Key_Control, Qt.Key_Alt, Qt.Key_Meta].includes(event.key))
            return
        const names = { [Qt.Key_Escape]: "Esc", [Qt.Key_Space]: "Space", [Qt.Key_Left]: "Left", [Qt.Key_Right]: "Right", [Qt.Key_Up]: "Up", [Qt.Key_Down]: "Down", [Qt.Key_Return]: "Return", [Qt.Key_Tab]: "Tab" }
        const key = names[event.key] ?? (event.text.trim() !== "" ? event.text.toUpperCase() : "")
        if (key === "")
            return
        const modifiers = (event.modifiers & Qt.ControlModifier ? "Ctrl+" : "") + (event.modifiers & Qt.AltModifier ? "Alt+" : "") + (event.modifiers & Qt.ShiftModifier ? "Shift+" : "")
        edits = Object.assign({}, edits, { [recording]: modifiers + key })
        recording = ""
        event.accepted = true
    }

    implicitWidth: 1048
    implicitHeight: 800
    Keys.onPressed: event => {
        if (recording !== "")
            record(event)
        else if (event.key === Qt.Key_Escape)
            closeRequested()
    }

    RoundRect {
        anchors.fill: parent
        radius: 14
        color: Theme.overlay(Theme.bgA4)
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
            text: qsTr("Keyboard Shortcuts")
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

        RoundRect {
            x: 9
            y: 53
            width: root.width - 228
            height: 34
            radius: 6
            color: Theme.bgA5

            Icon { x: 8; y: 5; name: "search" }
            UiText {
                x: 42
                y: 8.5
                visible: search.text === ""
                text: qsTr("Search Keyboard Shortcuts...")
                color: Theme.fgA4
                font.pixelSize: 14
            }
            TextInput {
                id: search

                x: 42
                y: 8
                width: parent.width - 54
                clip: true
                color: Theme.fg2
                selectionColor: Theme.bgAccentBright
                font.family: Theme.fontFamily
                font.pixelSize: 14
                Accessible.name: qsTr("Search keyboard shortcuts")
            }
        }
        // Which column the search looks at; only "All Fields" exists so far.
        RoundRect {
            x: root.width - 209
            y: 53
            width: 200
            height: 34
            radius: 6
            color: Theme.bgA5

            UiText {
                x: 12
                y: 8.5
                text: qsTr("All Fields")
                color: Theme.fgA1
                font.pixelSize: 14
            }
            Icon { x: 168; y: 5; name: "chevron-down" }
        }
    }

    component ColumnTitle: UiText {
        y: 116
        lineHeight: 25
        color: Theme.fgA3
        font.pixelSize: 14
    }
    ColumnTitle { x: 20; text: qsTr("Action") }
    ColumnTitle { x: 508; text: qsTr("Hotkey") }
    ColumnTitle { x: 840; text: qsTr("Global Hotkey") }

    Flickable {
        y: 161
        width: root.width
        height: root.height - y - 72
        contentHeight: list.height + 6
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: list

            x: 20
            y: 20
            width: root.width - 40
            spacing: 40

            Repeater {
                model: root.sections

                Column {
                    id: section

                    required property var modelData
                    readonly property var matches: modelData.actions.filter(action => root.filter === "" || action.label.toLowerCase().includes(root.filter) || action.keys.toLowerCase().includes(root.filter))

                    width: list.width
                    spacing: 20
                    visible: matches.length > 0

                    UiText {
                        lineHeight: 28
                        text: section.modelData.title
                        color: Theme.fgA1
                        font.pixelSize: 16
                    }
                    Column {
                        spacing: 14
                        bottomPadding: 5

                        Repeater {
                            model: section.matches

                            Item {
                                id: entry

                                required property var modelData
                                readonly property bool recording: root.recording === modelData.id
                                readonly property string keys: root.edits[modelData.id] ?? modelData.keys

                                width: list.width
                                height: 33

                                component Well: RoundRect {
                                    width: 270
                                    height: 33
                                    radius: 6
                                    color: Theme.bgB2

                                    Icon { x: 241; y: 4.5; name: "edit"; color: Theme.fgA4 }
                                }

                                UiText {
                                    y: 4
                                    lineHeight: 25
                                    text: entry.modelData.label
                                    color: Theme.fg2
                                    font.pixelSize: 14
                                }
                                Well {
                                    x: 379
                                    borderWidth: entry.recording ? 2 : 0
                                    borderColor: Theme.accentDim

                                    UiText {
                                        x: 135 - width / 2
                                        y: 4
                                        lineHeight: 25
                                        text: entry.recording ? qsTr("Press a key") : root.shown(entry.keys)
                                        color: entry.recording ? Theme.fgA3 : Theme.fg2
                                        font.family: entry.recording ? Theme.fontFamily : Theme.monoFamily
                                        font.pixelSize: 14
                                    }
                                    TapHandler {
                                        onTapped: {
                                            root.recording = entry.recording ? "" : entry.modelData.id
                                            root.forceActiveFocus()
                                        }
                                    }
                                    Accessible.role: Accessible.Button
                                    Accessible.name: qsTr("Hotkey for %1").arg(entry.modelData.label)
                                }
                                // Global hotkeys are not available yet.
                                Well { x: 738 }
                            }
                        }
                    }
                }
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
        enabled: Object.keys(root.edits).length > 0
        text: qsTr("Save")
        onClicked: root.saved(root.edits)
    }
}
