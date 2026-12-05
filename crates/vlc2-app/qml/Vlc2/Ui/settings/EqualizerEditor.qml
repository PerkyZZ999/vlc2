pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "Equalizer.js" as Equalizer

// The equalizer of the Audio settings (Figma `EQ` 3178:16770): a caption that
// opens or closes it and, open, a vertical slider per band with its frequency and gain.
// `bands` are `{ label, value, x, level }`, level 0 (bottom) to 1 (top), as
// Figma draws them; a band the user moved shows its own level and gain.
Item {
    id: root

    property string caption
    property bool open: true
    property var bands: []
    // Tick positions down a track, as Figma places them.
    property list<real> ticks

    // Stored level of a band, or undefined for Figma's.
    property var levelOf: label => undefined

    signal toggleRequested()
    signal levelChanged(string label, real level)

    RoundRect {
        anchors.fill: parent
        radius: 2
        color: Theme.bgA4
    }

    Item {
        x: (root.width - width) / 2
        y: 6
        width: captionText.width + 34
        height: 24

        UiText {
            id: captionText

            y: 3.5
            text: root.caption
            color: Theme.fgA2
            font.pixelSize: 14
        }
        Icon { x: parent.width - 24; name: root.open ? "chevron-down" : "chevron-right" }
        TapHandler { onTapped: root.toggleRequested() }
        Accessible.role: Accessible.Button
        Accessible.name: root.caption
    }

    Repeater {
        model: root.bands

        Item {
            id: band

            required property var modelData
            readonly property var stored: root.levelOf(modelData.label)
            readonly property bool moved: drag.pressed || stored !== undefined
            readonly property real level: drag.pressed ? drag.fraction : stored ?? modelData.level
            readonly property real thumbY: (1 - level) * (track.height - 8)

            x: modelData.x
            y: 54
            width: 60
            height: 415

            RoundRect {
                id: track

                x: 22
                width: 16
                height: 320
                radius: 6
                color: Theme.bgB2

                RoundRect {
                    x: 2
                    y: band.thumbY + 4
                    width: 12
                    height: track.height - 2 - y
                    radius: 4
                    color: Theme.bgAccentBright
                }
                Repeater {
                    model: root.ticks

                    Rectangle {
                        required property real modelData

                        x: 5
                        y: modelData - 1
                        width: 6
                        height: 2
                        color: Theme.sliderTick
                    }
                }
                RoundRect {
                    x: -4
                    y: band.thumbY
                    width: 24
                    height: 8
                    radius: 4
                    color: Theme.accentDim
                }
            }
            MouseArea {
                id: drag

                readonly property real fraction: 1 - Math.max(0, Math.min(1, (mouseY - 4) / (track.height - 8)))

                x: 18
                width: 24
                height: track.height
                preventStealing: true
                onReleased: root.levelChanged(band.modelData.label, fraction)
                Accessible.role: Accessible.Slider
                Accessible.name: band.modelData.label
            }
            KeyTarget {
                stepping: true
                anchors.fill: undefined
                x: 18
                width: 24
                height: track.height
                onStepped: direction => root.levelChanged(band.modelData.label, Math.max(0, Math.min(1, band.level + direction * 0.025)))
            }
            UiText {
                y: 353
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: band.modelData.label
                color: Theme.fgA3
                font.pixelSize: 14
            }
            RoundRect {
                y: 383
                width: parent.width
                height: 32
                radius: 6
                color: Theme.bgB2

                UiText {
                    y: 8.5
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: band.moved ? qsTr("%1 dB").arg(Equalizer.gain(band.level).toFixed(1)) : band.modelData.value
                    color: Theme.fgA2
                    font.pixelSize: 12
                }
            }
        }
    }
}
