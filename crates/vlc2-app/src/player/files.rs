//! Names of the files the player writes and shows.

/// One past the highest number of the `<prefix><digits>.<extension>` files in `folder` and
/// `after`, five digits wide, and that number.
pub(super) fn numbered_file(
    folder: &std::path::Path,
    prefix: &str,
    extension: &str,
    after: u64,
) -> (std::path::PathBuf, u64) {
    let suffix = format!(".{extension}");
    let last = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            name.strip_prefix(prefix)?.strip_suffix(&suffix)?.parse::<u64>().ok()
        })
        .fold(after, u64::max);
    (folder.join(format!("{prefix}{:05}{suffix}", last + 1)), last + 1)
}

/// `notify-send` arguments: the title (or the file name), then the artist when there is one.
pub(super) fn notification(title: &str, artist: &str, path: &str) -> Vec<String> {
    let name = if title.is_empty() { path.rsplit('/').next().unwrap_or(path) } else { title };
    let mut args = ["--app-name=MediaCone", "--icon=mediacone", "--expire-time=4000", "--"].map(String::from).to_vec();
    args.push(name.to_owned());
    if !artist.is_empty() {
        args.push(artist.to_owned());
    }
    args
}

/// A recording in progress: what plays from `from` to `until` seconds of `source` goes to `file`,
/// cut from the local file afterwards (`cut`) or written by mpv as it plays.
pub(super) struct Recording {
    pub(super) source: String,
    pub(super) from: f64,
    pub(super) until: f64,
    pub(super) file: String,
    pub(super) cut: bool,
}

/// The entries of the XSPF playlist at `url` (a path or `file://` URL); any other `url` alone,
/// since mpv reads M3U, PLS and CUE itself.
pub(super) fn playlist_entries(url: &str) -> Vec<String> {
    let path = std::path::PathBuf::from(crate::paths::local_path(url));
    let is_xspf = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("xspf"));
    is_xspf
        .then(|| std::fs::read_to_string(&path).ok())
        .flatten()
        .and_then(|text| vlc2_library::xspf(&text, path.parent().unwrap_or(&path)))
        .unwrap_or_else(|| vec![url.to_owned()])
}

/// Decode the whole request before opening anything. A capture or CLI entry
/// already carries its own options and must not be expanded as a playlist.
pub(super) fn playback_entries(json: &str) -> serde_json::Result<Vec<(String, String)>> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Item {
        Url(String),
        WithOptions {
            url: String,
            #[serde(default)]
            options: String,
        },
    }

    let items: Vec<Item> = serde_json::from_str(json)?;
    let mut entries = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Item::Url(url) => entries.extend(playlist_entries(&url).into_iter().map(|url| (url, String::new()))),
            Item::WithOptions { url, options } => entries.push((url, options)),
        }
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_file_options_stay_with_their_entry() {
        let entries =
            playback_entries(r#"["first.mkv",{"url":"second.mkv","options":"start=20"},"third.mkv"]"#).unwrap();
        assert_eq!(
            entries,
            [
                ("first.mkv".into(), String::new()),
                ("second.mkv".into(), "start=20".into()),
                ("third.mkv".into(), String::new())
            ]
        );
        assert!(playback_entries(r#"["first.mkv",{"options":"start=20"}]"#).is_err());
        assert!(playback_entries("[]").unwrap().is_empty());
    }

    #[test]
    fn xspf_playlists_open_as_their_entries() {
        let dir = tempfile::tempdir().unwrap();
        let list = dir.path().join("list.XSPF");
        std::fs::write(
            &list,
            r#"<playlist version="1" xmlns="http://xspf.org/ns/0/"><trackList>
<track><location>a.mkv</location></track><track><location>https://host/b</location></track>
</trackList></playlist>"#,
        )
        .unwrap();
        let entries = playlist_entries(&crate::paths::file_url(&list));
        assert_eq!(entries.len(), 2);
        assert!(entries[0].ends_with("a.mkv"));
        assert_eq!(entries[1], "https://host/b");
        assert_eq!(playlist_entries("https://host/list.m3u"), ["https://host/list.m3u"]);
    }

    #[test]
    fn the_notification_names_the_title_or_the_file() {
        assert_eq!(notification("", "", "/films/Big Buck Bunny.mkv")[4..], ["Big Buck Bunny.mkv"]);
        assert_eq!(notification("Song", "Band", "/m/01.flac")[4..], ["Song", "Band"]);
        // A title starting with a dash stays text after "--".
        assert_eq!(notification("-x", "", "/m/a.mp3")[3..], ["--", "-x"]);
    }

    #[test]
    fn numbered_snapshots_follow_the_highest_number() {
        let dir = tempfile::tempdir().unwrap();
        let name = |prefix, extension, after| numbered_file(dir.path(), prefix, extension, after).0;
        assert_eq!(name("snap-", "png", 0), dir.path().join("snap-00001.png"));
        for name in ["snap-00002.png", "snap-00009.png", "snap-00012.jpg", "other-00050.png", "snap-x.png"] {
            std::fs::write(dir.path().join(name), b"").unwrap();
        }
        assert_eq!(name("snap-", "png", 0), dir.path().join("snap-00010.png"));
        assert_eq!(name("snap-", "jpg", 0), dir.path().join("snap-00013.jpg"));
        // A name handed out but not written yet is not given again.
        assert_eq!(numbered_file(dir.path(), "snap-", "png", 10), (dir.path().join("snap-00011.png"), 11));
        assert_eq!(name("snap-", "png", 3), dir.path().join("snap-00010.png"));
        assert_eq!(
            numbered_file(&dir.path().join("missing"), "snap-", "png", 0).0,
            dir.path().join("missing/snap-00001.png")
        );
    }
}
