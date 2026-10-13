import QtQuick
import Vlc2.Ui

// Figma `file context menu` 2404:13340.
OptionList {
    options: [
        { label: "Play", icon: "playback-twotone" },
        { label: "Mark as Watched", icon: "check-selected-twotone" },
        { label: "Favorite", icon: "favorite-twotone" },
        { label: "Stream", icon: "streaming-twotone" },
        { label: "Convert", icon: "swap-twotone" },
        { label: "Add to Queue", icon: "queue-twotone" },
        { label: "Add to Playlist", icon: "playlist-twotone" },
        { label: "Show in File Explorer", icon: "folder-twotone" },
        { label: "Go to Source", icon: "arrow-right-twotone" },
        { label: "Add Subtitle Tracks", icon: "subtitles-twotone" },
        { label: "Add Audio Tracks", icon: "audio-twotone" },
        { label: "Properties & Metadata", icon: "info-twotone" },
    ]
}
