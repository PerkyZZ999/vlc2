pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// The rows of a settings panel (tools/figma-panels.py), one item per entry of
// the model; `panel` is the SettingsPanel that holds the values.
Repeater {
    id: list

    required property SettingsPanel panel
    // Offset of the item coordinates: the list's own origin in the panel.
    property real originY: 0

    component Caption: UiText {
        required property var from

        // The item this caption belongs to: `from` is then placed inside it.
        property var origin: null

        // `from` is undefined for a slider without a value caption; the hidden caption still binds.
        x: (from?.x ?? 0) - (origin?.x ?? 0)
        y: (from?.y ?? 0) - (origin?.y ?? 0)
        text: from?.text ?? ""
        color: Theme[from?.color ?? "fgA3"]
        font.pixelSize: from?.size ?? 14
        font.weight: (from?.weight ?? 400) >= 500 ? Font.Medium : Font.Normal
    }

    Loader {
        id: slot

        required property var modelData
        readonly property var value: list.panel.values[modelData.key]
        // A readable name from the key's last part ("subtitle-track-delay" → "subtitle track delay").
        readonly property string label: (modelData.key ?? "").split("/").pop().split("#")[0].replace(/-/g, " ")

        x: modelData.x ?? 0
        y: modelData.y - list.originY
        width: modelData.w ?? list.panel.width
        height: modelData.h ?? 0
        sourceComponent: ({
            text: caption, divider: divider, field: field, toggle: toggle, segments: segments, slider: slider,
            dropdown: dropdown, expander: expander, button: button, back: back, link: link,
        })[modelData.type]

        Component {
            id: caption

            Item {
                Caption {
                    id: label

                    readonly property var value: list.panel.captionOf(slot.modelData.text)

                    from: Object.assign({}, slot.modelData, { x: 0, y: 0 })
                    text: value ?? from.text
                    // A value in place of Figma's text keeps that text's right edge.
                    x: value === undefined ? 0 : figma.advanceWidth - implicitWidth

                    TextMetrics {
                        id: figma

                        font: label.font
                        text: label.from.text
                    }
                }
            }
        }
        Component {
            id: divider

            Rectangle { color: Theme.dividerDim; height: 1 }
        }
        Component {
            id: field

            RoundRect {
                id: box

                readonly property string shown: list.panel.textOf(slot.modelData.key, list.panel.values[slot.modelData.key.split("#")[0]]) ?? slot.modelData.text.text

                radius: 6
                color: Theme.bgB2
                borderWidth: 2
                borderColor: Theme.bgA4

                Caption {
                    origin: slot.modelData
                    from: slot.modelData.text
                    text: box.shown
                }
                RoundRect {
                    visible: !!slot.modelData.swatch
                    x: (slot.modelData.swatch?.x ?? 0) - slot.modelData.x
                    y: (slot.modelData.swatch?.y ?? 0) - slot.modelData.y
                    width: 22
                    height: 22
                    radius: 2
                    // A colour field's swatch shows the colour its text names.
                    color: /^#[0-9A-F]{6}$/i.test(box.shown) ? box.shown : slot.modelData.swatch?.color ?? "transparent"
                    borderWidth: 1.5
                    borderColor: Qt.alpha("white", 0.21) // Figma's swatch ring: white at 21 %
                }
                TapHandler { onTapped: list.panel.pressed(slot.modelData.key) }
                KeyTarget { onActivated: list.panel.pressed(slot.modelData.key) }
                Accessible.role: Accessible.StaticText
                Accessible.name: slot.label
            }
        }
        Component {
            id: toggle

            Toggle {
                checked: slot.value ?? slot.modelData.on
                onToggled: list.panel.set(slot.modelData.key, checked)
                Accessible.name: slot.label
            }
        }
        Component {
            id: segments

            RoundRect {
                radius: 6
                color: Theme.bgB2

                Repeater {
                    model: slot.modelData.options

                    RoundRect {
                        id: option

                        required property var modelData
                        required property int index
                        readonly property bool current: index === (slot.value ?? slot.modelData.selected)

                        x: modelData.x - slot.modelData.x
                        y: modelData.y - slot.modelData.y
                        width: modelData.w
                        height: modelData.h
                        radius: 4
                        color: current ? Theme.bgAccentBright : Theme.bgA4

                        UiText {
                            x: option.modelData.text.x - option.modelData.x
                            y: option.modelData.text.y - option.modelData.y
                            text: option.modelData.text.text
                            color: option.current ? Theme.accentMain : Theme.fgA3
                            font.pixelSize: 14
                        }
                        TapHandler { onTapped: list.panel.set(slot.modelData.key, option.index) }
                        KeyTarget { radius: 4; onActivated: list.panel.set(slot.modelData.key, option.index) }
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: option.modelData.text.text
                        Accessible.checked: option.current
                    }
                }
            }
        }
        Component {
            id: slider

            Item {
                id: range

                readonly property real travel: width - 8
                readonly property real position: drag.pressed ? drag.fraction : slot.value ?? slot.modelData.value
                readonly property real origin: slot.modelData.centred ? 0.5 : 0

                Accessible.role: Accessible.Slider
                Accessible.name: slot.label

                RoundRect {
                    width: parent.width
                    height: 16
                    radius: 6
                    color: Theme.bgB2

                    RoundRect {
                        x: Math.min(range.position, range.origin) * range.travel + (slot.modelData.centred ? 4 : 2)
                        y: 2
                        width: Math.abs(range.position - range.origin) * range.travel + (slot.modelData.centred ? 0 : 6)
                        height: 12
                        radius: 4
                        color: Theme.bgAccentBright
                    }
                    Repeater {
                        model: slot.modelData.ticks

                        Rectangle {
                            required property real modelData

                            x: modelData - 1
                            y: 5
                            width: 2
                            height: 6
                            color: Theme.sliderTick
                        }
                    }
                    RoundRect {
                        x: range.position * range.travel
                        y: -4
                        width: 8
                        height: 24
                        radius: 4
                        color: Theme.accentDim
                    }
                }
                MouseArea {
                    id: drag

                    readonly property real fraction: Math.max(0, Math.min(1, (mouseX - 4) / range.travel))

                    y: -4
                    width: parent.width
                    height: 24
                    preventStealing: true
                    onReleased: list.panel.set(slot.modelData.key, fraction)
                }
                KeyTarget {
                    stepping: true
                    anchors.fill: undefined
                    width: parent.width
                    height: 16
                    onStepped: direction => list.panel.set(slot.modelData.key, Math.max(0, Math.min(1, range.position + direction * 0.05)))
                }
                Repeater {
                    model: slot.modelData.labels

                    Caption {
                        origin: slot.modelData
                        required property var modelData

                        from: modelData
                    }
                }
                Caption {
                    visible: !!slot.modelData.valueText
                    origin: slot.modelData
                    from: slot.modelData.valueText
                }
            }
        }
        Component {
            id: dropdown

            RoundRect {
                id: closedBox

                readonly property var choices: list.panel.optionsOf(slot.modelData.key)

                radius: 6
                color: Theme.bgB2

                RoundRect {
                    x: 2
                    y: 2
                    width: parent.width - 4
                    height: parent.height - 4
                    radius: 4
                    color: slot.modelData.chip ? Theme.bgA4 : "transparent"
                }
                Caption {
                    origin: slot.modelData
                    from: slot.modelData.text
                    text: slot.value ?? from.text
                }
                Icon {
                    x: slot.modelData.chevron.x - slot.modelData.x
                    y: slot.modelData.chevron.y - slot.modelData.y
                    name: slot.modelData.chevron.name
                }
                DropdownMenu {
                    id: choicesMenu

                    width: closedBox.width
                    rowHeight: closedBox.height - 4
                    options: closedBox.choices
                    current: slot.value ?? slot.modelData.text.text
                    onChosen: option => list.panel.set(slot.modelData.key, option)
                }
                TapHandler {
                    enabled: closedBox.choices.length > 0
                    onTapped: choicesMenu.open()
                }
                KeyTarget { enabled: closedBox.choices.length > 0; onActivated: choicesMenu.open() }
                Accessible.role: Accessible.ComboBox
                Accessible.name: slot.label
            }
        }
        Component {
            id: back

            RoundRect { radius: 6; color: Theme.bgB2 }
        }
        Component {
            id: link

            Item {
                Icon {
                    anchors.centerIn: parent
                    name: slot.modelData.icon?.name ?? "link"
                    color: (slot.value ?? true) ? Theme.accentMain : Theme.fgA3
                }
                TapHandler { onTapped: list.panel.set(slot.modelData.key, !(slot.value ?? true)) }
                KeyTarget { onActivated: list.panel.set(slot.modelData.key, !(slot.value ?? true)) }
                Accessible.role: Accessible.Button
                Accessible.name: slot.value === false ? qsTr("Unlinked") : qsTr("Linked")
            }
        }
        Component {
            id: expander

            RoundRect {
                radius: 6
                color: Theme.bgB2

                Caption {
                    origin: slot.modelData
                    from: slot.modelData.text
                }
                Icon {
                    x: slot.modelData.chevron.x - slot.modelData.x
                    y: slot.modelData.chevron.y - slot.modelData.y
                    name: slot.modelData.chevron.name
                    color: Theme.fgA3
                }
                TapHandler { enabled: !!slot.modelData.section; onTapped: list.panel.toggleSection(slot.modelData.section) }
                KeyTarget { enabled: !!slot.modelData.section; radius: 6; onActivated: list.panel.toggleSection(slot.modelData.section) }
                Accessible.role: Accessible.Button
                Accessible.name: slot.modelData.text.text
            }
        }
        Component {
            id: button

            RoundRect {
                enabled: list.panel.enabledOf(slot.modelData.key)
                opacity: enabled ? 1 : 0.5
                radius: 4
                color: slot.modelData.filled ? Theme.sliderTick : pushHover.hovered ? Theme.bgA4 : "transparent"

                Icon {
                    visible: !!slot.modelData.icon
                    x: (slot.modelData.icon?.x ?? 0) - slot.modelData.x
                    y: (slot.modelData.icon?.y ?? 0) - slot.modelData.y
                    width: 20
                    height: 20
                    name: slot.modelData.icon?.name ?? "settings"
                    color: Theme.fgA3
                }
                Caption {
                    origin: slot.modelData
                    from: slot.modelData.text
                }
                HoverHandler { id: pushHover }
                TapHandler { onTapped: list.panel.pressed(slot.modelData.key) }
                KeyTarget { radius: 4; onActivated: list.panel.pressed(slot.modelData.key) }
                Accessible.role: Accessible.Button
                Accessible.name: slot.modelData.text.text
            }
        }
    }
}
