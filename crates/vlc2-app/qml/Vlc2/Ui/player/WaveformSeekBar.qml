pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "SliderKeys.js" as SliderKeys

// Seek bar of the music control bar (Figma "Controls" 491:1780, variant
// "music"): one bar per 5 px showing the loudness there, the played ones in
// accent, and a 4 px handle taking the slot at the playback position.
Item {
    id: root

    property real value: 0
    // Fraction of the bar per arrow key. The control bar sets this from the short skip.
    property real step: 0.05
    // Loudness per bar, 0..1; resampled to the number of bars that fit.
    property list<real> peaks
    // Why there are no peaks (W-030), told by the hover tip; empty when there is nothing to say.
    property string note: ""
    readonly property real shown: drag.pressed ? drag.fraction : Math.max(0, Math.min(1, value))
    readonly property int slots: Math.max(1, Math.floor((width - 21) / 5))
    readonly property int handleSlot: Math.round(shown * (slots - 1))

    signal seekRequested(real fraction)

    implicitWidth: 400
    implicitHeight: 28

    RoundRect {
        anchors.fill: parent
        radius: 6
        color: Theme.bgB2
    }

    Repeater {
        model: root.slots

        Rectangle {
            required property int index
            readonly property bool handle: index === root.handleSlot
            // Bars are 2..14 px tall in steps of 2; the handle shifts later bars by 2 px.
            readonly property real peak: root.peaks.length > 0 ? root.peaks[Math.floor((index - (index > root.handleSlot ? 1 : 0)) * root.peaks.length / Math.max(1, root.slots - 1))] ?? 0 : 0

            x: 6 + index * 5 + (index > root.handleSlot ? 2 : 0)
            width: handle ? 4 : 2
            height: handle ? root.height - 4 : Math.max(2, Math.round(peak * 7) * 2)
            y: (root.height - height) / 2
            radius: height > 2 ? width / 2 : 0
            color: handle ? Theme.accentMain : index < root.handleSlot ? Theme.accentDim : Theme.fgA4
        }
    }

    MouseArea {
        id: drag

        readonly property real fraction: Math.max(0, Math.min(1, (mouseX - 8) / ((root.slots - 1) * 5)))

        anchors.fill: parent
        onPressed: root.seekRequested(fraction)
        onPositionChanged: root.seekRequested(fraction)
    }

    HoverTip {
        text: root.note
        suppressed: drag.pressed
    }

    KeyTarget {
        stepping: true
        horizontal: true
        onStepped: direction => root.seekRequested(SliderKeys.moved(root.value, direction, root.step, 0, 1))
    }

    Accessible.role: Accessible.Slider
    Accessible.name: qsTr("Position")
}
