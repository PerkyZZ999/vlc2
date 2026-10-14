import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Player - Music" 4767:23726 with its mock content; variant "browser":
// 4778:25123, the same with the library open on the songs.
PlayerScreen {
    music: true
    caption: "untangle - juxtopposed"
    topBar.title: "untangle"
    topBar.location: "My Songs"
    controls.position: 10
    controls.duration: 100
    controls.volume: 50
    controls.peaks: JSON.parse(AppContext.fixtureText("music-waveform.json") || "[]")
    // The mock's handle sits in slot 18 of 245.
    controls.seekBar.value: 18 / 244
    browserOpen: AppContext.sceneVariant() === "browser"
    browser.section: "music"
    browser.atRoot: false
    browser.crumbs: ["Music", "Library", "Songs", "My Songs"]
    browser.rows: [
        { kind: "add", title: "Add" },
        { kind: "audio", title: "untangle - juxtopposed", watched: true, thumbnail: AppContext.fixture("library/l00.png") },
        { kind: "audio", title: "moonlight - juxtopposed", watched: true, thumbnail: AppContext.fixture("library/l01.png") },
        { kind: "audio", title: "black bird - juxtopposed", watched: true, thumbnail: AppContext.fixture("library/l02.png") },
    ]

    Image {
        anchors.fill: parent
        fillMode: Image.PreserveAspectCrop
        source: AppContext.fixture("music-art.jpg")
    }
}
