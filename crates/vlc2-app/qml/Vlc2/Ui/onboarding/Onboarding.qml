pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import Vlc2.Ui

// Figma "Onboarding" (1899:3055, 1902:3670 and its eight accent variants,
// 1902:6770): a welcome page that asks for a media folder, a page to pick the
// theme and accent over a small live player, and the basic shortcuts.
Item {
    id: root

    // 0 welcome, 1 theme and colour, 2 shortcuts
    property int page: 0
    property string folder: "~/Videos"
    // 0 dark, 1 light, 2 system
    property int theme: 0
    // The preview: a `PlayerScreen` drawn at 55 %.
    default property alias preview: stage.data

    signal browseRequested()

    // The folder dialog's answer (a file:// URL) as the folder; an empty answer keeps the folder.
    function chooseFolder(url) {
        const path = decodeURIComponent(url.toString().replace(/^file:\/\//, ""))
        if (path !== "")
            folder = path
    }
    signal themeChosen(int theme)
    signal accentChosen(int accent)
    signal finished()

    implicitWidth: 1090
    implicitHeight: 759

    component Caption: UiText {
        lineHeight: 42
        color: Theme.fgA1
        font.pixelSize: 24
    }
    component StepButton: TextButton {
        id: step

        y: 671
        // Figma: 16 px semibold on the accent for the way forward, on BG/A3 for the way back.
        contentItem: Item {
            UiText {
                x: (parent.width - width) / 2
                y: 6.5
                text: step.text
                color: step.primary ? Theme.fgB1 : Theme.fgA2
                font.pixelSize: 16
                font.weight: Font.DemiBold
            }
        }
        background: RoundRect {
            radius: 6
            color: step.primary ? Theme.accentMain : Theme.bgA3
            borderWidth: step.visualFocus ? 1 : 0
            borderColor: Theme.fg1
        }
    }

    RoundRect {
        anchors.fill: parent
        radius: 14
        color: Theme.bgB1Transparent
    }

    // Welcome
    Item {
        anchors.fill: parent
        visible: root.page === 0

        Icon { x: 475; y: 116; width: 141; height: 141; name: "vlc" }
        UiText {
            x: 417
            y: 286
            text: qsTr("Welcome to VLC!")
            color: Theme.fg1
            font.pixelSize: 32
            font.weight: Font.Light
        }
        UiText {
            x: 248
            y: 362
            width: 595
            wrap: true
            lineHeight: 28
            text: qsTr("VLC is a free and open source cross-platform multimedia player and framework that plays most multimedia files as well as DVDs, Audio CDs, VCDs, and various streaming protocols.")
            color: Theme.fgA1
            font.pixelSize: 16
            font.weight: Font.Light
        }
        UiText {
            x: 248
            y: 500
            text: qsTr("Choose a Media Folder to get started with")
            color: Theme.fgA2
            font.pixelSize: 14
        }
        RoundRect {
            x: 248
            y: 533
            width: 471
            height: 36
            radius: 6
            color: Theme.bgB2
            borderWidth: 2
            borderColor: Theme.bgA4

            UiText {
                x: 14
                y: 4
                width: Math.min(implicitWidth, parent.width - 28)
                lineHeight: 28
                text: root.folder
                color: Theme.fg2
                elide: Text.ElideMiddle
                font.pixelSize: 16
            }
        }
        RoundRect {
            x: 729
            y: 533.5
            width: 114
            height: 35
            radius: 6
            color: browseHover.hovered ? Theme.bgA1 : Theme.bgA3

            UiText {
                x: 28.5
                y: 8
                text: qsTr("Browse")
                color: Theme.fgA2
                font.pixelSize: 16
            }
            HoverHandler { id: browseHover }
            TapHandler { onTapped: root.browseRequested() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Browse")
        }
    }

    // Theme and colour
    Item {
        anchors.fill: parent
        visible: root.page === 1

        Rectangle {
            x: 17
            y: 19
            width: 1056
            height: 594
            color: Theme.bgB2
            clip: true

            Item {
                id: stage

                width: 1920
                height: 1080
                scale: 0.55
                transformOrigin: Item.TopLeft
                enabled: false
            }
            // The page's own content sits over the preview's video area.
            Rectangle {
                y: 22
                width: parent.width
                height: 542
                color: Theme.bgB2
            }
        }
        Caption {
            x: 329
            y: 173
            text: qsTr("Select your preferred theme and color.")
            font.weight: Font.Light
        }

        Repeater {
            model: [
                { label: qsTr("Light"), fill: Theme.swatchLight },
                { label: qsTr("Dark"), fill: Theme.swatchDark },
                { label: qsTr("System"), fill: Theme.swatchLight },
            ]

            Item {
                id: choice

                required property var modelData
                required property int index
                // Figma lists Light, Dark, System; the setting counts Dark, Light, System.
                readonly property int value: [1, 0, 2][index]

                x: 331 + index * 156
                y: 286
                width: 116
                height: 157

                RoundRect {
                    x: -4
                    y: -4
                    width: 124
                    height: 124
                    radius: 23
                    color: "transparent"
                    borderWidth: 4
                    borderColor: Theme.accentMain
                    visible: root.theme === choice.value
                }
                RoundRect {
                    x: 8
                    y: 8
                    width: 100
                    height: 100
                    radius: 12
                    color: choice.modelData.fill
                }
                // "System": the dark half, left of Figma's diagonal.
                Shape {
                    x: 8
                    y: 8
                    visible: choice.value === 2
                    preferredRendererType: Shape.CurveRenderer

                    ShapePath {
                        strokeWidth: -1
                        fillColor: Theme.swatchDark

                        PathSvg { path: "M12 0 L16 0 L76 100 L12 100 A12 12 0 0 1 0 88 L0 12 A12 12 0 0 1 12 0 Z" }
                    }
                }
                UiText {
                    y: 138
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: choice.modelData.label
                    color: Theme.fgA2
                    font.pixelSize: 16
                    font.weight: Font.Light
                }
                TapHandler { onTapped: root.themeChosen(choice.value) }
                Accessible.role: Accessible.RadioButton
                Accessible.name: choice.modelData.label
            }
        }

        Repeater {
            model: Theme.accents

            Item {
                id: dot

                required property string modelData
                required property int index
                readonly property bool current: index === Theme.accent

                x: 41 + index * 80
                y: 655
                width: 64
                height: 64
                opacity: current ? 1 : 0.5

                Rectangle {
                    anchors.fill: parent
                    radius: 32
                    color: "transparent"
                    border.width: 4
                    border.color: Qt.alpha(dot.modelData, 0.3)
                    visible: dot.current
                    antialiasing: true
                }
                Rectangle {
                    x: 12
                    y: 12
                    width: 40
                    height: 40
                    radius: 20
                    color: dot.modelData
                    antialiasing: true
                }
                TapHandler { onTapped: root.accentChosen(dot.index) }
                Accessible.role: Accessible.RadioButton
                Accessible.name: qsTr("Accent %1").arg(dot.index + 1)
            }
        }
    }

    // Shortcuts
    Item {
        anchors.fill: parent
        visible: root.page === 2

        component Key: Item {
            property alias text: glyph.text

            width: glyph.implicitWidth + (text.length > 1 || "VBFQLSR".includes(text) ? 46 : 30)
            height: 42

            // Figma: a hard 6 px shadow under the cap.
            RoundRect {
                y: 6
                width: parent.width
                height: parent.height
                radius: 12
                color: Theme.keyShadow
            }
            RoundRect {
                anchors.fill: parent
                radius: 12
                color: Theme.bgA3
                borderWidth: 3
                borderColor: Theme.dividerBright
            }
            UiText {
                id: glyph

                x: (parent.width - width) / 2
                y: 7
                lineHeight: 28
                color: Theme.fg1
                font.pixelSize: 16
                font.weight: Font.Light
            }
        }

        Caption { x: 341; y: 60; text: qsTr("Learn the basic keyboard shortcuts.") }

        Repeater {
            model: [
                { label: qsTr("Play / Pause"), keys: ["Space"] },
                { label: qsTr("Seek Backward / Forward"), keys: ["←", "/", "→"] },
                { label: qsTr("Previous / Next Item"), keys: ["<", "/", ">"] },
                { label: qsTr("Previous / Next Frame"), keys: [",", "/", "."] },
                { label: qsTr("Cycle Subtitle Track"), keys: ["V"] },
                { label: qsTr("Cycle Audio Track"), keys: ["B"] },
                { label: qsTr("Toggle Fullscreen"), keys: ["F"] },
                { label: qsTr("Increase / Decrease Volume"), keys: ["↑", "/", "↓"] },
                { label: qsTr("Show / Hide Queue"), keys: ["Q"] },
                { label: qsTr("Show / Hide File Browser"), keys: ["L"] },
                { label: qsTr("Take a Snapshot"), keys: ["SHIFT", "S"] },
                { label: qsTr("Record"), keys: ["SHIFT", "R"] },
            ]

            Item {
                id: entry

                required property var modelData
                required property int index

                x: index < 6 ? 62 : 605
                y: 154 + (index % 6) * 82

                UiText {
                    y: 7
                    lineHeight: 28
                    text: entry.modelData.label
                    color: Theme.fgA1
                    font.pixelSize: 16
                    font.weight: Font.Light
                }
                Row {
                    x: 240
                    // Combinations ("SHIFT" "S") sit 4 px apart, alternatives 10 px around their slash.
                    spacing: entry.modelData.keys.includes("/") ? 10 : 4

                    Repeater {
                        model: entry.modelData.keys

                        Loader {
                            id: keyCap

                            required property string modelData

                            sourceComponent: modelData === "/" ? slash : cap

                            Component {
                                id: cap

                                Key { text: keyCap.modelData }
                            }
                            Component {
                                id: slash

                                UiText {
                                    y: 7
                                    lineHeight: 28
                                    text: "/"
                                    color: Theme.fgA1
                                    font.pixelSize: 16
                                    font.weight: Font.Light
                                }
                            }
                        }
                    }
                }
            }
        }

        UiText {
            x: 62
            y: 671
            lineHeight: 28
            text: qsTr("Find the full list in the menu.")
            color: Theme.fgA3
            font.pixelSize: 16
        }
    }

    StepButton {
        x: 820
        visible: root.page > 0
        text: qsTr("Back")
        onClicked: root.page -= 1
    }
    StepButton {
        x: 928
        primary: true
        text: root.page === 2 ? qsTr("Finish") : qsTr("Next")
        onClicked: root.page === 2 ? root.finished() : root.page += 1
    }
}
