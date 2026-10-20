import QtQuick
import Vlc2.Ui
import "PanelData.js" as PanelData

// The video, audio and subtitle settings panels of the control bar (Figma
// "Controls", variants 498:2937, 536:1059, 763:1958), drawn from what
// tools/figma-panels.py read: a scrolling list of rows under the tabs and a
// footer with the preset and the way to the full settings.
Item {
    id: root

    // "video", "audio" or "subtitle".
    property string kind: "video"
    readonly property var panel: PanelData.panels[kind] ?? PanelData.panels.video
    // What the user set, by item key; a key without a value shows Figma's. The owner
    // keeps it up to date from `changed`.
    property var values: ({})
    // Text of a field for its value, e.g. "-4.000 s"; undefined keeps Figma's.
    property var textOf: (key, value) => undefined

    // Text for one of Figma's captions that stands for a value, e.g. "4.0 semitones"; undefined keeps it.
    property var captionOf: text => undefined

    // Choices of a dropdown; without any it does not open.
    property var optionsOf: key => []
    // Temporarily unavailable actions, such as a test already playing.
    property var enabledOf: key => true

    signal tabRequested(string kind)
    signal changed(string key, var value)
    signal pressed(string key)

    function set(key, value) {
        changed(key, value)
    }

    implicitWidth: 400
    implicitHeight: 946

    // The scrolling part cannot be taller than the room above the footer.
    readonly property real footerY: height - (panel.height - panel.footerY)

    OverVideo {}

    RoundRect {
        anchors.fill: parent
        radius: 10
        color: Theme.overlay(Theme.bgB1Transparent)
    }

    Flickable {
        y: 51
        width: root.width
        height: root.footerY - y
        contentHeight: root.panel.items.reduce((bottom, item) => Math.max(bottom, item.y + (item.h ?? 0)), 0) + 30
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        PanelItems {
            panel: root
            model: root.panel.items
        }
    }

    RoundRect {
        y: root.footerY
        width: root.width
        height: root.height - y
        topRadius: 0
        bottomRadius: 10
        color: Theme.overlay(Theme.bgB1Transparent)

        PanelItems {
            panel: root
            originY: root.panel.footerY
            model: root.panel.footer
        }
    }

    PanelTabs {
        current: root.kind
        onRequested: kind => root.tabRequested(kind)
    }
}
