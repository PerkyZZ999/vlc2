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
    let mut args = ["--app-name=VLC", "--icon=vlc", "--expire-time=4000", "--"].map(String::from).to_vec();
    args.push(name.to_owned());
    if !artist.is_empty() {
        args.push(artist.to_owned());
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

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
