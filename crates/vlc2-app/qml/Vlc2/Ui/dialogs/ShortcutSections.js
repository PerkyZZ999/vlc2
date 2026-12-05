// The Keyboard Shortcuts dialog's sections: a title, then `[action, label]` pairs for the
// actions of `vlc2_settings::Shortcuts` (a Rust test checks that each one is listed).
// The first two sections are Figma's; the others list the rest of the app's shortcuts the same way.

function sections() {
    return [
        [qsTr("Basic"), [["toggle_fullscreen", qsTr("Toggle fullscreen")], ["exit_fullscreen", qsTr("Exit fullscreen / close dialog")],
            ["show_time", qsTr("Show playback position and time")], ["show_controls", qsTr("Show interface controls in fullscreen")]]],
        [qsTr("Playback"), [["play_pause", qsTr("Play / pause")], ["stop", qsTr("Stop playback")], ["next", qsTr("Next track")],
            ["previous", qsTr("Previous track")], ["next_program", qsTr("Next program / Service ID")],
            ["seek_forward", qsTr("Seek forward")], ["seek_backward", qsTr("Seek backward")],
            ["frame_forward", qsTr("Next frame")], ["frame_backward", qsTr("Previous frame")],
            ["cycle_subtitles", qsTr("Cycle subtitle track")], ["cycle_audio", qsTr("Cycle audio track")],
            ["snapshot", qsTr("Take a snapshot")], ["record", qsTr("Record")],
            ["jump_very_short_forward", qsTr("Very short jump forward")], ["jump_very_short_backward", qsTr("Very short jump backward")],
            ["jump_medium_forward", qsTr("Medium jump forward")], ["jump_medium_backward", qsTr("Medium jump backward")],
            ["jump_long_forward", qsTr("Long jump forward")], ["jump_long_backward", qsTr("Long jump backward")],
            ["faster", qsTr("Faster")], ["slower", qsTr("Slower")], ["normal_speed", qsTr("Normal speed")],
            ["ab_loop", qsTr("A-B loop: mark A, mark B, off")], ["go_to_time", qsTr("Go to time")],
            ["media_information", qsTr("Media information")]]],
        [qsTr("Video"), [["cycle_aspect_ratio", qsTr("Cycle aspect ratio")], ["cycle_crop", qsTr("Cycle crop")],
            ["cycle_zoom", qsTr("Cycle zoom")], ["toggle_deinterlace", qsTr("Deinterlacing on / off")]]],
        [qsTr("Audio"), [["volume_up", qsTr("Volume up")], ["volume_down", qsTr("Volume down")], ["mute", qsTr("Mute")],
            ["audio_delay_up", qsTr("Audio delay up")], ["audio_delay_down", qsTr("Audio delay down")]]],
        [qsTr("Subtitles"), [["subtitle_delay_up", qsTr("Subtitle delay up")], ["subtitle_delay_down", qsTr("Subtitle delay down")]]],
        [qsTr("Application"), [["open_file", qsTr("Open files")], ["open_folder", qsTr("Open a folder")],
            ["open_network", qsTr("Open a network stream")], ["open_settings", qsTr("Settings")],
            ["toggle_queue", qsTr("Show / hide queue")], ["toggle_library", qsTr("Show / hide file browser")],
            ["hide_ui", qsTr("Hide / show the interface")], ["quit", qsTr("Quit")]]],
                    
    ]
}
