import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Player - Music" 4767:23726 with its mock content.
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

    Image {
        anchors.fill: parent
        fillMode: Image.PreserveAspectCrop
        source: AppContext.fixture("music-art.jpg")
    }
}
