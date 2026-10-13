import QtQuick
import Vlc2.Ui

// The equalizer of the Audio settings (Figma `EQ` 3178:16770): a caption that
// opens or closes it and, open, a vertical slider per band with its frequency and gain.
// `bands` are `{ label, value, x, level }`, level 0 (bottom) to 1 (top).
Item {
    id: root

    property string caption
    property bool open: true
    property var bands: []
    // Tick positions down a track, as Figma places them.
    property var ticks: []

    signal toggleRequested()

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
            readonly property real thumbY: (1 - modelData.level) * (track.height - 8)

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
                    text: band.modelData.value
                    color: Theme.fgA2
                    font.pixelSize: 12
                }
            }
        }
    }
}
