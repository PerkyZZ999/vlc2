import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma library screen 970:3792 (list view) with its mock content (tests/visual/make-library-fixtures.py).
LibraryScreen {
    listView: true
    topBar.title: "The Wand S01E04"
    sidebar.current: "videos"
    sidebar.atRoot: false
    toolbar.crumbs: ["Videos", "Shows", "The Wand", "S01"]
    toolbar.canGoBack: true
    toolbar.canAdd: false
    toolbar.sorted: true
    toolbar.itemCount: 110
    miniPlayerOnLeft: true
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
