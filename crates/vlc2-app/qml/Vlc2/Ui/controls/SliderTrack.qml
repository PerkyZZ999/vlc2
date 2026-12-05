import QtQuick
import Vlc2.Ui

// The track of a settings slider (the Settings window's rows and the player's panels): the well,
// the fill from the start or the centre, the ticks and the thumb. The mouse drags it and the
// arrow keys step it by 5 %; `moved` gives the new position.
Item {
    id: track

    // 0 to 1.
    required property real value
    // x of each tick.
    property list<real> ticks
    // The fill runs from the middle (a delay of 0, say).
    property bool centred
    // The fill's width past the thumb's position.
    property real fillExtra: 2
    // How far the keyboard focus ring reaches above and below the well.
    property real keyOutset: 4
    property alias preventStealing: drag.preventStealing

    readonly property real travel: width - 8
    readonly property real position: drag.pressed ? drag.fraction : value
    readonly property real origin: centred ? 0.5 : 0

    signal moved(real fraction)

    height: 16
    Accessible.role: Accessible.Slider

    RoundRect {
        width: parent.width
        height: 16
        radius: 6
        color: Theme.bgB2

        RoundRect {
            x: Math.min(track.position, track.origin) * track.travel + (track.centred ? 4 : 2)
            y: 2
            width: Math.abs(track.position - track.origin) * track.travel + (track.centred ? 0 : track.fillExtra)
            height: 12
            radius: 4
            color: Theme.bgAccentBright
        }
        Repeater {
            model: track.ticks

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
            x: track.position * track.travel
            y: -4
            width: 8
            height: 24
            radius: 4
            color: Theme.accentDim
        }
    }
    MouseArea {
        id: drag

        readonly property real fraction: Math.max(0, Math.min(1, (mouseX - 4) / track.travel))

        y: -4
        width: parent.width
        height: 24
        onReleased: track.moved(fraction)
    }
    KeyTarget {
        stepping: true
        anchors.fill: undefined
        y: -track.keyOutset
        width: parent.width
        height: 16 + 2 * track.keyOutset
        onStepped: direction => track.moved(Math.max(0, Math.min(1, track.position + direction * 0.05)))
    }
}
