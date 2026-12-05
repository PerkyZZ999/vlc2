pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Not in Figma: a read-only sheet of titled sections of label / value rows in the
// shell of the Figma dialogs (D-029): file properties, folder and playlist info, About.
// `sections` is [{ title, rows: [[label, value], …] }]; rows without a value are left out.
DialogFrame {
    id: root

    property var sections: []
    // Shown while there are no sections yet.
    property string placeholder

    implicitWidth: 640
    implicitHeight: 560

    UiText {
        x: 20
        y: 20
        visible: root.sections.length === 0
        text: root.placeholder
        color: Theme.fgA3
        font.pixelSize: 14
    }

    Flickable {
        x: 20
        y: 12
        width: root.width - 40
        height: root.height - 50 - 24
        contentHeight: column.height
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: column

            width: parent.width
            spacing: 6

            Repeater {
                model: root.sections

                Column {
                    id: section

                    required property var modelData

                    width: parent.width
                    topPadding: 8

                    UiText {
                        height: 32
                        lineHeight: 24
                        text: section.modelData.title
                        textFormat: Text.PlainText
                        color: Theme.fg2
                        font.pixelSize: 16
                        font.weight: Font.Medium
                    }
                    Repeater {
                        model: section.modelData.rows.filter(row => row[1] !== "")

                        Item {
                            id: row

                            // [label, value]
                            required property list<string> modelData

                            width: section.width
                            height: 28

                            UiText {
                                text: row.modelData[0]
                                textFormat: Text.PlainText
                                color: Theme.fgA3
                                font.pixelSize: 14
                            }
                            UiText {
                                x: 140
                                width: Math.min(implicitWidth, row.width - x)
                                text: row.modelData[1]
                                textFormat: Text.PlainText
                                color: Theme.fgA1
                                elide: Text.ElideMiddle
                                font.pixelSize: 14
                            }
                        }
                    }
                }
            }
        }
    }
}
