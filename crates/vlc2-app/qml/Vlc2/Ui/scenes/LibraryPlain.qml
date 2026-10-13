import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma library screen 970:4028: the same folder as `Library`, nothing playing.
LibraryScreen {
    topBar.title: "VLC Media Player"
    sidebar.current: "videos"
    sidebar.atRoot: false
    toolbar.crumbs: ["Videos", "Shows", "The Wand", "S01"]
    toolbar.canGoBack: true
    toolbar.canAdd: false
    toolbar.itemCount: 15
    items: JSON.parse(AppContext.fixtureText("library/library.json") || "[]").map(item => ({
        title: item.title,
        thumbnail: AppContext.fixture(item.thumbnail),
        progress: item.title.includes("E04") ? 280 / 316 : item.progress,
    }))
}
