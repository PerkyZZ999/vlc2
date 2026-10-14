import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Player" 247:445 with its mock content; the Figma picture stands in for the video.
// Variant "light": "Player - Light" 2425:13624, with the library open beside the player.
PlayerScreen {
    id: scene

    readonly property bool light: AppContext.sceneVariant() === "light"

    topBar.title: light ? "The Wand S01E04" : "VLC Media Player"
    topBar.location: light ? "S01" : "Videos"
    browserOpen: light
    browser.atRoot: false
    browser.crumbs: ["Videos", "Shows", "The Wand", "S01"]
    browser.sorted: true
    browser.rows: light ? JSON.parse(AppContext.fixtureText("library/list.json")).map((row, i) => ({
        kind: "video", title: row.title, thumbnail: AppContext.fixture("library/r%1.png".arg(String(i).padStart(2, "0"))),
        watched: row.progress > 0, progress: row.progress,
    })) : []
    controls.position: 130
    controls.duration: 1540
    // The light mock shows the volume higher.
    controls.volume: light ? 60 : 50
    // The mock's handle sits at 92 px, which is not 02:10 of 25:40.
    controls.seekBar.value: 90 / 1226

    Image {
        x: scene.framed ? -10 : 0
        y: scene.framed ? -41 : 0
        width: 1920
        height: 1080
        source: AppContext.fixture("player-video.png")
    }
}
