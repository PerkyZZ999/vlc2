import QtQuick
import Vlc2.Ui

// How they leave: a shorter fade, accelerating.
Transition {
    NumberAnimation { property: "opacity"; from: 1; to: 0; duration: Theme.motionFast * 0.75; easing.type: Easing.InCubic }
}
