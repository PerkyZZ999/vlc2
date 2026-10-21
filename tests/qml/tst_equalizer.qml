import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/Equalizer.js" as Equalizer

TestCase {
    name: "Equalizer"

    // SettingsEffects keeps the labels as list<string>; gains must read them like an array.
    property list<string> labels: Equalizer.labels()

    function test_typed_labels_give_the_same_gains_as_an_array() {
        verify(labels.length > 1, "the editor has bands")
        const level = key => 0.75
        compare(JSON.stringify(Equalizer.gains(labels, level)), JSON.stringify(Equalizer.gains(Equalizer.labels(), level)))
    }
}
