import QtQuick
import Vlc2.Ui

// How menus, dropdowns and dialogs appear (D-030): a quick fade while growing
// from 96 %, decelerating.
Transition {
    ParallelAnimation {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.motionFast; easing.type: Easing.OutCubic }
        NumberAnimation { property: "scale"; from: 0.96; to: 1; duration: Theme.motionFast; easing.type: Easing.OutCubic }
    }
}
