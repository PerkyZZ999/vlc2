//! Files beside the library: playlist files, folder pictures and files that match a video by name.

use std::path::{Path, PathBuf};

use crate::MediaItem;

/// The entries of an XSPF playlist (VLC's own format, which mpv cannot read), in order:
/// each track's first location, relative ones resolved against `folder`, the playlist's folder.
/// `None` when the text is not XSPF.
pub fn xspf(text: &str, folder: &Path) -> Option<Vec<String>> {
    let document = roxmltree::Document::parse(text).ok()?;
    let root = document.root_element();
    if !root.has_tag_name("playlist") {
        return None;
    }
    fn element<'a, 'input>(node: roxmltree::Node<'a, 'input>, name: &str) -> Option<roxmltree::Node<'a, 'input>> {
        node.children().find(|child| child.is_element() && child.tag_name().name() == name)
    }
    let tracks = element(root, "trackList")?;
    Some(
        tracks
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "track")
            .filter_map(|track| element(track, "location")?.text().map(str::trim).map(str::to_owned))
            .filter(|location| !location.is_empty())
            .map(|location| {
                if location.contains("://") || location.starts_with('/') {
                    location
                } else {
                    folder.join(location).display().to_string()
                }
            })
            .collect(),
    )
}

/// An extended M3U playlist of `items` (UTF-8, for `.m3u8`): each entry's length and title, then its path or URL.
pub fn m3u(items: &[MediaItem]) -> String {
    let mut text = String::from("#EXTM3U\n");
    for item in items {
        let title = item.title.clone().unwrap_or_else(|| {
            let name = Path::new(&item.path).file_stem().and_then(|stem| stem.to_str());
            name.unwrap_or(&item.path).to_owned()
        });
        let title = match &item.artist {
            Some(artist) => format!("{artist} - {title}"),
            None => title,
        };
        let seconds = item.duration.map_or(-1, |d| d.round() as i64);
        text += &format!("#EXTINF:{seconds},{}\n{}\n", title.replace('\n', " "), item.path);
    }
    text
}

/// Picture names VLC 3's folder art finder (`modules/meta_engine/folder.c`)
/// looks for beside a music file, in its order.
const FOLDER_ART: &[&str] = &[
    "folder.jpg",
    "folder.png",
    "albumartsmall.jpg",
    "albumart.jpg",
    "album.jpg",
    ".folder.png",
    "cover.jpg",
    "cover.png",
    "cover.gif",
    "front.jpg",
    "front.png",
    "front.gif",
    "front.bmp",
    "thumb.jpg",
];

/// The album picture in the folder of `media` (`Folder.jpg`, `cover.png` and
/// the other names VLC 3 knows, case ignored), if there is one.
pub fn folder_artwork(media: &Path) -> Option<PathBuf> {
    let pictures: Vec<PathBuf> = std::fs::read_dir(media.parent()?)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_file())
        .collect();
    FOLDER_ART.iter().find_map(|name| {
        pictures
            .iter()
            .find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(name)))
            .cloned()
    })
}

/// The files among `files` (subtitles, audio tracks) that belong to `video` by name:
/// the same name, or the video's name followed by a tag (`_English`, `.en`, ` (2)`).
/// The exact name comes first, the rest in the given order. Paths may be bare
/// file names; case is ignored.
pub fn matching_files<'a>(video: &str, files: &'a [String]) -> Vec<&'a str> {
    let stem = |path: &str| Path::new(path).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let wanted = stem(video);
    let mut found: Vec<(bool, &str)> = files
        .iter()
        .filter_map(|file| {
            let rest = stem(file).strip_prefix(&wanted)?.to_owned();
            let tagged = rest.chars().next().is_some_and(|c| !c.is_alphanumeric());
            (rest.is_empty() || tagged).then_some((!rest.is_empty(), file.as_str()))
        })
        .collect();
    found.sort_by_key(|(tagged, _)| *tagged);
    found.into_iter().map(|(_, file)| file).collect()
}
