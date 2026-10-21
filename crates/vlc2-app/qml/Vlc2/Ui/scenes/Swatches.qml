pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Smoke scene: theme colours as 20x20 squares (checks the screenshot path end to end).
Row {
    Repeater {
        model: [Theme.bgB2, Theme.bgA3, Theme.accentMain, Theme.fg1]
        Rectangle { required property string modelData; width: 20; height: 20; color: modelData }
    }
}
