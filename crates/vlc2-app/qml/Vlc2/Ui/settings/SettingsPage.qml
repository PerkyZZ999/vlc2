pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "Equalizer.js" as Equalizer

// One settings page: the headings, rows and "Advanced Options" bar that
// tools/figma-settings.py read from a Figma "Settings - …" frame, placed as
// in Figma. Rows after the bar show only while `advanced` is on.
Flickable {
    id: root

    // Items of SettingsData.frames[…].
    property var items: []
    property bool advanced: false
    // Stored value of a row, or undefined for Figma's.
    property var valueOf: row => undefined
    readonly property var bar: items.find(item => item.type === "advanced")
    readonly property var shown: items.filter(item => root.advanced || !root.bar || item.y <= root.bar.y)

    // A control of `row` was set to `value` by the user.
    signal changed(var row, var value)
    signal equalizerToggled()
    // The button of `row` was pressed.
    signal pressed(var row)

    contentHeight: shown.reduce((bottom, item) => Math.max(bottom, item.y + item.h), 0) + 100
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    Repeater {
        model: root.shown

        Loader {
            id: slot

            required property var modelData

            x: modelData.x
            y: modelData.y
            width: modelData.w
            height: modelData.h
            sourceComponent: ({ heading: heading, advanced: advancedBar, list: listBox, toolbar: toolbar, equalizer: equalizer })[modelData.type] ?? row

            Component {
                id: heading

                UiText {
                    text: slot.modelData.text
                    color: Theme.fg2
                    font.pixelSize: 16
                    font.weight: Font.Medium
                }
            }

            Component {
                id: advancedBar

                Item {
                    RoundRect {
                        anchors.fill: parent
                        radius: 2
                        color: Theme.overlay(Theme.bgA4)
                    }
                    UiText {
                        id: caption

                        x: 314
                        y: 10.5
                        text: qsTr("Advanced Options")
                        color: Theme.fgA2
                        font.pixelSize: 14
                    }
                    Icon { x: 446; y: 7; name: root.advanced ? "chevron-down" : "chevron-right" }
                    TapHandler { onTapped: root.advanced = !root.advanced }
                    Accessible.role: Accessible.Button
                    Accessible.name: caption.text
                }
            }

            // The add-ons list: VLC2 has no add-ons yet, so it says so.
            Component {
                id: listBox

                RoundRect {
                    radius: 6
                    color: Theme.bgB2
                    borderWidth: 2
                    borderColor: Theme.bgA4

                    UiText {
                        anchors.centerIn: parent
                        text: qsTr("None installed")
                        color: Theme.fgA2
                        font.pixelSize: 14
                    }
                }
            }

            Component {
                id: equalizer

                EqualizerEditor {
                    caption: slot.modelData.caption
                    open: slot.modelData.open
                    bands: slot.modelData.bands
                    ticks: slot.modelData.ticks
                    levelOf: label => root.valueOf({ key: Equalizer.key(label) })
                    onToggleRequested: root.equalizerToggled()
                    onLevelChanged: (label, level) => root.changed({ key: Equalizer.key(label) }, level)
                }
            }

            Component {
                id: toolbar

                Item {
                    InputField {
                        x: slot.modelData.field.x - slot.modelData.x
                        y: slot.modelData.field.y - slot.modelData.y
                        width: slot.modelData.field.w
                        height: slot.modelData.field.h
                        placeholder: slot.modelData.field.placeholder
                    }
                    Repeater {
                        model: slot.modelData.buttons

                        TextButton {
                            required property var modelData

                            x: modelData.x - slot.modelData.x
                            y: modelData.y - slot.modelData.y
                            width: modelData.w
                            height: modelData.h
                            text: modelData.text
                            enabled: false
                            opacity: 1
                        }
                    }
                }
            }

            Component {
                id: row

                SettingRow {
                    row: slot.modelData
                    value: root.valueOf(slot.modelData)
                    onChanged: value => root.changed(slot.modelData, value)
                    onPressed: root.pressed(slot.modelData)
                }
            }
        }
    }
}
