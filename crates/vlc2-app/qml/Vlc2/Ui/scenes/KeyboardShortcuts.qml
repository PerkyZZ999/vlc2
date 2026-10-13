import QtQuick
import Vlc2.Ui

// Figma dialog "Keyboard Shortcuts" (2437:14832) with the nine shortcuts it lists.
KeyboardShortcuts {
    sections: [
        { title: "Basic", actions: [
            { id: "toggle_fullscreen", label: "Toggle fullscreen", keys: "F" },
            { id: "exit_fullscreen", label: "Exit fullscreen / close dialog", keys: "Esc" },
            { id: "show_time", label: "Show playback position and time", keys: "T" },
            { id: "show_controls", label: "Show interface controls in fullscreen", keys: "I" },
        ] },
        { title: "Playback", actions: [
            { id: "play_pause", label: "Play / pause", keys: "Space" },
            { id: "stop", label: "Stop playback", keys: "S" },
            { id: "next", label: "Next track", keys: "N" },
            { id: "previous", label: "Previous track", keys: "P" },
            { id: "next_program", label: "Next program / Service ID", keys: "X" },
        ] },
    ]
}
