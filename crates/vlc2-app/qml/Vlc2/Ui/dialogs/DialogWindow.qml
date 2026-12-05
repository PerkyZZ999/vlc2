import QtQuick
import "../primitives/Reveal.js" as Reveal

// A frameless dialog over the main window (the Figma dialogs draw their own frame and title
// bar). It loads `form` while it shows, keeps the focused field in view, and moves or closes
// when the form asks (`moveRequested`, `closeRequested`).
Window {
    id: dialog

    property alias form: loader.sourceComponent
    readonly property alias item: loader.item
    property bool modal: true
    // Whether showing it also activates it.
    property bool activates: true

    signal loaded()

    flags: Qt.Dialog | Qt.FramelessWindowHint
    modality: modal ? Qt.ApplicationModal : Qt.NonModal
    color: "transparent"
    onVisibleChanged: if (visible && activates) requestActivate()
    onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

    Loader {
        id: loader

        anchors.fill: parent
        active: dialog.visible
        focus: true
        onLoaded: dialog.loaded()
    }
    Connections {
        target: loader.item
        ignoreUnknownSignals: true

        function onMoveRequested() { dialog.startSystemMove() }
        function onCloseRequested() { dialog.close() }
    }
}
