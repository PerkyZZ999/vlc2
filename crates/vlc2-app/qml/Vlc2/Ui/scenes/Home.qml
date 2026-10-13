import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma Home screen 6261:15078 with its mock content (tests/visual/make-library-fixtures.py).
LibraryScreen {
    id: scene

    readonly property var shelves: JSON.parse(AppContext.fixtureText("library/home.json") || "{}")

    function entries(shelf, kind) {
        return (shelves[shelf] ?? []).map(item => Object.assign({ kind: kind }, item, { thumbnail: item.thumbnail ? AppContext.fixture(item.thumbnail) : "" }))
    }

    showHome: true
    topBar.title: "VLC Media Player"
    sidebar.current: "home"
    toolbar.crumbs: ["Home"]
    toolbar.canGoBack: true
    toolbar.canAdd: false
    toolbar.itemCount: 110
    home.watching: entries("watching", "video")
    home.listening: entries("listening", "audio")
    home.folders: entries("folders", "folder")
}
