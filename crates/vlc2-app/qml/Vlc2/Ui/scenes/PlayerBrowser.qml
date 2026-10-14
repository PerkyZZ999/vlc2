import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Player" 187:328: the player with the library beside it, on Playlists.
PlayerScreen {
    topBar.title: "VLC Media Player"
    topBar.location: "Videos"
    controls.position: 130
    controls.duration: 1540
    controls.volume: 50
    controls.seekBar.value: 90 / 1226
    browserOpen: true
    browser.section: "playlists"
    browser.crumbs: ["Playlists"]
    browser.rows: [
        { kind: "add", title: "Create playlist" },
        { kind: "playlist", title: "Cool Songs" },
        { kind: "playlist", title: "Anime to Watch" },
    ]

    Image {
        x: -10
        y: -41
        width: 1920
        height: 1080
        source: AppContext.fixture("player-video.png")
    }
}
