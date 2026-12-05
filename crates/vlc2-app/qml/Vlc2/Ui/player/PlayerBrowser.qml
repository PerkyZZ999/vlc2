pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "../icons/IconData.js" as IconData
import "../library/OpenGuard.js" as OpenGuard
import "../library/LibrarySections.js" as LibrarySections
import "BrowserGrid.js" as BrowserGrid

// The library beside the player (Figma `sidebar` 848:1996, as placed in
// "Player" 187:328 and "Player - Light" 2425:13624): the sections as icons,
// then a compact browser of the current one. Rows are
// `{ kind: "add" | "folder" | "playlist" | "artist" | "video" | "audio", title, watched?, progress?, thumbnail?, streams? }`
// (a playlist of streams shows the streaming icon);
// Home (variant "home" 1106:5633) adds `{ kind: "heading", title }` rows over
// its groups, whose rows carry `shelf` and are all drawn dim.
Item {
    id: root

    // "home", "videos", "music", "network", "playlists" or "recent".
    property string section: "videos"
    // Home is hidden when "Use the media library" is off.
    property bool home: true
    // Derived: Figma draws only the list. Two columns of small cards.
    property bool grid: false
    // In a folder below the section's top (the icon is then filled grey, not accent).
    property bool atRoot: true
    // The path shown in the header: one entry is a plain title, more are crumbs.
    property list<string> crumbs
    property bool canGoBack: false
    property bool canGoForward: false
    property bool sorted: false
    property var rows: []
    property int itemCount: rows.filter(row => row.kind !== "add").length
    // The search field replaces the item count while it is open.
    property bool searching: false
    property alias searchText: search.text

    signal sectionRequested(string section)
    signal addRequested()
    signal backRequested()
    signal forwardRequested()
    signal crumbRequested(int index)
    signal moreRequested(point position)
    signal openRequested()
    signal sortRequested(point position)
    signal viewRequested(point position)
    signal searchRequested()
    signal rowActivated(int index)
    signal rowMenuRequested(int index, point position)

    implicitWidth: 427
    onSearchingChanged: if (searching) search.forceActiveFocus()
    implicitHeight: 986

    OverVideo {}

    Rectangle {
        width: 50
        height: root.height
        color: Theme.browserNavBack

        Repeater {
            model: LibrarySections.visible([
                { section: "home", icon: "home", label: qsTr("Home") },
                { section: "videos", icon: "videos", label: qsTr("Videos") },
                { section: "music", icon: "songs", label: qsTr("Music") },
                { section: "network", icon: "streaming", label: qsTr("Network") },
                { section: "playlists", icon: "playlist", label: qsTr("Playlists") },
                { section: "recent", icon: "recent", label: qsTr("Recent") },
                { section: "", icon: "add", label: qsTr("Add item") },
            ], root.home)

            Item {
                id: entry

                required property var modelData
                required property int index
                readonly property bool current: modelData.section !== "" && modelData.section === root.section
                readonly property string iconState: !current ? "" : root.atRoot ? "-active" : "-selected"

                x: 9
                y: 8 + index * 46
                width: 32
                height: 32

                RoundRect {
                    anchors.fill: parent
                    radius: 4
                    color: navTap.pressed ? Theme.pressBack : navHover.hovered ? Theme.optionBack : Qt.alpha(Theme.optionBack, 0)

                    Behavior on color { ColorAnimation { duration: Theme.motionFast } }
                }
                Icon {
                    x: 4
                    y: 4
                    name: IconData.icons[entry.modelData.icon + entry.iconState] ? entry.modelData.icon + entry.iconState : entry.modelData.icon
                    scale: navTap.pressed ? Theme.pressScale : 1

                    Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
                }
                HoverHandler { id: navHover }
                TapHandler {
                    id: navTap

                    onTapped: entry.modelData.section ? root.sectionRequested(entry.modelData.section) : root.addRequested()
                }
                HoverTip { text: entry.modelData.label; suppressed: navTap.pressed }
                KeyTarget { radius: 4; walking: true; onActivated: entry.modelData.section ? root.sectionRequested(entry.modelData.section) : root.addRequested() }
                Accessible.role: Accessible.Button
                Accessible.name: entry.modelData.label
            }
        }
    }

    Rectangle {
        x: 50
        width: 377
        height: root.height
        color: Theme.browserBack
    }

    component Tool: Item {
        id: tool

        property string iconName
        property color color: Theme.fgA3
        property string name

        signal clicked()

        width: 24
        height: 24
        opacity: enabled ? 1 : 0.3

        Icon {
            anchors.fill: parent
            name: tool.iconName
            color: toolHover.hovered && tool.enabled ? Theme.lift(tool.color) : tool.color
            scale: toolTap.pressed ? Theme.pressScale : 1

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        }
        HoverHandler { id: toolHover }
        TapHandler {
            id: toolTap

            onTapped: tool.clicked()
        }
        HoverTip { text: tool.name; suppressed: toolTap.pressed }
        KeyTarget { radius: 4; onActivated: tool.clicked() }
        Accessible.role: Accessible.Button
        Accessible.name: tool.name
    }

    // Figma keeps "back" bright even at the top of a section.
    Tool { x: 70; y: 20; iconName: "arrow-left"; name: qsTr("Back"); color: Theme.fgA2; onClicked: if (root.canGoBack) root.backRequested() }
    Tool { x: 106; y: 20; iconName: "arrow-right"; name: qsTr("Forward"); color: Theme.fgA2; enabled: root.canGoForward; onClicked: root.forwardRequested() }

    UiText {
        x: 140
        y: 20
        lineHeight: 24
        visible: root.crumbs.length === 1
        text: root.crumbs[0] ?? ""
        color: Theme.fgA2
        font.pixelSize: 16
    }
    // Longer paths keep the last two folders: "... ▸ parent ▸ current".
    Row {
        x: 140
        y: 22.5
        visible: root.crumbs.length > 1
        spacing: 6

        Repeater {
            model: root.crumbs.length > 2 ? ["..."].concat(root.crumbs.slice(-2)) : root.crumbs

            Row {
                id: crumb

                required property string modelData
                required property int index
                readonly property bool last: index === (root.crumbs.length > 2 ? 2 : root.crumbs.length - 1)

                spacing: 6

                UiText {
                    readonly property color rest: crumb.last || crumb.modelData === "..." ? Theme.crumbDim : Theme.fgA2

                    text: crumb.modelData
                    color: crumbHover.hovered && !crumb.last ? Theme.lift(rest) : rest
                    font.pixelSize: 16

                    Behavior on color { ColorAnimation { duration: Theme.motionFast } }
                    HoverHandler { id: crumbHover; enabled: !crumb.last }
                    TapHandler { onTapped: root.crumbRequested(root.crumbs.length > 2 ? root.crumbs.length - 3 + crumb.index : crumb.index) }
                }
                UiText {
                    visible: !crumb.last
                    text: "\u25B6"
                    color: Theme.fgA4
                    font.pixelSize: 8
                    y: 5.5
                }
            }
        }
    }

    Tool { id: more; x: 347; y: 20; iconName: "more"; name: qsTr("More"); onClicked: root.moreRequested(more.mapToItem(null, 0, 28)) }
    Tool { x: 383; y: 20; iconName: "open"; name: qsTr("Open the library"); onClicked: root.openRequested() }

    UiText {
        x: 70
        y: 67.5
        visible: !root.searching
        text: root.itemCount === 1 ? qsTr("1 item") : qsTr("%1 items").arg(root.itemCount)
        color: Theme.fgA3
        font.pixelSize: 14
    }
    Tool { id: sort; x: 311; y: 64; iconName: root.sorted ? "sort-active" : "sort"; name: qsTr("Sort"); onClicked: root.sortRequested(sort.mapToItem(null, 0, 28)) }
    Tool { id: view; x: 347; y: 64; iconName: root.grid ? "grid" : "list"; name: qsTr("View"); onClicked: root.viewRequested(view.mapToItem(null, 0, 28)) }
    Tool { x: 383; y: 64; iconName: "search"; name: qsTr("Search"); color: root.searching ? Theme.accentMain : Theme.fgA3; onClicked: root.searchRequested() }

    // Not in Figma: the search box takes the place of the item count (derived, STATES.md).
    RoundRect {
        x: 70
        y: 60
        width: 230
        height: 32
        radius: 6
        visible: root.searching
        color: Theme.bgA5

        UiText {
            x: 12
            y: 7.5
            visible: search.text === ""
            text: qsTr("Search")
            color: Theme.fgA4
            font.pixelSize: 14
        }
        TextInput {
            id: search

            x: 12
            y: 7
            width: parent.width - 24
            clip: true
            color: Theme.fg2
            selectionColor: Theme.bgAccentBright
            selectedTextColor: Theme.fg1
            font.family: Theme.fontFamily
            font.pixelSize: 14
            Keys.onEscapePressed: root.searchRequested()
            Accessible.name: qsTr("Search")
        }
    }

    Rectangle {
        x: 70
        y: 105
        width: 337
        height: 1
        color: Theme.browserDivider
    }

    ListView {
        x: 70
        y: 106
        width: 337
        height: root.height - y
        clip: true
        topMargin: 19
        spacing: 10
        boundsBehavior: Flickable.StopAtBounds
        model: root.rows
        visible: !root.grid

        delegate: Item {
            id: row

            required property var modelData
            required property int index
            readonly property bool media: modelData.kind === "video" || modelData.kind === "audio"
            readonly property bool heading: modelData.kind === "heading"
            // A heading is 32 px with 15 px under it, and 30 px above it after a group.
            readonly property real gap: heading && index > 0 ? 20 : 0

            width: 337
            height: heading ? gap + 37 : 32

            HoverFill {
                radius: 4
                visible: !row.heading
                hover: Theme.optionBack
                hovered: rowHover.hovered
                pressed: rowTap.pressed
            }
            Item {
                y: row.gap
                width: 337
                height: 32
                visible: row.heading

                UiText {
                    y: 6.5
                    width: 303
                    text: row.modelData.title
                    color: rowHover.hovered ? Theme.lift(Theme.rowUnwatched) : Theme.rowUnwatched
                    elide: Text.ElideRight
                    font.pixelSize: 16

                    Behavior on color { ColorAnimation { duration: Theme.motionFast } }
                }
                Icon {
                    x: rowHover.hovered ? 317 : 313
                    y: 4
                    name: "chevron-right"

                    Behavior on x { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
                }
            }

            // Figma's 32 px icon boxes hold the 24 px icons.
            Icon {
                x: row.media ? 0 : 4
                y: row.media ? 0 : 4
                width: row.media ? 32 : 24
                height: row.media ? 32 : 24
                visible: !row.heading && (!row.media || !row.modelData.thumbnail)
                name: row.modelData.kind === "add" ? "add" : row.media ? "thumbnail" : row.modelData.streams ? "streaming" : row.modelData.kind
            }
            Item {
                width: 32
                height: 32
                visible: row.media && !!row.modelData.thumbnail
                Image {
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop
                    mipmap: true
                    source: row.modelData.thumbnail ?? ""
                }
                Rectangle {
                    y: 29
                    width: 32 * Math.min(1, row.modelData.progress ?? 0)
                    height: 3
                    color: Theme.accentMain
                }
            }
            UiText {
                x: 42
                y: 7.5
                width: 295
                visible: !row.heading
                text: row.modelData.title
                color: !row.modelData.shelf && (row.modelData.kind === "playlist" || row.media && !row.modelData.watched) ? Theme.rowUnwatched : Theme.rowWatched
                elide: Text.ElideRight
                font.pixelSize: 14
            }
            HoverHandler { id: rowHover }
            // Rows open on one click; the guard keeps a double-click from also opening what replaces them.
            TapHandler {
                id: rowTap

                onTapped: {
                    if (!OpenGuard.allows(Qt.styleHints.mouseDoubleClickInterval))
                        return
                    if (row.modelData.kind === "add")
                        root.addRequested()
                    else
                        root.rowActivated(row.index)
                }
            }
            KeyTarget { radius: 4; walking: true; onActivated: row.modelData.kind === "add" ? root.addRequested() : root.rowActivated(row.index) }
            TapHandler {
                acceptedButtons: Qt.RightButton
                onTapped: point => root.rowMenuRequested(row.index, row.mapToItem(null, point.position.x, point.position.y))
            }
            Accessible.role: row.heading ? Accessible.Heading : Accessible.ListItem
            Accessible.name: row.modelData.title
        }
    }

    // Two columns of the library's cards, narrowed to the list (derived, STATES.md).
    Flickable {
        id: gridPane

        readonly property real cardWidth: 160
        readonly property real pictureHeight: cardWidth * 177.75 / 316

        x: 70
        y: 106
        width: 337
        height: root.height - y
        visible: root.grid
        clip: true
        contentHeight: gridColumn.height + 19
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: gridColumn

            y: 19
            width: 337
            spacing: 16

            Repeater {
                model: BrowserGrid.groups(root.rows)

                Column {
                    id: group

                    required property var modelData

                    width: 337
                    spacing: 8

                    Item {
                        width: 337
                        height: group.modelData.title ? 32 : 0
                        visible: group.modelData.title !== ""

                        UiText {
                            y: 6.5
                            width: 303
                            text: group.modelData.title
                            color: headingHover.hovered ? Theme.lift(Theme.rowUnwatched) : Theme.rowUnwatched
                            elide: Text.ElideRight
                            font.pixelSize: 16
                        }
                        Icon {
                            x: headingHover.hovered ? 317 : 313
                            y: 4
                            name: "chevron-right"
                        }
                        HoverHandler { id: headingHover }
                        TapHandler { onTapped: root.rowActivated(group.modelData.index) }
                        KeyTarget { radius: 4; onActivated: root.rowActivated(group.modelData.index) }
                        Accessible.role: Accessible.Heading
                        Accessible.name: group.modelData.title
                    }

                    Grid {
                        columns: 2
                        columnSpacing: 17
                        rowSpacing: 12

                        Repeater {
                            model: group.modelData.items

                            Item {
                                id: cell

                                required property var modelData
                                readonly property bool add: modelData.kind === "add"
                                readonly property string subtitle: modelData.subtitle ?? ""

                                width: gridPane.cardWidth
                                height: gridPane.pictureHeight + 39 + (subtitle !== "" ? 29 : 0)

                                MediaCard {
                                    width: cell.width
                                    visible: !cell.add
                                    title: cell.modelData.title
                                    subtitle: cell.subtitle
                                    kind: cell.modelData.kind === "add" ? "folder" : cell.modelData.kind
                                    streams: cell.modelData.streams ?? false
                                    thumbnail: cell.modelData.thumbnail ?? ""
                                    progress: cell.modelData.progress ?? 0
                                    onActivated: root.rowActivated(cell.modelData.index)
                                    onMenuRequested: position => root.rowMenuRequested(cell.modelData.index, mapToItem(null, position.x, position.y))
                                }

                                Item {
                                    anchors.fill: parent
                                    visible: cell.add

                                    RoundRect {
                                        width: cell.width
                                        height: gridPane.pictureHeight
                                        radius: 12
                                        color: Theme.folderBack
                                    }
                                    Icon {
                                        x: (cell.width - width) / 2
                                        y: (gridPane.pictureHeight - height) / 2
                                        width: 48
                                        height: 48
                                        name: "add"
                                        color: Theme.fgA3
                                    }
                                    UiText {
                                        y: gridPane.pictureHeight + 20
                                        width: cell.width
                                        text: cell.modelData.title
                                        color: addHover.hovered ? Theme.lift(Theme.fgA1) : Theme.fgA1
                                        elide: Text.ElideRight
                                        font.pixelSize: 16
                                    }
                                    HoverHandler { id: addHover }
                                    TapHandler { onTapped: root.addRequested() }
                                    KeyTarget { onActivated: root.addRequested() }
                                    Accessible.role: Accessible.Button
                                    Accessible.name: cell.modelData.title
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
