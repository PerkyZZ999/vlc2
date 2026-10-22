import QtQuick
import Vlc2.Ui
import vlc2_app

// "Open Capture Device", after VLC 3 (D-057), in the layout of "Open network stream"
// (6216:13614): a V4L2 camera and a PipeWire audio source, either one "None".
// `accepted` carries what plays them: `{url, options}`.
DialogFrame {
    id: root

    property list<var> cameras
    property list<var> microphones
    property string video: cameras.length > 0 ? cameras[0].id : ""
    property string audio
    // JSON `{url, options}`; an empty url when nothing is chosen.
    readonly property string opening: AppContext.captureOpen(video, audio)
    readonly property string none: qsTr("None")

    signal accepted(var entry)

    function refresh() {
        const devices = JSON.parse(AppContext.captureDevices())
        cameras = devices.video
        microphones = devices.audio
        video = cameras.length > 0 ? cameras[0].id : ""
        audio = ""
    }

    function nameOf(devices, id) {
        const device = Array.from(devices).find(d => d.id === id)
        return device ? device.name : none
    }

    function idOf(devices, name) {
        const device = Array.from(devices).find(d => d.name === name)
        return device ? device.id : ""
    }

    implicitWidth: 1048
    implicitHeight: 440
    title: qsTr("Open Capture Device")
    Component.onCompleted: refresh()

    UiText {
        x: 20
        y: 22
        lineHeight: 28
        text: qsTr("Video Device")
        color: Theme.fg2
        font.pixelSize: 16
    }

    UiText {
        x: 20
        y: 55
        lineHeight: 25
        text: qsTr("The camera or other video input to show.")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    DropdownField {
        x: 20
        y: 100
        width: root.width - 40
        height: 37
        accessibleName: qsTr("Video Device")
        options: [root.none].concat(Array.from(root.cameras).map(d => d.name))
        value: root.nameOf(root.cameras, root.video)
        onChosen: name => root.video = root.idOf(root.cameras, name)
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
        text: qsTr("Audio Device")
        color: Theme.fg2
        font.pixelSize: 16
    }

    UiText {
        x: 20
        y: 210
        lineHeight: 25
        text: qsTr("The microphone or other sound input to play with it.")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    DropdownField {
        x: 20
        y: 255
        width: root.width - 40
        height: 37
        accessibleName: qsTr("Audio Device")
        options: [root.none].concat(Array.from(root.microphones).map(d => d.name))
        value: root.nameOf(root.microphones, root.audio)
        onChosen: name => root.audio = root.idOf(root.microphones, name)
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
        enabled: JSON.parse(root.opening).url !== ""
        text: qsTr("Play")
        onClicked: {
            const opening = JSON.parse(root.opening)
            root.accepted(opening.options !== "" ? opening : opening.url)
        }
    }
}
