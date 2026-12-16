import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/Equalizer.js" as Equalizer

TestCase {
    name: "Equalizer"

    function test_band_labels_and_decibels() {
        compare(Equalizer.key("16 KHz"), "audio/effects/equalizer/16-khz")
        compare(Equalizer.gain(0.5), 0)
        compare(Equalizer.gain(0.333), -6.7)
    }
}
