import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Controls", variants queue (`Queue` 463:831), bookmarks (6320:13763) and
// chapters (6321:14024), each with its mock content; the variant is the tab.
QueuePanel {
    tab: AppContext.sceneVariant() || "queue"
    queue.entries: [
        { title: "The Wand_S01E11.mp4", duration: 1386 },
        { title: "The Wand_S01E12.mp4", duration: 1458 },
        { title: "The Wand_S01E13.mp4", duration: 1500 },
        { title: "The Wand_S01E14.mp4", duration: 1355 },
    ]
    chapters.chapters: [
        { title: "Winter", time: 135 },
        { title: "Spring", time: 1785 },
        { title: "Summer", time: 3090 },
        { title: "Fall", time: 4430 },
        { title: "Winter (5 Years Later)", time: 6250 },
    ]
    // Half a millisecond over Figma's stamps, so binary rounding cannot drop one.
    bookmarks.bookmarks: [
        { id: 1, title: "DON’T BLINK 1", position: 42.0235 },
        { id: 2, title: "DON’T BLINK 2", position: 44.1255 },
    ]
}
