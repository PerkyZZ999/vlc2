import QtQuick
import Vlc2.Ui
import "PanelData.js" as PanelData
import "DerivedSections.js" as DerivedSections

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

    function valueLabel(key, value) {
        return textOf(key, value)
    }

    // Which "Expand Settings" rows are open, by section slug.
    property var openSections: ({})

    function sectionData(name) {
        return (PanelData.sections[kind] ?? {})[name] ?? (DerivedSections[kind] ?? {})[name]
    }

    function toggleSection(name) {
        if (!name || !sectionData(name))
            return
        const next = Object.assign({}, openSections)
        next[name] = !next[name]
        openSections = next
    }

    // Closed rows as Figma draws them. An open section replaces its row with the
    // component set ("Video - Essential" and the rest) and pushes what follows down.
    readonly property var rows: {
        const open = openSections
        const current = values
        const available = Object.assign({}, PanelData.sections[kind] ?? {}, DerivedSections[kind] ?? {})
        const out = []
        let shift = 0
        for (const item of panel.items) {
            const section = item.type === "expander" ? available[item.section] : null
            if (section && open[item.section]) {
                out.push({ type: "back", x: item.x, y: item.y + shift, w: item.w, h: section.height })
                out.push(place({
                    type: "expander", section: item.section, x: 0, y: 0, w: item.w, h: 48,
                    text: section.collapse.text, chevron: section.collapse.chevron,
                }, item.x, item.y + shift))
                for (const child of section.items)
                    out.push(withValue(place(child, item.x, item.y + shift), current))
                shift += section.height - item.h
            } else {
                out.push(place(item, 0, shift))
            }
        }
        return out
    }

    // The drawn value caption follows the live slider once the row has a value.
    function withValue(item, current) {
        if (!item.valueText || !item.key)
            return item
        const live = textOf(item.key, current[item.key])
        if (live === undefined)
            return item
        item.valueText = Object.assign({}, item.valueText, { text: live })
        return item
    }

    // Copies `item` (and nested boxes) `dx`/`dy` further down the panel.
    function place(item, dx, dy) {
        const copy = {}
        for (const key in item) {
            const value = item[key]
            if (Array.isArray(value))
                copy[key] = value.map(part => part && typeof part === "object" ? place(part, dx, dy) : part)
            else if (value && typeof value === "object")
                copy[key] = place(value, dx, dy)
            else
                copy[key] = value
        }
        if (typeof copy.x === "number")
            copy.x += dx
        if (typeof copy.y === "number")
            copy.y += dy
        return copy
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
        contentHeight: root.rows.reduce((bottom, item) => Math.max(bottom, item.y + (item.h ?? 0)), 0) + 30
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        PanelItems {
            panel: root
            model: root.rows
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
