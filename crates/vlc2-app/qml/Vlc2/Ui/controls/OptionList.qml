pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Body of a Figma menu (`View Options` 858:3290, `Sorting Options` 856:2215,
// the context menus): a rounded panel of `option` rows (2107:5935).
// Options are `{ label, icon?, checked?, enabled?, shortcut?, more?, spaceBefore? }`;
// the app menu (6062:13354) shows a key sequence or a chevron (`more`) on the
// right and sets its second group 1 px lower (`spaceBefore`).
Item {
    id: root

    property var options: []
    // Space around the rows and corner radius: 4 and 10 for the menus, 2 and 6 for
    // the lists of the dialogs' pills (Figma `target` 1959:5325, `origin` 1963:5465).
    property real inset: 4
    property real radius: 10
    readonly property bool hasIcons: options.some(option => option.icon)

    signal chosen(int index)

    // A row, with the item that takes its keyboard focus.
    component OptionRow: Item {
        property Item keys
    }

    // Gives the keyboard focus to the next available row from `from` in `step` (+1 down, -1 up).
    function focusRow(from, step) {
        for (let i = from + step; i >= 0 && i < options.length; i += step) {
            if (options[i].enabled ?? true) {
                (rows.itemAt(i) as OptionRow).keys.forceActiveFocus(Qt.TabFocusReason)
                return
            }
        }
    }

    implicitWidth: 265
    readonly property list<real> tops: options.reduce((tops, option, i) => tops.concat([(i ? tops[i - 1] + 48 : inset) + (option.spaceBefore ?? 0)]), [])
    implicitHeight: (tops.length ? tops[tops.length - 1] + 48 : inset) + inset

    RoundRect {
        anchors.fill: parent
        radius: root.radius
        color: Theme.overlay(Theme.bgA4)

        // Presses on the menu never reach what lies under it.
        MouseArea { anchors.fill: parent }
    }

    Repeater {
        id: rows

        model: root.options

        OptionRow {
            id: row

            required property var modelData
            required property int index
            readonly property bool available: modelData.enabled ?? true
            keys: keyArea

            x: root.inset
            // A row briefly outlives a shorter list of options while the Repeater rebuilds.
            y: root.tops[index] ?? 0
            width: root.width - 2 * root.inset
            height: 48
            opacity: available ? 1 : 0.5

            HoverFill {
                radius: 6
                hover: Theme.optionBack
                rest: row.modelData.checked ? Theme.optionBack : Qt.alpha(Theme.optionBack, 0)
                hovered: rowHover.hovered && row.available
                pressed: tap.pressed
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
                color: rowHover.hovered && row.available ? Theme.lift(Theme.fgA2) : Theme.fgA2
                elide: Text.ElideRight
                font.pixelSize: 14

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            Icon {
                x: row.width - 38
                y: 12
                visible: !!row.modelData.checked || !!row.modelData.more
                name: row.modelData.more ? "chevron-right" : "check-active"
            }
            UiText {
                x: row.width - 14 - width
                y: 15.5
                width: 148
                horizontalAlignment: Text.AlignRight
                visible: !!row.modelData.shortcut
                text: row.modelData.shortcut ?? ""
                color: Theme.fgA3
                font.pixelSize: 14
            }
            HoverHandler { id: rowHover }
            TapHandler {
                id: tap

                enabled: row.available
                gesturePolicy: TapHandler.ReleaseWithinBounds
                onTapped: root.chosen(row.index)
            }
            KeyTarget {
                id: keyArea

                enabled: row.available
                stepping: true
                onActivated: root.chosen(row.index)
                // Up and down move along the menu; right opens a submenu.
                onStepped: (direction, vertical) => {
                    if (vertical)
                        root.focusRow(row.index, -direction)
                    else if (direction > 0 && row.modelData.more)
                        root.chosen(row.index)
                }
            }
            Accessible.role: Accessible.MenuItem
            Accessible.name: row.modelData.label
        }
    }
}
