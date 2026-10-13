import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma library screen 970:2703 with its mock content (tests/visual/make-library-fixtures.py).
LibraryScreen {
    topBar.title: "The Wand S01E04"
    sidebar.current: "videos"
    sidebar.atRoot: false
    toolbar.crumbs: ["Videos", "Shows", "The Wand", "S01"]
    toolbar.canGoBack: true
    toolbar.sorted: true
    toolbar.itemCount: 110
    miniPlayer.visible: true
    miniPlayer.title: "The Wand_S01E04.mp4"
    miniPlayer.folder: "S01"
    miniPlayer.artist: "S01"
    miniPlayer.progress: 88 / 363
    miniPlayer.video: Image {
        anchors.fill: parent
        source: AppContext.fixture("library/mini.png")
    }
    items: JSON.parse(AppContext.fixtureText("library/library.json") || "[]").map(item => ({
        title: item.title,
        thumbnail: AppContext.fixture(item.thumbnail),
        progress: item.progress,
    }))
}
