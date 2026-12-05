import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Add Subtitles to Playlist/Folder": `@folder` 1911:7545, `@file` 1919:8707, `@online` 1919:9278.
AddSubtitles {
    readonly property string variant: AppContext.sceneVariant()
    readonly property list<string> episodes: Array.from({ length: 15 }, (_, i) => "The_Wand_S01E" + String(i + 1).padStart(2, "0"))

    target: variant === "folder" ? "folder" : "file"
    origin: variant === "online" ? "opensubtitles" : "computer"
    location: "Videos / Shows / The Wand / S01"
    query: "The Wand S01E01"
    pairs: episodes.map(name => ({ title: name + ".mp4", fileTitle: name + ".srt" }))
    candidates: variant === "online"
        ? [{ title: "The_Wand_S01E01_English.srt", attached: true }, { title: "The_Wand_S01E01_EN.srt", attached: false }]
        : ["English", "Spanish", "Japanese", "German", "Dutch", "French"].map((language, i) => ({ title: "The_Wand_S01E01_" + language + ".srt", attached: i < 2 }))
}
