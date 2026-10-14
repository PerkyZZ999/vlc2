import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma `sidebar` variant "home" (1106:5633): the library beside the player on Home.
PlayerBrowser {
    width: 427
    height: 986
    section: "home"
    crumbs: ["Home"]
    itemCount: 110
    rows: {
        const picture = name => AppContext.fixture("library/%1.png".arg(name))
        const group = (shelf, title, entries) => [{ kind: "heading", title: title, shelf: shelf }]
            .concat(entries.map(entry => Object.assign({ shelf: shelf, progress: 0 }, entry)))
        return group("watching", "Continue Watching", [
            { kind: "video", title: "The_Wand_S01E05.mp4", thumbnail: picture("r00"), progress: 6 / 32 },
            { kind: "video", title: "The_Wand_S01E06.mp4", thumbnail: picture("r01"), progress: 6 / 32 },
            { kind: "video", title: "The_Wand_S01E07.mp4", thumbnail: picture("r02"), progress: 6 / 32 },
        ]).concat(group("listening", "Listen Again", [
            { kind: "audio", title: "untangle - juxtopposed", thumbnail: picture("l00") },
            { kind: "audio", title: "moonlight - juxtopposed", thumbnail: picture("l01") },
            { kind: "audio", title: "black bird - juxtopposed", thumbnail: picture("l02") },
        ])).concat(group("folders", "Frequently Visited Folders", [
            { kind: "folder", title: "Shows" },
            { kind: "folder", title: "Films" },
            { kind: "folder", title: "Anime" },
        ])).concat(group("playlists", "Frequently Visited Playlists", [
            { kind: "playlist", title: "Fav Episodes" },
            { kind: "playlist", title: "Coolest Songs" },
            { kind: "playlist", title: "Anime Playlist" },
        ])).concat(group("artists", "Frequently Listened Artists", [
            { kind: "artist", title: "juxtopposed" },
        ]))
    }
}
