pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Dialogs
import Vlc2.Ui
import vlc2_app
import "SettingsOptions.js" as SettingsOptions
import "SettingsHelp.js" as SettingsHelp

// A row of a settings page: label, optional info icon, and the control that
// tools/figma-settings.py found in Figma. Geometry in `row` is relative to the
// page; this item sits at the row's own position.
Item {
    id: root

    required property var row
    readonly property var control: row.control
    // The stored value; undefined shows the one Figma draws (or `SettingsOptions.defaults`).
    property var value
    function current(fallback) {
        return value ?? SettingsOptions.initial(row.key, fallback)
    }

    signal changed(var value)
    // The row's button was pressed.
    signal pressed()

    // A dropped row stays dimmed and inert; only its info tip still answers the pointer.
    // Figma comparison scenes keep Figma's look.
    readonly property bool dropped: AppContext.scene() === "" && SettingsHelp.isDropped(row.key)
    opacity: dropped ? 0.5 : SettingsHelp.isUsable(row.key) ? 1 : row.opacity ?? 1
    enabled: dropped || opacity === 1

    UiText {
        y: root.row.labelY - root.row.y
        text: root.row.label
        color: Theme.fgA2
        font.pixelSize: 14
    }
    Icon {
        x: root.row.infoX ?? 0
        y: root.row.labelY - root.row.y - 0.5
        width: 18
        height: 18
        visible: root.row.infoX !== undefined
        name: "info"
        color: Theme.fgA4

        HoverTip {
            text: {
                const key = root.row.key
                if (key === "general/diagnostics/show-minor-warnings")
                    return qsTr("Also report small problems that do not stop playback.")
                if (key === "general/diagnostics/log-format")
                    return qsTr("Plain text writes one line per message, with its level and prefix. JSON writes one object per line, with the prefix, level and text.")
                if (key === "interface/playback-controls/start-in-compact-mode")
                    return qsTr("Open the player at its smallest size, where the controls still fit.")
                if (key === "library/metadata-artwork/use-the-media-library")
                    return qsTr("Keep a library of your media folders. Off hides Home and does not scan folders.")
                return SettingsHelp.of(key)
            }
            centered: false
            delay: 400
        }
    }

    Loader {
        enabled: !root.dropped
        x: root.control.x - root.row.x
        y: root.control.y - root.row.y
        width: root.control.w
        height: root.control.h
        sourceComponent: ({
            toggle: toggle, dropdown: dropdown, segments: segments, choices: choices, accents: accents, field: field,
            file: file, button: button, slider: slider, color: colorWell,
        })[root.control.type] ?? null
    }

    component Well: RoundRect {
        radius: 6
        color: Theme.bgB2
    }
    // A pressable surface inside a well (D-030 states).
    component Chip: RoundRect {
        property color rest: Theme.bgA4
        property bool hovered
        property bool pressed

        radius: 4
        color: pressed ? Theme.pressBack : hovered ? Theme.hoverBack : rest

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
    }
    component Push: RoundRect {
        id: push

        property alias text: caption.text

        signal clicked()

        radius: 6
        color: pushTap.pressed ? Theme.pressBack : pushHover.hovered ? Theme.hoverBack : Theme.bgA4
        scale: pushTap.pressed ? 0.97 : 1

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }

        UiText {
            id: caption

            x: (parent.width - width) / 2
            y: 7.5
            color: Theme.fgA2
            font.pixelSize: 14
            font.weight: Font.DemiBold
        }
        HoverHandler { id: pushHover }
        TapHandler {
            id: pushTap

            onTapped: push.clicked()
        }
        KeyTarget { onActivated: push.clicked() }
        Accessible.role: Accessible.Button
        Accessible.name: caption.text
    }

    Component {
        id: toggle

        Toggle {
            checked: root.current(root.control.on)
            onToggled: root.changed(checked)
            Accessible.name: root.row.label
        }
    }

    Component {
        id: dropdown

        Well {
            id: closedBox

            Accessible.role: Accessible.ComboBox
            Accessible.name: root.row.label
            Accessible.description: root.current(root.control.value)

            readonly property var choices: SettingsOptions.choices(root.row.key, PlayerBridge.audioDevices, Qt.application.screens.map(screen => screen.name),
                key => SettingsBridge.revision >= 0 && SettingsBridge.value(key) !== "" ? JSON.parse(SettingsBridge.value(key)) : "")

            DropdownMenu {
                id: choicesMenu

                width: closedBox.width
                rowHeight: closedBox.height - 4
                options: closedBox.choices
                current: root.current(root.control.value)
                onChosen: option => root.changed(option)
            }
            HoverHandler { id: closedHover; enabled: closedBox.choices.length > 0 }
            TapHandler {
                id: closedTap

                enabled: closedBox.choices.length > 0
                onTapped: choicesMenu.open()
            }
            KeyTarget { enabled: closedBox.choices.length > 0; onActivated: choicesMenu.open() }
            Chip {
                x: 2
                y: 2
                width: parent.width - 4
                height: parent.height - 4
                hovered: closedHover.hovered
                pressed: closedTap.pressed

                UiText {
                    x: 14
                    y: 7.5
                    width: Math.min(implicitWidth, parent.width - 62)
                    text: root.current(root.control.value)
                    color: Theme.fgA2
                    elide: Text.ElideRight
                    font.pixelSize: 14
                }
                Icon { x: parent.width - 38; y: 4; name: "chevron-down" }
            }
        }
    }

    Component {
        id: segments

        Well {
            id: bar

            readonly property real cell: (width - 4 - 2 * (root.control.options.length - 1)) / root.control.options.length

            Repeater {
                model: root.control.options

                Chip {
                    id: segment

                    required property string modelData
                    required property int index
                    readonly property bool current: index === root.current(root.control.selected)

                    x: 2 + index * (bar.cell + 2)
                    y: 2
                    width: bar.cell
                    height: bar.height - 4
                    rest: current ? Theme.bgAccentBright : Theme.bgA4
                    hovered: segmentHover.hovered && !current
                    pressed: segmentTap.pressed && !current

                    UiText {
                        x: (parent.width - width) / 2
                        y: 7.5
                        text: segment.modelData
                        color: segment.current ? Theme.accentMain : segment.hovered ? Theme.lift(Theme.fgA3) : Theme.fgA3
                        font.pixelSize: 14

                        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
                    }
                    HoverHandler { id: segmentHover }
                    TapHandler {
                        id: segmentTap

                        onTapped: root.changed(segment.index)
                    }
                    KeyTarget { radius: 4; onActivated: root.changed(segment.index) }
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: segment.modelData
                    Accessible.checked: segment.current
                }
            }
        }
    }

    Component {
        id: choices

        Well {
            Repeater {
                model: root.control.options

                Chip {
                    id: choice

                    required property var modelData
                    required property int index
                    readonly property bool current: index === root.current(root.control.selected)

                    x: 2
                    y: modelData.y
                    width: parent.width - 4
                    height: modelData.h
                    rest: current ? Theme.bgAccentBright : Theme.bgA4
                    hovered: choiceHover.hovered && !current
                    pressed: choiceTap.pressed && !current

                    UiText {
                        x: 12
                        y: 9.5
                        text: choice.modelData.text
                        color: choice.current ? Theme.accentMain : choice.hovered ? Theme.lift(Theme.fgA3) : Theme.fgA3
                        font.pixelSize: 14

                        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
                    }
                    RoundRect {
                        x: (choice.modelData.field?.x ?? 0) - 2
                        y: 2
                        width: choice.modelData.field?.w ?? 0
                        height: parent.height - 4
                        radius: 2
                        color: Theme.bgB2
                        visible: !!choice.modelData.field

                        UiText {
                            x: 12
                            y: 7.5
                            text: choice.modelData.field?.text ?? ""
                            color: Theme.fgA2
                            opacity: choice.current ? 1 : 0.4
                            font.pixelSize: 14
                        }
                    }
                    HoverHandler { id: choiceHover }
                    TapHandler {
                        id: choiceTap

                        onTapped: root.changed(choice.index)
                    }
                    KeyTarget { radius: 4; onActivated: root.changed(choice.index) }
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: choice.modelData.text
                    Accessible.checked: choice.current
                }
            }
        }
    }

    Component {
        id: accents

        Well {
            id: swatches

            readonly property real cell: (width - 4 - 4 * (root.control.colors.length - 1)) / root.control.colors.length

            Repeater {
                model: root.control.colors

                RoundRect {
                    id: swatch

                    required property string modelData
                    required property int index
                    readonly property bool current: index === root.current(root.control.selected)

                    x: 2 + index * (swatches.cell + 4)
                    y: 2
                    width: swatches.cell
                    height: swatches.height - 4
                    radius: 4
                    color: current ? Theme.bgAccentBright : swatchHover.hovered ? Theme.hoverBack : Qt.alpha(Theme.hoverBack, 0)

                    Behavior on color { ColorAnimation { duration: Theme.motionFast } }

                    RoundRect {
                        x: 6
                        y: 6
                        width: parent.width - 12
                        height: parent.height - 12
                        radius: 1
                        color: swatch.modelData
                        opacity: swatch.current || swatchHover.hovered ? 1 : 0.7
                        scale: swatchTap.pressed ? Theme.pressScale : 1

                        Behavior on opacity { NumberAnimation { duration: Theme.motionFast } }
                        Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
                    }
                    HoverHandler { id: swatchHover }
                    TapHandler {
                        id: swatchTap

                        onTapped: root.changed(swatch.index)
                    }
                    KeyTarget { radius: 4; onActivated: root.changed(swatch.index) }
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: qsTr("Accent %1").arg(swatch.index + 1)
                    Accessible.checked: swatch.current
                }
            }
        }
    }

    Component {
        id: field

        InputField {
            text: root.current(root.control.text)
            onAccepted: root.changed(text)
            Accessible.name: root.row.label
        }
    }

    Component {
        id: file

        Item {
            id: picker

            readonly property bool picksFile: root.row.key.endsWith("-file")

            function choose(url) {
                root.changed(decodeURIComponent(url.toString().replace(/^file:\/\//, "")))
            }

            FileDialog {
                id: fileDialog

                title: root.row.label
                fileMode: root.row.key.endsWith("/log-file") ? FileDialog.SaveFile : FileDialog.OpenFile
                onAccepted: picker.choose(selectedFile)
            }
            FolderDialog {
                id: folderDialog

                title: root.row.label
                onAccepted: picker.choose(selectedFolder)
            }
            InputField {
                id: path

                width: parent.width - 110
                height: parent.height
                text: root.current(root.control.text)
                onAccepted: root.changed(text)
            }
            Push {
                x: parent.width - 100
                y: 2
                width: 100
                height: 32
                text: root.control.button
                onClicked: picker.picksFile ? fileDialog.open() : folderDialog.open()
            }
        }
    }

    Component {
        id: button

        Push {
            text: root.control.text
            onClicked: root.pressed()
        }
    }

    Component {
        id: slider

        Item {
            id: range

            Accessible.role: Accessible.Slider
            Accessible.name: root.row.label

            readonly property real travel: width - 8
            readonly property real position: drag.pressed ? drag.fraction : root.current(root.control.value)

            Well {
                y: root.control.trackY
                width: parent.width
                height: 16

                RoundRect {
                    x: 2
                    y: 2
                    width: range.position * range.travel + 2
                    height: 12
                    radius: 4
                    color: Theme.bgAccentBright
                }
                Repeater {
                    model: root.control.ticks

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

                y: root.control.trackY - 4
                width: parent.width
                height: 24
                onReleased: root.changed(fraction)
            }
            KeyTarget {
                stepping: true
                y: root.control.trackY - 4
                height: 24
                anchors.fill: undefined
                width: parent.width
                onStepped: direction => root.changed(Math.max(0, Math.min(1, range.position + direction * 0.05)))
            }
            Repeater {
                model: root.control.labels

                UiText {
                    required property var modelData

                    x: modelData.x
                    y: root.control.labelY
                    width: modelData.w
                    horizontalAlignment: modelData.align === "RIGHT" ? Text.AlignRight : modelData.align === "CENTER" ? Text.AlignHCenter : Text.AlignLeft
                    text: modelData.text
                    color: Theme.fgA3
                    font.pixelSize: 12
                }
            }
        }
    }

    Component {
        id: colorWell

        Well {
            id: well

            readonly property color shown: root.current(root.control.text)

            Accessible.role: Accessible.Button
            Accessible.name: root.row.label + ": " + root.current(root.control.text)

            UiText {
                x: 12
                y: 7.5
                text: root.current(root.control.text)
                color: Theme.fgA2
                font.pixelSize: 14
            }
            RoundRect {
                x: parent.width - 27
                y: 5
                width: 22
                height: 22
                radius: 2
                color: well.shown
                borderWidth: 1.5
                borderColor: Qt.alpha(well.shown, 0.21)
            }
            TapHandler { onTapped: colorDialog.open() }
            KeyTarget { onActivated: colorDialog.open() }

            ColorDialog {
                id: colorDialog

                title: root.row.label
                selectedColor: well.shown
                onAccepted: root.changed(selectedColor.toString().toUpperCase())
            }
        }
    }
}
