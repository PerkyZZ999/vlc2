import QtQuick
import Vlc2.Ui

// Not in Figma: "Properties & Metadata" of a file (D-029), in the shell of the
// Figma dialogs. `info` is LibraryBridge.properties; empty while it is read.
DialogFrame {
    id: root

    property var info: ({})

    readonly property var sections: info.path ? [
        { title: qsTr("File"), rows: [
            [qsTr("Name"), info.path.substring(info.path.lastIndexOf("/") + 1)],
            [qsTr("Folder"), info.path.substring(0, info.path.lastIndexOf("/"))],
            [qsTr("Size"), bytes(info.size)],
            [qsTr("Modified"), info.modified ? Qt.formatDateTime(new Date(info.modified * 1000), "yyyy-MM-dd hh:mm") : ""],
        ] },
        { title: qsTr("Media"), rows: [
            [qsTr("Title"), info.title ?? ""],
            [qsTr("Artist"), info.artist ?? ""],
            [qsTr("Length"), clock(info.duration)],
            [qsTr("Format"), info.container ? info.container.toUpperCase() : qsTr("Cannot be read")],
            [qsTr("Last played"), info.lastPlayed ? Qt.formatDateTime(new Date(info.lastPlayed * 1000), "yyyy-MM-dd hh:mm") : qsTr("Never")],
        ] },
    ].concat(streamSections) : []
    readonly property var streamSections: (info.streams ?? []).map((stream, i, all) => {
        const sameKind = all.filter(s => s.kind === stream.kind)
        const name = ({ video: qsTr("Video"), audio: qsTr("Audio"), subtitle: qsTr("Subtitles") })[stream.kind]
        const parts = [stream.codec.toUpperCase()]
        if (stream.width)
            parts.push("%1 × %2".arg(stream.width).arg(stream.height))
        if (stream.fps)
            parts.push(qsTr("%1 fps").arg(Math.round(stream.fps * 1000) / 1000))
        if (stream.channels)
            parts.push(stream.channels === 1 ? qsTr("mono") : stream.channels === 2 ? qsTr("stereo") : qsTr("%1 channels").arg(stream.channels))
        if (stream.sampleRate)
            parts.push(qsTr("%1 kHz").arg(stream.sampleRate / 1000))
        return { title: sameKind.length > 1 ? "%1 %2".arg(name).arg(sameKind.indexOf(stream) + 1) : name, rows: [
            [qsTr("Codec"), parts.join(" · ")],
            [qsTr("Language"), stream.language ?? ""],
            [qsTr("Name"), stream.title ?? ""],
        ].filter(row => row[1] !== "") }
    })

    function bytes(size) {
        if (!size)
            return ""
        const units = [qsTr("bytes"), "KB", "MB", "GB", "TB"]
        const power = Math.min(units.length - 1, Math.floor(Math.log(size) / Math.log(1000)))
        return power === 0 ? "%1 %2".arg(size).arg(units[0]) : "%1 %2".arg((size / Math.pow(1000, power)).toFixed(1)).arg(units[power])
    }

    function clock(seconds) {
        if (!seconds)
            return ""
        const s = Math.round(seconds)
        const two = n => String(n).padStart(2, "0")
        return s >= 3600 ? "%1:%2:%3".arg(Math.floor(s / 3600)).arg(two(Math.floor(s / 60) % 60)).arg(two(s % 60))
            : "%1:%2".arg(Math.floor(s / 60)).arg(two(s % 60))
    }

    implicitWidth: 640
    implicitHeight: 560

    UiText {
        x: 20
        y: 20
        visible: !root.info.path
        text: qsTr("Reading the file…")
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
                        color: Theme.fg2
                        font.pixelSize: 16
                        font.weight: Font.Medium
                    }
                    Repeater {
                        model: section.modelData.rows.filter(row => row[1] !== "")

                        Item {
                            id: row

                            required property var modelData

                            width: section.width
                            height: 28

                            UiText {
                                text: row.modelData[0]
                                color: Theme.fgA3
                                font.pixelSize: 14
                            }
                            UiText {
                                x: 140
                                width: Math.min(implicitWidth, row.width - x)
                                text: row.modelData[1]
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
