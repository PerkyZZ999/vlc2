pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// The settings' segmented control: a well of equal segments, the current one in the accent.
RoundRect {
    id: bar

    property list<string> options
    property int currentIndex

    signal selected(int index)

    readonly property real cell: (width - 4 - 2 * (options.length - 1)) / options.length

    radius: 6
    color: Theme.bgB2

    Repeater {
        model: bar.options

        RoundRect {
            id: segment

            required property string modelData
            required property int index
            readonly property bool current: index === bar.currentIndex
            readonly property bool hovered: segmentHover.hovered && !current

            x: 2 + index * (bar.cell + 2)
            y: 2
            width: bar.cell
            height: bar.height - 4
            radius: 4
            color: segmentTap.pressed && !current ? Theme.pressBack : hovered ? Theme.hoverBack : current ? Theme.bgAccentBright : Theme.bgA4

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }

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

                onTapped: bar.selected(segment.index)
            }
            KeyTarget { radius: 4; onActivated: bar.selected(segment.index) }
            Accessible.role: Accessible.RadioButton
            Accessible.name: segment.modelData
            Accessible.checked: segment.current
        }
    }
}
