import QtQuick
import Vlc2.Ui
import vlc2_app

// "Open Disc", after VLC 3 (D-056), in the layout of "Open network stream" (6216:13614):
// the disc type, then the drive udisks reports. `accepted` carries the URL that plays it.
DialogFrame {
    id: root

    readonly property list<string> types: [qsTr("DVD"), qsTr("Blu-ray"), qsTr("Audio CD")]
    property int kind: 0
    property list<var> drives
    // "Default optical drive" (Settings, Playback), by name; "-" for the first one found.
    property string preferred: "-"
    property string device: drives.length > 0 ? drives[0].device : ""
    readonly property string driveName: drives.find(d => d.device === device)?.name ?? ""
    readonly property string url: device !== "" ? AppContext.discUrl(kind, device) : ""

    signal accepted(string url)

    // The preferred drive when it is there, otherwise the first.
    function pick(found) {
        return (found.find(d => d.name === preferred) ?? found[0])?.device ?? ""
    }

    function refresh() {
        drives = JSON.parse(AppContext.discDrives())
        device = pick(drives)
    }

    implicitWidth: 1048
    implicitHeight: 440
    title: qsTr("Open Disc")
    Component.onCompleted: refresh()

    UiText {
        x: 20
        y: 22
        lineHeight: 28
        text: qsTr("Disc Type")
        color: Theme.fg2
        font.pixelSize: 16
    }

    UiText {
        x: 20
        y: 55
        lineHeight: 25
        text: qsTr("Plays from the first title or track.")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    SegmentedControl {
        x: 20
        y: 100
        width: root.width - 40
        height: 37
        options: root.types
        currentIndex: root.kind
        onSelected: index => root.kind = index
    }

    RoundRect {
        x: 20
        y: 156.5
        width: root.width - 40
        height: 1
        color: Theme.dividerDim
    }

    UiText {
        x: 20
        y: 177
        lineHeight: 28
        text: qsTr("Disc Device")
        color: Theme.fg2
        font.pixelSize: 16
    }

    UiText {
        x: 20
        y: 210
        lineHeight: 25
        text: qsTr("The drive the disc is in.")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    DropdownField {
        id: driveField

        x: 20
        y: 255
        width: root.width - 40
        height: 37
        accessibleName: qsTr("Disc Device")
        options: root.drives.map(d => d.name)
        value: root.driveName !== "" ? root.driveName : qsTr("No disc drive found")
        onChosen: name => root.device = root.drives.find(d => d.name === name).device
    }

    TextButton {
        x: 20
        y: root.height - 50 - 52
        text: qsTr("Cancel")
        onClicked: root.closeRequested()
    }

    TextButton {
        x: root.width - 120
        y: root.height - 50 - 52
        primary: true
        enabled: root.url !== ""
        text: qsTr("Play")
        onClicked: root.accepted(root.url)
    }
}
