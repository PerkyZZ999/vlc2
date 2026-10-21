pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Text box of the Figma dialogs ("Frame 86" in 6216:13614): dark well with a
// 2 px inner border. `multiline` grows it into a text area.
FocusScope {
    id: root

    property alias text: edit.text
    property string placeholder
    property bool multiline: false

    signal accepted()

    implicitWidth: 300
    implicitHeight: 37

    RoundRect {
        anchors.fill: parent
        radius: 6
        color: Theme.bgB2
        borderWidth: 2
        borderColor: edit.activeFocus ? Theme.accentDim : Theme.bgA3Transparent
    }

    UiText {
        x: 14
        y: 10
        visible: edit.text === ""
        text: root.placeholder
        color: Theme.fgA4
        font.pixelSize: 14
    }

    TextEdit {
        id: edit

        x: 14
        y: 10
        width: root.width - 32
        height: root.height - 18
        clip: true
        focus: true
        activeFocusOnTab: true
        color: Theme.fg2
        selectionColor: Theme.bgAccentBright
        selectedTextColor: Theme.fg1
        font.family: Theme.fontFamily
        font.pixelSize: 14
        wrapMode: root.multiline ? TextEdit.WrapAnywhere : TextEdit.NoWrap
        cursorDelegate: Rectangle {
            width: 1
            color: Theme.accentMain
            visible: edit.cursorVisible
        }
        Keys.onTabPressed: nextItemInFocusChain().forceActiveFocus(Qt.TabFocusReason)
        Keys.onBacktabPressed: nextItemInFocusChain(false).forceActiveFocus(Qt.BacktabFocusReason)
        Keys.onReturnPressed: event => {
            if (root.multiline)
                event.accepted = false
            else
                root.accepted()
        }
    }
}
