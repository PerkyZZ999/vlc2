//! Media files: their kinds, the indexed rows and their sort orders.

use std::path::Path;

use rusqlite::Row;

const VIDEO_EXTENSIONS: &[&str] = &[
    "3gp", "asf", "avi", "flv", "m2ts", "m4v", "mkv", "mov", "mp4", "mpeg", "mpg", "mts", "ogv", "ts", "vob", "webm",
    "wmv",
];

pub(crate) const SUBTITLE_EXTENSIONS: &[&str] = &["ass", "idx", "srt", "ssa", "sub", "sup", "vtt"];

const AUDIO_EXTENSIONS: &[&str] = &[
    "aac", "ac3", "aiff", "alac", "ape", "dts", "eac3", "flac", "m4a", "mka", "mp3", "oga", "ogg", "opus", "wav",
    "wma", "wv",
];

/// Whether the extension of `path`, case ignored, is one of `extensions`.
pub(crate) fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    extension.is_some_and(|e| extensions.contains(&e.as_str()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaKind {
    #[default]
    Video,
    Audio,
}

impl MediaKind {
    /// Kind of a media file by its extension; `None` for anything else.
    pub fn of(path: &Path) -> Option<Self> {
        if has_extension(path, VIDEO_EXTENSIONS) {
            Some(Self::Video)
        } else if has_extension(path, AUDIO_EXTENSIONS) {
            Some(Self::Audio)
        } else {
            None
        }
    }

    /// The kind's name, as the index stores it: "video" or "audio".
    pub fn name(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
        }
    }

    /// The kind called `name`; `None` for anything else.
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Video, Self::Audio].into_iter().find(|kind| kind.name() == name)
    }
}

impl rusqlite::ToSql for MediaKind {
    fn to_sql(&self, target: rusqlite::types::Assign<'_>) -> rusqlite::Result<()> {
        self.name().to_sql(target)
    }
}

/// A kind the index does not know reads as video, the column's default.
impl rusqlite::types::FromSql for MediaKind {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        Ok(Self::from_name(value.as_str()?).unwrap_or_default())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MediaItem {
    pub path: String,
    pub kind: MediaKind,
    /// Where playback stopped, in seconds; 0 if never played.
    pub position: f64,
    pub duration: Option<f64>,
    /// Unix time of the last playback.
    pub last_played: Option<i64>,
    /// Title and artist tags, known once the file has been played.
    pub title: Option<String>,
    pub artist: Option<String>,
    /// Album, track and disc number tags, read after a scan.
    pub album: Option<String>,
    pub track: Option<i64>,
    pub disc: Option<i64>,
    /// Unix time the file was last modified, as of the last scan.
    pub modified: Option<i64>,
    /// Marked as watched by hand; playing it again clears the mark.
    pub watched: bool,
}

impl MediaItem {
    pub(crate) const COLUMNS: &str =
        "path, kind, position, duration, last_played, title, artist, modified, watched, album, track, disc";

    /// Watched share, 0 to 1; 0 while the length is unknown.
    pub fn progress(&self) -> f64 {
        match self.duration {
            _ if self.watched => 1.0,
            Some(duration) if duration > 0.0 => (self.position / duration).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    pub(crate) fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            path: row.get(0)?,
            kind: row.get(1)?,
            position: row.get(2)?,
            duration: row.get(3)?,
            last_played: row.get(4)?,
            title: row.get(5)?,
            artist: row.get(6)?,
            modified: row.get(7)?,
            watched: row.get(8)?,
            album: row.get(9)?,
            track: row.get(10)?,
            disc: row.get(11)?,
        })
    }

    /// A file or URL the index has no row for.
    pub(crate) fn unindexed(path: String) -> Self {
        Self { kind: MediaKind::of(Path::new(&path)).unwrap_or_default(), path, ..Self::default() }
    }

    fn name(&self) -> String {
        self.path.rsplit('/').next().unwrap_or(&self.path).to_lowercase()
    }
}

/// Orders of the "Sorting Options" menu that the index can serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortOrder {
    UnwatchedFirst,
    WatchedFirst,
    NewestFirst,
    OldestFirst,
    #[default]
    TitleAscending,
    TitleDescending,
    ArtistAscending,
    ArtistDescending,
    AlbumAscending,
    AlbumDescending,
    TrackAscending,
    TrackDescending,
    DiscAscending,
    DiscDescending,
}

impl SortOrder {
    /// The order called `name` ("unwatched", "watched", "newest", "oldest", "title", "title-desc", "artist",
    /// "artist-desc", "album", "album-desc", "track", "track-desc", "disc", "disc-desc"); anything else is by title.
    pub fn from_name(name: &str) -> Self {
        match name {
            "unwatched" => Self::UnwatchedFirst,
            "watched" => Self::WatchedFirst,
            "newest" => Self::NewestFirst,
            "oldest" => Self::OldestFirst,
            "title-desc" => Self::TitleDescending,
            "artist" => Self::ArtistAscending,
            "artist-desc" => Self::ArtistDescending,
            "album" => Self::AlbumAscending,
            "album-desc" => Self::AlbumDescending,
            "track" => Self::TrackAscending,
            "track-desc" => Self::TrackDescending,
            "disc" => Self::DiscAscending,
            "disc-desc" => Self::DiscDescending,
            _ => Self::TitleAscending,
        }
    }

    /// Sorts by this order; ties, and files the order knows nothing about, stay in file-name order.
    pub fn sort(self, items: &mut [MediaItem]) {
        items.sort_by_cached_key(MediaItem::name);
        let watched = |item: &MediaItem| item.watched || item.position > 0.0;
        let artist = |item: &MediaItem| item.artist.as_deref().unwrap_or_default().to_lowercase();
        let album = |item: &MediaItem| item.album.as_deref().unwrap_or_default().to_lowercase();
        // Untagged files come last either way; an album's tracks keep their disc order.
        let track = |item: &MediaItem| (item.track.is_none(), item.track);
        let disc = |item: &MediaItem| (item.disc.is_none(), item.disc);
        match self {
            Self::UnwatchedFirst => items.sort_by_key(watched),
            Self::WatchedFirst => items.sort_by_key(|item| !watched(item)),
            Self::NewestFirst => items.sort_by_key(|item| std::cmp::Reverse(item.modified)),
            Self::OldestFirst => items.sort_by_key(|item| item.modified),
            Self::TitleAscending => {}
            Self::TitleDescending => items.reverse(),
            Self::ArtistAscending => items.sort_by_cached_key(artist),
            Self::ArtistDescending => {
                items.reverse();
                items.sort_by_cached_key(|item| std::cmp::Reverse(artist(item)));
            }
            Self::AlbumAscending => items.sort_by_cached_key(|item| (album(item), disc(item), track(item))),
            Self::AlbumDescending => {
                items.sort_by_cached_key(|item| (std::cmp::Reverse(album(item)), disc(item), track(item)))
            }
            Self::TrackAscending => items.sort_by_key(|item| (track(item), disc(item))),
            Self::TrackDescending => {
                items.sort_by_key(|item| (item.track.is_none(), std::cmp::Reverse(item.track), disc(item)))
            }
            Self::DiscAscending => items.sort_by_key(|item| (disc(item), track(item))),
            Self::DiscDescending => {
                items.sort_by_key(|item| (item.disc.is_none(), std::cmp::Reverse(item.disc), track(item)))
            }
        }
    }
}

/// Music tags of one file, as a probe found them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MusicTags {
    pub artist: Option<String>,
    pub album: Option<String>,
    pub track: Option<i64>,
    pub disc: Option<i64>,
}
