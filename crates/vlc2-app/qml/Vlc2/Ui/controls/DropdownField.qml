import QtQuick
import Vlc2.Ui

// The closed Figma `Dropdown` (2372:8301): a well showing the value and a chevron; pressing it
// drops the options over it (DropdownMenu). Without options it shows `value` and cannot open.
RoundRect {
    id: root

    property list<string> options
    property string value
    property string accessibleName

    signal chosen(string option)

    readonly property bool opens: enabled && options.length > 0

    function open() {
        if (opens)
            menu.open()
    }

    radius: 6
    color: Theme.bgB2
    Accessible.role: Accessible.ComboBox
    Accessible.name: accessibleName
    Accessible.description: value

    DropdownMenu {
        id: menu

        width: root.width
        rowHeight: root.height - 4
        options: root.options
        current: root.value
        onChosen: option => root.chosen(option)
    }
    HoverHandler { id: hover; enabled: root.opens }
    TapHandler {
        id: tap

        enabled: root.opens
        onTapped: menu.open()
    }
    KeyTarget { enabled: root.opens; onActivated: menu.open() }
    RoundRect {
        x: 2
        y: 2
        width: parent.width - 4
        height: parent.height - 4
        radius: 4
        color: tap.pressed ? Theme.pressBack : hover.hovered ? Theme.hoverBack : Theme.bgA4

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }

        UiText {
            x: 14
            y: 7.5
            width: Math.min(implicitWidth, parent.width - 62)
            text: root.value
            color: Theme.fgA2
            elide: Text.ElideRight
            font.pixelSize: 14
        }
        Icon { x: parent.width - 38; y: 4; name: "chevron-down" }
    }
}
