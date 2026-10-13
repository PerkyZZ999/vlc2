import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Player - hide UI" 3328:11554: immersive, bars slid away.
PlayerScreen {
    immersive: true
    barsShown: false
    hideDelay: 0

    Image {
        x: -10
        y: -10
        width: 1920
        height: 1080
        source: AppContext.fixture("player-video.png")
    }
}
