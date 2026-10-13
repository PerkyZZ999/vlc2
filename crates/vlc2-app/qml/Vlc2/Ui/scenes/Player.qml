import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Player" 247:445 with its mock content; the Figma picture stands in for the video.
PlayerScreen {
    topBar.title: "VLC Media Player"
    topBar.location: "Videos"
    controls.position: 130
    controls.duration: 1540
    controls.volume: 50
    // The mock's handle sits at 92 px, which is not 02:10 of 25:40.
    controls.seekBar.value: 90 / 1226

    Image {
        x: -10
        y: -41
        width: 1920
        height: 1080
        source: AppContext.fixture("player-video.png")
    }
}
