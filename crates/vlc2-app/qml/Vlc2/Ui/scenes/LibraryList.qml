import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma library screen 970:3792 (list view) with its mock content (tests/visual/make-library-fixtures.py).
// Variant "right": 970:3308, the same with the add button and the mini-player in the bottom-right corner.
LibraryScreen {
    readonly property bool miniOnRight: AppContext.sceneVariant() === "right"

    listView: true
    topBar.title: "The Wand S01E04"
    sidebar.current: "videos"
    sidebar.atRoot: false
    toolbar.crumbs: ["Videos", "Shows", "The Wand", "S01"]
    toolbar.canGoBack: true
    toolbar.canAdd: miniOnRight
    toolbar.sorted: true
    toolbar.itemCount: 110
    miniPlayerOnLeft: !miniOnRight
    miniPlayer.visible: true
    miniPlayer.title: "The Wand_S01E04.mp4"
    miniPlayer.folder: "S01"
    miniPlayer.artist: "S01"
    miniPlayer.progress: 88 / 363
    miniPlayer.video: Image {
        anchors.fill: parent
        source: AppContext.fixture("library/mini.png")
    }
    items: JSON.parse(AppContext.fixtureText("library/list.json") || "[]").map(item => Object.assign(item, { thumbnail: AppContext.fixture(item.thumbnail) }))
}
