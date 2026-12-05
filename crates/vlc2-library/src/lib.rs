//! Media library store (SQLite): the indexed folders, what was played and
//! where playback stopped. Thumbnails and playlists arrive in S4/S5.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, Row, params};
use walkdir::WalkDir;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("library database: {0}")]
    Db(#[from] rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

const MIGRATIONS: &[&str] = &[
    // v1
    "CREATE TABLE media (
        id INTEGER PRIMARY KEY,
        path TEXT NOT NULL UNIQUE,
        title TEXT,
        duration REAL,
        position REAL NOT NULL DEFAULT 0,
        last_played INTEGER
    );",
    // v2: folder index. `indexed` is 1 for files found by a scan; rows with 0
    // are history of files outside the library folders.
    "ALTER TABLE media ADD COLUMN kind TEXT NOT NULL DEFAULT 'video';
     ALTER TABLE media ADD COLUMN folder TEXT NOT NULL DEFAULT '';
     ALTER TABLE media ADD COLUMN play_count INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE media ADD COLUMN indexed INTEGER NOT NULL DEFAULT 0;
     CREATE INDEX media_folder ON media (folder);
     CREATE TABLE roots (path TEXT PRIMARY KEY);",
    // v3: tags read during playback (`title` exists since v1).
    "ALTER TABLE media ADD COLUMN artist TEXT;",
    // v4: file modification time (Unix seconds) for sorting by age; "Mark as Watched".
    "ALTER TABLE media ADD COLUMN modified INTEGER;
     ALTER TABLE media ADD COLUMN watched INTEGER NOT NULL DEFAULT 0;",
    // v5: playlists; entries are paths or URLs and need not be indexed.
    "CREATE TABLE playlists (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
     CREATE TABLE playlist_items (
        playlist INTEGER NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        path TEXT NOT NULL,
        PRIMARY KEY (playlist, position)
     );",
    // v6: subtitle files attached to a media file by hand ("Add Subtitles").
    "CREATE TABLE subtitles (
        media TEXT NOT NULL,
        position INTEGER NOT NULL,
        path TEXT NOT NULL,
        PRIMARY KEY (media, position)
     );",
    // v7: bookmarks, positions in a media file the user marked.
    "CREATE TABLE bookmarks (
        id INTEGER PRIMARY KEY,
        media TEXT NOT NULL,
        position REAL NOT NULL,
        title TEXT NOT NULL
     );
     CREATE INDEX bookmarks_media ON bookmarks (media);",
    // v8: audio files attached to a media file by hand ("Add Audio Tracks").
    "CREATE TABLE audio_tracks (
        media TEXT NOT NULL,
        position INTEGER NOT NULL,
        path TEXT NOT NULL,
        PRIMARY KEY (media, position)
     );",
    // v9: album, track and disc tags, read after a scan; `tags_read` marks files already read.
    "ALTER TABLE media ADD COLUMN album TEXT;
     ALTER TABLE media ADD COLUMN track INTEGER;
     ALTER TABLE media ADD COLUMN disc INTEGER;
     ALTER TABLE media ADD COLUMN tags_read INTEGER NOT NULL DEFAULT 0;",
    // v10: Favorites (D-048): when a file or playlist was marked, NULL when it is not.
    "ALTER TABLE media ADD COLUMN favorited_at INTEGER;
     ALTER TABLE playlists ADD COLUMN favorited_at INTEGER;",
    // v11: a picture chosen for a playlist in the new-playlist dialog.
    "ALTER TABLE playlists ADD COLUMN image TEXT;",
];

/// Library root that holds files added one at a time, outside the scanned folders.
pub const LOOSE_ROOT: &str = "vlc2:files";

const VIDEO_EXTENSIONS: &[&str] = &[
    "3gp", "asf", "avi", "flv", "m2ts", "m4v", "mkv", "mov", "mp4", "mpeg", "mpg", "mts", "ogv", "ts", "vob", "webm",
    "wmv",
];
const SUBTITLE_EXTENSIONS: &[&str] = &["ass", "idx", "srt", "ssa", "sub", "sup", "vtt"];
const AUDIO_EXTENSIONS: &[&str] = &[
    "aac", "ac3", "aiff", "alac", "ape", "dts", "eac3", "flac", "m4a", "mka", "mp3", "oga", "ogg", "opus", "wav",
    "wma", "wv",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Audio,
}

impl MediaKind {
    /// Kind of a media file by its extension; `None` for anything else.
    pub fn of(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        if VIDEO_EXTENSIONS.contains(&extension.as_str()) {
            Some(Self::Video)
        } else if AUDIO_EXTENSIONS.contains(&extension.as_str()) {
            Some(Self::Audio)
        } else {
            None
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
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
    const COLUMNS: &str =
        "path, kind, position, duration, last_played, title, artist, modified, watched, album, track, disc";

    /// Watched share, 0 to 1; 0 while the length is unknown.
    pub fn progress(&self) -> f64 {
        match self.duration {
            _ if self.watched => 1.0,
            Some(duration) if duration > 0.0 => (self.position / duration).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let kind: String = row.get(1)?;
        Ok(Self {
            path: row.get(0)?,
            kind: if kind == "audio" { MediaKind::Audio } else { MediaKind::Video },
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
    fn unindexed(path: String) -> Self {
        Self {
            kind: MediaKind::of(Path::new(&path)).unwrap_or(MediaKind::Video),
            path,
            position: 0.0,
            duration: None,
            last_played: None,
            title: None,
            artist: None,
            album: None,
            track: None,
            disc: None,
            modified: None,
            watched: false,
        }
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

/// A marked position in a media file.
#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    pub id: i64,
    /// Seconds from the start.
    pub position: f64,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    /// Number of entries.
    pub length: usize,
    /// Every entry is a network stream (a URL, not a local path); listed under Network.
    pub streams: bool,
    /// Picture chosen for the playlist, a filesystem path; none when unset.
    pub image: Option<String>,
}

/// What a library folder holds, sub-folders included.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FolderSummary {
    pub videos: usize,
    pub songs: usize,
    /// Folders below it that hold media, at any depth.
    pub folders: usize,
    /// Sum of the known lengths, in seconds; files never played or probed count 0.
    pub duration: f64,
}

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

/// Files attached to a media file by hand and loaded with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attachment {
    Subtitle,
    Audio,
}

impl Attachment {
    fn table(self) -> &'static str {
        match self {
            Self::Subtitle => "subtitles",
            Self::Audio => "audio_tracks",
        }
    }

    /// Whether `path` is a file of this kind, by its extension.
    pub fn accepts(self, path: &Path) -> bool {
        match self {
            Self::Subtitle => is_subtitle(path),
            Self::Audio => MediaKind::of(path) == Some(MediaKind::Audio),
        }
    }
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

/// Whether `path` has a subtitle file extension.
pub fn is_subtitle(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    extension.is_some_and(|e| SUBTITLE_EXTENSIONS.contains(&e.as_str()))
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

/// One row of a folder listing.
#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    /// A sub-folder that contains media somewhere below it.
    Folder(String),
    Media(MediaItem),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanReport {
    /// Files indexed for the first time.
    pub added: usize,
    /// Indexed files that are gone from disk.
    pub removed: usize,
}

pub struct Library {
    db: Connection,
}

impl Library {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(db: Connection) -> Result<Self> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            db.execute_batch(sql)?;
            db.pragma_update(None, "user_version", (i + 1) as i64)?;
        }
        Ok(Self { db })
    }

    /// Indexes every media file below `root` and forgets indexed files that are
    /// gone. `root` becomes a library folder. Files and folders whose names start
    /// with a dot are left out unless `hidden`.
    pub fn scan(&mut self, root: &Path, hidden: bool) -> Result<ScanReport> {
        let root_text = root.to_string_lossy().trim_end_matches('/').to_owned();
        let tx = self.db.transaction()?;
        tx.execute("INSERT OR IGNORE INTO roots (path) VALUES (?1)", [&root_text])?;
        tx.execute(
            "UPDATE media SET indexed = 2 WHERE indexed = 1 AND substr(path, 1, length(?1) + 1) = ?1 || '/'",
            [&root_text],
        )?;
        let mut added = 0;
        let shown = |entry: &walkdir::DirEntry| {
            hidden || entry.depth() == 0 || !entry.file_name().to_string_lossy().starts_with('.')
        };
        for file in WalkDir::new(root).follow_links(true).into_iter().filter_entry(shown).filter_map(|entry| entry.ok())
        {
            let Some(kind) = MediaKind::of(file.path()).filter(|_| file.file_type().is_file()) else {
                continue;
            };
            let folder = file.path().parent().unwrap_or(root).to_string_lossy();
            let known: Option<i64> = tx
                .query_row("SELECT indexed FROM media WHERE path = ?1", [file.path().to_string_lossy()], |r| r.get(0))
                .optional()?;
            added += usize::from(!matches!(known, Some(1 | 2)));
            let modified = file.metadata().ok().and_then(|data| data.modified().ok()).and_then(unix_seconds);
            tx.execute(
                "INSERT INTO media (path, kind, folder, indexed, modified) VALUES (?1, ?2, ?3, 1, ?4)
                 ON CONFLICT(path) DO UPDATE SET kind = ?2, folder = ?3, indexed = 1, modified = ?4",
                params![file.path().to_string_lossy(), kind.as_str(), folder, modified],
            )?;
        }
        let removed = tx.execute("DELETE FROM media WHERE indexed = 2", [])?;
        tx.commit()?;
        Ok(ScanReport { added, removed })
    }

    /// Indexes one media file under [`LOOSE_ROOT`]. A file already inside a scanned
    /// folder stays there. Anything that is not a media file is left out.
    /// Returns whether the file is now in the library.
    pub fn add_loose_file(&mut self, path: &Path) -> Result<bool> {
        let Some(kind) = MediaKind::of(path).filter(|_| path.is_file()) else {
            return Ok(false);
        };
        let text = path.to_string_lossy().to_string();
        let tx = self.db.transaction()?;
        let placed: Option<String> = tx
            .query_row("SELECT folder FROM media WHERE path = ?1 AND indexed = 1", [&text], |row| row.get(0))
            .optional()?;
        if placed.as_deref().is_some_and(|folder| folder != LOOSE_ROOT) {
            return Ok(true);
        }
        let modified = path.metadata().ok().and_then(|data| data.modified().ok()).and_then(unix_seconds);
        tx.execute(
            "INSERT INTO media (path, kind, folder, indexed, modified) VALUES (?1, ?2, ?3, 1, ?4)
             ON CONFLICT(path) DO UPDATE SET kind = ?2, folder = ?3, indexed = 1, modified = ?4",
            params![text, kind.as_str(), LOOSE_ROOT, modified],
        )?;
        tx.execute("INSERT OR IGNORE INTO roots (path) VALUES (?1)", [LOOSE_ROOT])?;
        tx.commit()?;
        Ok(true)
    }

    /// The library folders, in the order they sort.
    pub fn roots(&self) -> Result<Vec<String>> {
        self.strings("SELECT path FROM roots ORDER BY path", [])
    }

    /// Sub-folders with media below them by name, then the media directly in `folder` in `order`;
    /// with a `kind`, only that kind of media counts.
    pub fn folder(&self, folder: &str, order: SortOrder, kind: Option<MediaKind>) -> Result<Vec<Entry>> {
        let folder = folder.trim_end_matches('/');
        let prefix = format!("{folder}/");
        let only = kind.map(|kind| format!(" AND kind = '{}'", kind.as_str())).unwrap_or_default();
        let below = self.strings(
            &format!(
                "SELECT DISTINCT folder FROM media WHERE indexed = 1 AND substr(folder, 1, length(?1)) = ?1{only}"
            ),
            [&prefix],
        )?;
        let children: BTreeSet<String> = below
            .iter()
            .filter_map(|path| path[prefix.len()..].split('/').next())
            .map(|name| format!("{prefix}{name}"))
            .collect();
        let mut entries: Vec<Entry> = children.into_iter().map(Entry::Folder).collect();
        let mut media = self.media(&format!("WHERE indexed = 1 AND folder = ?1{only}"), [folder])?;
        order.sort(&mut media);
        entries.extend(media.into_iter().map(Entry::Media));
        Ok(entries)
    }

    /// The media in `folder` and below it.
    pub fn folder_summary(&self, folder: &str) -> Result<FolderSummary> {
        if folder.is_empty() {
            return Ok(FolderSummary::default());
        }
        let trimmed = folder.trim_end_matches('/');
        let folder = if trimmed.is_empty() { "/" } else { trimmed };
        let prefix = format!("{trimmed}/");
        let under = "indexed = 1 AND (folder = ?1 OR substr(folder, 1, length(?2)) = ?2)";
        let mut summary = FolderSummary::default();
        let mut by_kind = self.db.prepare(&format!(
            "SELECT kind, COUNT(*), coalesce(SUM(duration), 0) FROM media WHERE {under} GROUP BY kind"
        ))?;
        let rows = by_kind.query_map([folder, prefix.as_str()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, f64>(2)?))
        })?;
        for row in rows {
            let (kind, count, duration) = row?;
            if kind == MediaKind::Audio.as_str() {
                summary.songs += count as usize;
            } else {
                summary.videos += count as usize;
            }
            summary.duration += duration;
        }
        // Every folder that holds media, and the folders between it and `folder`.
        let holding = self.strings(
            &format!("SELECT DISTINCT folder FROM media WHERE {under} AND folder != ?1"),
            [folder, prefix.as_str()],
        )?;
        let mut below = BTreeSet::new();
        for path in &holding {
            let mut current = String::new();
            for part in path[prefix.len()..].split('/') {
                if !current.is_empty() {
                    current.push('/');
                }
                current.push_str(part);
                below.insert(current.clone());
            }
        }
        summary.folders = below.len();
        Ok(summary)
    }

    /// Indexed media whose file name contains `text`, ignoring case, in `order`.
    pub fn search(&self, text: &str, order: SortOrder) -> Result<Vec<MediaItem>> {
        let mut found =
            self.media("WHERE indexed = 1 AND instr(lower(substr(path, length(folder) + 2)), lower(?1)) > 0", [text])?;
        order.sort(&mut found);
        Ok(found)
    }

    /// Videos stopped part-way, most recent first.
    pub fn continue_watching(&self, limit: usize) -> Result<Vec<MediaItem>> {
        self.media("WHERE kind = 'video' AND position > 0 ORDER BY last_played DESC LIMIT ?1", [limit as i64])
    }

    /// Everything played before, most recent first, whether or not it is in a library folder.
    pub fn recent(&self, limit: usize) -> Result<Vec<MediaItem>> {
        self.media("WHERE last_played IS NOT NULL ORDER BY last_played DESC, path LIMIT ?1", [limit as i64])
    }

    /// Music played before, most recent first.
    pub fn listen_again(&self, limit: usize) -> Result<Vec<MediaItem>> {
        self.media(
            "WHERE kind = 'audio' AND last_played IS NOT NULL ORDER BY last_played DESC LIMIT ?1",
            [limit as i64],
        )
    }

    /// Folders whose media was played most often.
    pub fn frequent_folders(&self, limit: usize) -> Result<Vec<String>> {
        self.strings(
            "SELECT folder FROM media WHERE play_count > 0 AND folder != ''
             GROUP BY folder ORDER BY sum(play_count) DESC, folder LIMIT ?1",
            [limit as i64],
        )
    }

    /// Playlists whose entries were played most often.
    pub fn frequent_playlists(&self, limit: usize) -> Result<Vec<Playlist>> {
        self.playlists_where("WHERE plays > 0 ORDER BY plays DESC, lower(name), id LIMIT ?1", [limit as i64])
    }

    /// Artists whose songs were played most often (by their tag).
    pub fn frequent_artists(&self, limit: usize) -> Result<Vec<String>> {
        self.strings(
            "SELECT artist FROM media WHERE kind = 'audio' AND play_count > 0 AND coalesce(artist, '') != ''
             GROUP BY artist ORDER BY sum(play_count) DESC, lower(artist) LIMIT ?1",
            [limit as i64],
        )
    }

    /// Songs tagged with `artist`, by title.
    pub fn artist_songs(&self, artist: &str) -> Result<Vec<MediaItem>> {
        self.media("WHERE kind = 'audio' AND artist = ?1 ORDER BY lower(coalesce(title, path)), path", [artist])
    }

    /// Number of media files in the library folders.
    pub fn media_count(&self) -> Result<usize> {
        Ok(self.db.query_row("SELECT COUNT(*) FROM media WHERE indexed = 1", [], |row| row.get::<_, i64>(0))? as usize)
    }

    /// Counts a playback of `path` that started at `unix_time`.
    pub fn record_play(&self, path: &str, unix_time: i64) -> Result<()> {
        let file = Path::new(path);
        let kind = MediaKind::of(file).unwrap_or(MediaKind::Video).as_str();
        let folder = file.parent().map(|dir| dir.to_string_lossy().into_owned()).unwrap_or_default();
        self.db.execute(
            "INSERT INTO media (path, kind, folder, play_count, last_played) VALUES (?1, ?2, ?3, 1, ?4)
             ON CONFLICT(path) DO UPDATE SET play_count = play_count + 1, last_played = ?4",
            params![path, kind, folder, unix_time],
        )?;
        Ok(())
    }

    /// Stores the playback position (seconds) for resume.
    pub fn save_position(&self, path: &str, position: f64, unix_time: i64) -> Result<()> {
        self.db.execute(
            "INSERT INTO media (path, position, last_played) VALUES (?1, ?2, ?3)
             ON CONFLICT(path) DO UPDATE SET position = ?2, last_played = ?3, watched = 0",
            params![path, position, unix_time],
        )?;
        Ok(())
    }

    /// Saves a new playlist with these entries (paths or URLs, in order) and returns its id.
    pub fn create_playlist(&mut self, name: &str, paths: &[String]) -> Result<i64> {
        let tx = self.db.transaction()?;
        tx.execute("INSERT INTO playlists (name) VALUES (?1)", [name])?;
        let id = tx.last_insert_rowid();
        for (position, path) in paths.iter().enumerate() {
            tx.execute(
                "INSERT INTO playlist_items (playlist, position, path) VALUES (?1, ?2, ?3)",
                params![id, position as i64, path],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// Appends `path` to a playlist.
    pub fn add_to_playlist(&self, id: i64, path: &str) -> Result<()> {
        self.db.execute(
            "INSERT INTO playlist_items (playlist, position, path)
             SELECT id, (SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist = ?1), ?2
             FROM playlists WHERE id = ?1",
            params![id, path],
        )?;
        Ok(())
    }

    pub fn rename_playlist(&self, id: i64, name: &str) -> Result<()> {
        self.db.execute("UPDATE playlists SET name = ?2 WHERE id = ?1", params![id, name])?;
        Ok(())
    }

    /// Stores or clears the playlist's picture. `path` empty clears it.
    pub fn set_playlist_image(&self, id: i64, path: &str) -> Result<()> {
        let image = if path.is_empty() { None } else { Some(path) };
        self.db.execute("UPDATE playlists SET image = ?2 WHERE id = ?1", params![id, image])?;
        Ok(())
    }

    /// Moves the entry at `from` to `to` (both indexes in the playing order).
    pub fn move_playlist_item(&mut self, id: i64, from: usize, to: usize) -> Result<()> {
        let mut paths = self.strings("SELECT path FROM playlist_items WHERE playlist = ?1 ORDER BY position", [id])?;
        if from >= paths.len() || to >= paths.len() || from == to {
            return Ok(());
        }
        let path = paths.remove(from);
        paths.insert(to, path);
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM playlist_items WHERE playlist = ?1", [id])?;
        for (position, path) in paths.iter().enumerate() {
            tx.execute(
                "INSERT INTO playlist_items (playlist, position, path) VALUES (?1, ?2, ?3)",
                params![id, position as i64, path],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Takes the entry at `index` (in playing order) out of a playlist.
    pub fn remove_from_playlist(&self, id: i64, index: usize) -> Result<()> {
        self.db.execute(
            "DELETE FROM playlist_items WHERE playlist = ?1 AND position =
             (SELECT position FROM playlist_items WHERE playlist = ?1 ORDER BY position LIMIT 1 OFFSET ?2)",
            params![id, index as i64],
        )?;
        Ok(())
    }

    pub fn delete_playlist(&self, id: i64) -> Result<()> {
        self.db.execute("DELETE FROM playlists WHERE id = ?1", [id])?;
        Ok(())
    }

    /// All playlists by name.
    pub fn playlists(&self) -> Result<Vec<Playlist>> {
        self.playlists_where("ORDER BY lower(name), id", [])
    }

    /// Playlists of network streams, newest first.
    pub fn latest_streams(&self, limit: usize) -> Result<Vec<Playlist>> {
        self.playlists_where("WHERE length > 0 AND local = 0 ORDER BY id DESC LIMIT ?1", [limit as i64])
    }

    fn playlists_where(&self, clause: &str, params: impl rusqlite::Params) -> Result<Vec<Playlist>> {
        let mut query = self.db.prepare(&format!(
            "SELECT id, name, length, local, image FROM (
                SELECT id, name, image,
                    (SELECT COUNT(*) FROM playlist_items WHERE playlist = playlists.id) AS length,
                    (SELECT COUNT(*) FROM playlist_items WHERE playlist = playlists.id AND path LIKE '/%') AS local,
                    (SELECT coalesce(sum(media.play_count), 0) FROM playlist_items JOIN media ON media.path = playlist_items.path
                     WHERE playlist = playlists.id) AS plays,
                    favorited_at
                FROM playlists) {clause}"
        ))?;
        let rows = query.query_map(params, |row| {
            let (length, local) = (row.get::<_, i64>(2)? as usize, row.get::<_, i64>(3)?);
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                length,
                streams: length > 0 && local == 0,
                image: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The highest playlist id that contains `path`, if any.
    pub fn newest_playlist(&self, path: &str) -> Result<Option<i64>> {
        Ok(self
            .db
            .query_row(
                "SELECT playlist FROM playlist_items WHERE path = ?1 ORDER BY playlist DESC LIMIT 1",
                [path],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// The entries of a playlist in order, with what the index knows about each.
    pub fn playlist_items(&self, id: i64) -> Result<Vec<MediaItem>> {
        let paths = self.strings("SELECT path FROM playlist_items WHERE playlist = ?1 ORDER BY position", [id])?;
        paths
            .into_iter()
            .map(|path| {
                let known = self.media("WHERE path = ?1", [&path])?.pop();
                Ok(known.unwrap_or_else(|| MediaItem::unindexed(path)))
            })
            .collect()
    }

    /// Replaces the files of `kind` attached to `media` (in order).
    pub fn attach(&mut self, kind: Attachment, media: &str, files: &[String]) -> Result<()> {
        let table = kind.table();
        let tx = self.db.transaction()?;
        tx.execute(&format!("DELETE FROM {table} WHERE media = ?1"), [media])?;
        for (position, path) in files.iter().enumerate() {
            tx.execute(
                &format!("INSERT INTO {table} (media, position, path) VALUES (?1, ?2, ?3)"),
                params![media, position as i64, path],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The files of `kind` attached to `media`, in order.
    pub fn attached(&self, kind: Attachment, media: &str) -> Result<Vec<String>> {
        self.strings(&format!("SELECT path FROM {} WHERE media = ?1 ORDER BY position", kind.table()), [media])
    }

    /// Marks `position` (seconds) of `media` under a title and returns the bookmark's id.
    pub fn add_bookmark(&self, media: &str, position: f64, title: &str) -> Result<i64> {
        self.db.execute(
            "INSERT INTO bookmarks (media, position, title) VALUES (?1, ?2, ?3)",
            params![media, position, title],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    pub fn remove_bookmark(&self, id: i64) -> Result<()> {
        self.db.execute("DELETE FROM bookmarks WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn rename_bookmark(&self, id: i64, title: &str) -> Result<()> {
        let title = title.trim();
        if title.is_empty() {
            return Ok(());
        }
        self.db.execute("UPDATE bookmarks SET title = ?2 WHERE id = ?1", params![id, title])?;
        Ok(())
    }

    /// The bookmarks of `media` in playing order.
    pub fn bookmarks(&self, media: &str) -> Result<Vec<Bookmark>> {
        let mut query =
            self.db.prepare("SELECT id, position, title FROM bookmarks WHERE media = ?1 ORDER BY position, id")?;
        let rows = query
            .query_map([media], |row| Ok(Bookmark { id: row.get(0)?, position: row.get(1)?, title: row.get(2)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Marks `path` as watched to the end: it starts from the beginning next time.
    pub fn mark_watched(&self, path: &str) -> Result<()> {
        self.db.execute("UPDATE media SET watched = 1, position = 0 WHERE path = ?1", [path])?;
        Ok(())
    }

    /// Marks or unmarks a file as a favorite; a file not seen before is remembered by its path.
    pub fn set_favorite(&self, path: &str, on: bool, unix_time: i64) -> Result<()> {
        let at = on.then_some(unix_time);
        self.db.execute(
            "INSERT INTO media (path, favorited_at) VALUES (?1, ?2)
             ON CONFLICT(path) DO UPDATE SET favorited_at = ?2",
            params![path, at],
        )?;
        Ok(())
    }

    /// Whether the file is a favorite.
    pub fn is_favorite(&self, path: &str) -> Result<bool> {
        Ok(self
            .db
            .query_row("SELECT favorited_at IS NOT NULL FROM media WHERE path = ?1", [path], |row| row.get(0))
            .optional()?
            .unwrap_or(false))
    }

    /// Marks or unmarks a playlist as a favorite.
    pub fn set_playlist_favorite(&self, id: i64, on: bool, unix_time: i64) -> Result<()> {
        self.db
            .execute("UPDATE playlists SET favorited_at = ?2 WHERE id = ?1", params![id, on.then_some(unix_time)])?;
        Ok(())
    }

    /// Whether the playlist is a favorite.
    pub fn is_playlist_favorite(&self, id: i64) -> Result<bool> {
        Ok(self
            .db
            .query_row("SELECT favorited_at IS NOT NULL FROM playlists WHERE id = ?1", [id], |row| row.get(0))
            .optional()?
            .unwrap_or(false))
    }

    /// Favorite files, the last marked first.
    pub fn favorites(&self, limit: usize) -> Result<Vec<MediaItem>> {
        self.media("WHERE favorited_at IS NOT NULL ORDER BY favorited_at DESC, path LIMIT ?1", [limit as i64])
    }

    /// Favorite playlists, the last marked first.
    pub fn favorite_playlists(&self, limit: usize) -> Result<Vec<Playlist>> {
        self.playlists_where("WHERE favorited_at IS NOT NULL ORDER BY favorited_at DESC, id LIMIT ?1", [limit as i64])
    }

    /// Forgets what was played, when and how far: Home, Recent and resume start empty again.
    /// Files outside the library folders, known only from being played, go altogether.
    pub fn clear_history(&self) -> Result<()> {
        self.db.execute_batch(
            "DELETE FROM media WHERE indexed = 0 AND favorited_at IS NULL;
             UPDATE media SET position = 0, last_played = NULL, play_count = 0, watched = 0;",
        )?;
        Ok(())
    }

    /// Stores the title and artist tags of `path`; empty strings clear them.
    pub fn set_tags(&self, path: &str, title: &str, artist: &str) -> Result<()> {
        let tag = |text: &str| Some(text).filter(|text| !text.is_empty()).map(str::to_owned);
        self.db.execute(
            "UPDATE media SET title = ?2, artist = ?3 WHERE path = ?1",
            params![path, tag(title), tag(artist)],
        )?;
        Ok(())
    }

    /// Stores the tags read from `path` after a scan and marks it read, so a rescan skips it.
    pub fn set_music_tags(&self, path: &str, tags: &MusicTags) -> Result<()> {
        self.db.execute(
            "UPDATE media SET artist = COALESCE(?2, artist), album = ?3, track = ?4, disc = ?5, tags_read = 1
             WHERE path = ?1",
            params![path, tags.artist, tags.album, tags.track, tags.disc],
        )?;
        Ok(())
    }

    /// Indexed songs whose tags have not been read yet.
    pub fn untagged_songs(&self) -> Result<Vec<String>> {
        self.strings("SELECT path FROM media WHERE indexed = 1 AND kind = 'audio' AND tags_read = 0 ORDER BY path", [])
    }

    /// Stores the length of `path` in seconds, once playback has reported it.
    pub fn set_duration(&self, path: &str, duration: f64) -> Result<()> {
        self.db.execute("UPDATE media SET duration = ?2 WHERE path = ?1", params![path, duration])?;
        Ok(())
    }

    /// What the index knows about `path`, if anything.
    pub fn media_item(&self, path: &str) -> Result<Option<MediaItem>> {
        Ok(self.media("WHERE path = ?1", [path])?.pop())
    }

    /// Length of `path` in seconds, if it is known.
    pub fn duration(&self, path: &str) -> Result<Option<f64>> {
        let found: Option<Option<f64>> =
            self.db.query_row("SELECT duration FROM media WHERE path = ?1", [path], |r| r.get(0)).optional()?;
        Ok(found.flatten())
    }

    pub fn position(&self, path: &str) -> Result<Option<f64>> {
        Ok(self.db.query_row("SELECT position FROM media WHERE path = ?1", [path], |r| r.get(0)).optional()?)
    }

    fn media(&self, clause: &str, params: impl rusqlite::Params) -> Result<Vec<MediaItem>> {
        let mut query = self.db.prepare(&format!("SELECT {} FROM media {clause}", MediaItem::COLUMNS))?;
        Ok(query.query_map(params, MediaItem::from_row)?.collect::<rusqlite::Result<_>>()?)
    }

    fn strings(&self, sql: &str, params: impl rusqlite::Params) -> Result<Vec<String>> {
        let mut query = self.db.prepare(sql)?;
        Ok(query.query_map(params, |row| row.get(0))?.collect::<rusqlite::Result<_>>()?)
    }
}

fn unix_seconds(time: SystemTime) -> Option<i64> {
    time.duration_since(UNIX_EPOCH).ok().map(|elapsed| elapsed.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xspf_lists_each_tracks_location_in_order() {
        let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<playlist xmlns="http://xspf.org/ns/0/" xmlns:vlc="http://www.videolan.org/vlc/playlist/ns/0/" version="1">
  <title>Playlist</title>
  <trackList>
    <track><location>file:///m/one%20song.flac</location><title>One</title><duration>182000</duration></track>
    <track><location>Films/A &amp; B.mkv</location></track>
    <track><title>no location</title></track>
    <track><location>https://example.com/live.m3u8</location></track>
  </trackList>
</playlist>"#;
        assert_eq!(
            xspf(text, Path::new("/home/me")).unwrap(),
            ["file:///m/one%20song.flac", "/home/me/Films/A & B.mkv", "https://example.com/live.m3u8"]
        );
        assert_eq!(xspf("#EXTM3U\n/m/one.flac\n", Path::new("/")), None);
        assert_eq!(xspf("<html/>", Path::new("/")), None);
    }

    #[test]
    fn m3u_lists_length_title_and_path() {
        let mut song = MediaItem::unindexed("/m/one.flac".to_owned());
        (song.title, song.artist, song.duration) = (Some("Song".to_owned()), Some("Band".to_owned()), Some(181.6));
        let film = MediaItem::unindexed("/v/A film.mkv".to_owned());
        let stream = MediaItem::unindexed("https://example.com/live.m3u8".to_owned());
        assert_eq!(
            m3u(&[song, film, stream]),
            "#EXTM3U\n#EXTINF:182,Band - Song\n/m/one.flac\n#EXTINF:-1,A film\n/v/A film.mkv\n#EXTINF:-1,live\nhttps://example.com/live.m3u8\n"
        );
        assert_eq!(m3u(&[]), "#EXTM3U\n");
    }

    #[test]
    fn resume_position_round_trip() {
        let lib = Library::open_in_memory().unwrap();
        assert_eq!(lib.position("/v/a.mkv").unwrap(), None);
        lib.save_position("/v/a.mkv", 12.5, 1).unwrap();
        lib.save_position("/v/a.mkv", 30.0, 2).unwrap();
        assert_eq!(lib.position("/v/a.mkv").unwrap(), Some(30.0));
        assert_eq!(lib.duration("/v/a.mkv").unwrap(), None);
        assert_eq!(lib.duration("/v/missing.mkv").unwrap(), None);
        lib.set_duration("/v/a.mkv", 90.5).unwrap();
        assert_eq!(lib.duration("/v/a.mkv").unwrap(), Some(90.5));
        assert_eq!(lib.media_item("/v/a.mkv").unwrap().map(|m| (m.position, m.duration)), Some((30.0, Some(90.5))));
        assert!(lib.media_item("/v/missing.mkv").unwrap().is_none());
    }

    #[test]
    fn reopening_keeps_schema_version() {
        let dir = std::env::temp_dir().join(format!("vlc2-lib-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("library.db");
        Library::open(&path).unwrap().save_position("x", 1.0, 1).unwrap();
        let lib = Library::open(&path).unwrap();
        assert_eq!(lib.position("x").unwrap(), Some(1.0));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// `root/` with Shows/S01/{e1.mkv,e2.MP4}, Shows/notes.txt, Music/a.flac, top.webm.
    fn sample_tree() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for file in ["Shows/S01/e1.mkv", "Shows/S01/e2.MP4", "Shows/notes.txt", "Music/a.flac", "top.webm"] {
            let path = dir.path().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"").unwrap();
        }
        dir
    }

    fn names(entries: &[Entry], root: &str) -> Vec<String> {
        entries
            .iter()
            .map(|entry| match entry {
                Entry::Folder(path) => format!("{}/", &path[root.len() + 1..]),
                Entry::Media(item) => item.path[root.len() + 1..].to_owned(),
            })
            .collect()
    }

    #[test]
    fn scan_indexes_media_and_lists_folders() {
        let dir = sample_tree();
        let root = dir.path().to_str().unwrap();
        let mut lib = Library::open_in_memory().unwrap();
        assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 4, removed: 0 });
        assert_eq!(lib.roots().unwrap(), [root]);

        assert_eq!(
            names(&lib.folder(root, SortOrder::default(), None).unwrap(), root),
            ["Music/", "Shows/", "top.webm"]
        );
        assert_eq!(
            names(&lib.folder(&format!("{root}/Shows"), SortOrder::default(), None).unwrap(), root),
            ["Shows/S01/"]
        );
        let season = lib.folder(&format!("{root}/Shows/S01/"), SortOrder::default(), None).unwrap();
        assert_eq!(names(&season, root), ["Shows/S01/e1.mkv", "Shows/S01/e2.MP4"]);
        assert!(matches!(&season[0], Entry::Media(item) if item.kind == MediaKind::Video && item.position == 0.0));
        let music = lib.folder(&format!("{root}/Music"), SortOrder::default(), None).unwrap();
        assert!(matches!(&music[0], Entry::Media(item) if item.kind == MediaKind::Audio));

        // A kind keeps only that media, and only the folders that hold some.
        let videos = lib.folder(root, SortOrder::default(), Some(MediaKind::Video)).unwrap();
        assert_eq!(names(&videos, root), ["Shows/", "top.webm"]);
        let audio = lib.folder(root, SortOrder::default(), Some(MediaKind::Audio)).unwrap();
        assert_eq!(names(&audio, root), ["Music/"]);
        assert!(lib.folder(&format!("{root}/Music"), SortOrder::default(), Some(MediaKind::Video)).unwrap().is_empty());
    }

    #[test]
    fn a_loose_file_keeps_out_of_scanned_folders() {
        let dir = sample_tree();
        let root = dir.path().to_str().unwrap();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        let inside = dir.path().join("top.webm");
        assert!(lib.add_loose_file(&inside).unwrap());
        let listed = lib.folder(root, SortOrder::default(), None).unwrap();
        assert!(
            listed.iter().any(|entry| matches!(entry, Entry::Media(item) if item.path == inside.to_string_lossy()))
        );

        let outside = tempfile::tempdir().unwrap();
        let loose = outside.path().join("song.mp3");
        std::fs::write(&loose, b"").unwrap();
        assert!(lib.add_loose_file(&loose).unwrap());
        assert!(!lib.add_loose_file(&dir.path().join("notes.txt")).unwrap());
        assert!(lib.roots().unwrap().contains(&LOOSE_ROOT.to_owned()));
        let files = lib.folder(LOOSE_ROOT, SortOrder::default(), None).unwrap();
        assert!(
            matches!(&files[..], [Entry::Media(item)] if item.path == loose.to_string_lossy() && item.kind == MediaKind::Audio)
        );

        lib.scan(dir.path(), false).unwrap();
        assert_eq!(lib.folder(LOOSE_ROOT, SortOrder::default(), None).unwrap().len(), 1);
    }

    #[test]
    fn a_folder_summary_counts_everything_below_it() {
        let dir = sample_tree();
        let root = dir.path().to_str().unwrap();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        lib.set_duration(&format!("{root}/Shows/S01/e1.mkv"), 1200.0).unwrap();
        lib.set_duration(&format!("{root}/Music/a.flac"), 200.5).unwrap();
        assert_eq!(
            lib.folder_summary(root).unwrap(),
            FolderSummary { videos: 3, songs: 1, folders: 3, duration: 1400.5 },
            "Shows, Shows/S01 and Music"
        );
        assert_eq!(
            lib.folder_summary(&format!("{root}/Shows/")).unwrap(),
            FolderSummary { videos: 2, songs: 0, folders: 1, duration: 1200.0 }
        );
        assert_eq!(
            lib.folder_summary(&format!("{root}/Sho")).unwrap(),
            FolderSummary::default(),
            "a name prefix is not a folder"
        );
    }

    #[test]
    fn a_root_folder_summary_excludes_the_root_itself() {
        let lib = Library::open_in_memory().unwrap();
        lib.db
            .execute(
                "INSERT INTO media (path, folder, kind, duration, indexed) VALUES
             ('/movie.mkv', '/', 'video', 30, 1),
             ('/Music/song.flac', '/Music', 'audio', 60, 1),
             ('/outside.mkv', '/', 'video', 100, 0)",
                [],
            )
            .unwrap();
        assert_eq!(lib.folder_summary("/").unwrap(), FolderSummary { videos: 1, songs: 1, folders: 1, duration: 90.0 });
        assert_eq!(lib.folder_summary("").unwrap(), FolderSummary::default());
    }

    #[test]
    fn hidden_files_and_folders_are_indexed_only_on_request() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.mkv", ".b.mkv", ".hidden/c.mkv", "shown/.d.mp3", "shown/e.mp3"] {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"").unwrap();
        }
        let mut lib = Library::open_in_memory().unwrap();
        assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 2, removed: 0 });
        assert_eq!(lib.scan(dir.path(), true).unwrap(), ScanReport { added: 3, removed: 0 });
        assert_eq!(
            lib.scan(dir.path(), false).unwrap(),
            ScanReport { added: 0, removed: 3 },
            "turning it off forgets them again"
        );
    }

    #[test]
    fn rescan_adds_new_files_and_drops_deleted_ones() {
        let dir = sample_tree();
        let root = dir.path().to_str().unwrap();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        lib.save_position(&format!("{root}/top.webm"), 42.0, 7).unwrap();

        std::fs::remove_file(dir.path().join("Shows/S01/e1.mkv")).unwrap();
        std::fs::write(dir.path().join("Music/b.mp3"), b"").unwrap();
        assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 1, removed: 1 });
        assert_eq!(
            names(&lib.folder(&format!("{root}/Shows/S01"), SortOrder::default(), None).unwrap(), root),
            ["Shows/S01/e2.MP4"]
        );
        assert_eq!(
            names(&lib.folder(&format!("{root}/Music"), SortOrder::default(), None).unwrap(), root),
            ["Music/a.flac", "Music/b.mp3"]
        );
        // A rescan keeps what is known about the files that are still there.
        assert_eq!(lib.position(&format!("{root}/top.webm")).unwrap(), Some(42.0));
        assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 0, removed: 0 });
    }

    #[test]
    fn search_matches_file_names_only() {
        let dir = sample_tree();
        let root = dir.path().to_str().unwrap();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        let found = |text: &str| {
            lib.search(text, SortOrder::default())
                .unwrap()
                .into_iter()
                .map(|m| m.path[root.len() + 1..].to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(found("E2"), ["Shows/S01/e2.MP4"]);
        assert_eq!(found("shows"), Vec::<String>::new());
        assert_eq!(found("."), ["Music/a.flac", "Shows/S01/e1.mkv", "Shows/S01/e2.MP4", "top.webm"]);
    }

    #[test]
    fn home_rows_follow_playback_history() {
        let lib = Library::open_in_memory().unwrap();
        for (path, time) in [("/v/a.mkv", 10), ("/v/b.mkv", 20), ("/m/x.flac", 30), ("/m/y.mp3", 40), ("/m/x.flac", 50)]
        {
            lib.record_play(path, time).unwrap();
        }
        lib.save_position("/v/a.mkv", 300.0, 60).unwrap();
        lib.save_position("/v/b.mkv", 0.0, 70).unwrap();
        lib.set_duration("/v/a.mkv", 1200.0).unwrap();
        let watching = lib.continue_watching(10).unwrap();
        assert_eq!((watching[0].duration, watching[0].progress()), (Some(1200.0), 0.25));
        assert_eq!(lib.listen_again(1).unwrap()[0].progress(), 0.0);

        lib.set_tags("/m/x.flac", "untangle", "juxtopposed").unwrap();
        lib.set_tags("/m/y.mp3", "", "").unwrap();
        let songs = lib.listen_again(10).unwrap();
        assert_eq!((songs[0].title.as_deref(), songs[0].artist.as_deref()), (Some("untangle"), Some("juxtopposed")));
        assert_eq!((songs[1].title.as_deref(), songs[1].artist.as_deref()), (None, None));

        let paths = |items: Vec<MediaItem>| items.into_iter().map(|m| m.path).collect::<Vec<_>>();
        assert_eq!(paths(lib.continue_watching(10).unwrap()), ["/v/a.mkv"]);
        assert_eq!(paths(lib.listen_again(10).unwrap()), ["/m/x.flac", "/m/y.mp3"]);
        assert_eq!(paths(lib.listen_again(1).unwrap()), ["/m/x.flac"]);
        assert_eq!(lib.frequent_folders(10).unwrap(), ["/m", "/v"]);
    }

    #[test]
    fn frequent_playlists_and_artists_follow_plays() {
        let mut lib = Library::open_in_memory().unwrap();
        for (path, artist) in [("/m/a.flac", "Zed"), ("/m/b.flac", "abba"), ("/m/c.flac", "abba"), ("/m/d.flac", "")] {
            lib.record_play(path, 1).unwrap();
            lib.set_tags(path, path, artist).unwrap();
        }
        lib.record_play("/m/a.flac", 2).unwrap();
        lib.record_play("/m/a.flac", 3).unwrap();
        lib.record_play("/v/x.mkv", 4).unwrap();
        assert_eq!(lib.frequent_artists(10).unwrap(), ["Zed", "abba"]);
        assert_eq!(lib.frequent_artists(1).unwrap(), ["Zed"]);
        let titles = |items: Vec<MediaItem>| items.into_iter().map(|m| m.path).collect::<Vec<_>>();
        assert_eq!(titles(lib.artist_songs("abba").unwrap()), ["/m/b.flac", "/m/c.flac"]);

        let small = lib.create_playlist("small", &["/m/b.flac".into(), "/m/c.flac".into()]).unwrap();
        let big = lib.create_playlist("big", &["/m/a.flac".into()]).unwrap();
        lib.create_playlist("unplayed", &["/m/never.flac".into()]).unwrap();
        let ids = |lists: Vec<Playlist>| lists.into_iter().map(|p| (p.id, p.length)).collect::<Vec<_>>();
        assert_eq!(ids(lib.frequent_playlists(10).unwrap()), [(big, 1), (small, 2)]);
        assert_eq!(lib.playlists().unwrap().len(), 3);
        assert_eq!(lib.media_count().unwrap(), 0, "played files outside the library folders are not counted");
    }

    #[test]
    fn playlists_of_urls_are_streams() {
        let mut lib = Library::open_in_memory().unwrap();
        let radio =
            lib.create_playlist("Radio", &["https://a.example/live".into(), "rtsp://b.example/cam".into()]).unwrap();
        lib.create_playlist("Mixed", &["https://a.example/live".into(), "/m/a.flac".into()]).unwrap();
        lib.create_playlist("Empty", &[]).unwrap();
        let tv = lib.create_playlist("TV", &["udp://@239.0.0.1:1234".into()]).unwrap();
        let streams =
            |lists: Vec<Playlist>| lists.into_iter().filter(|p| p.streams).map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(streams(lib.playlists().unwrap()), ["Radio", "TV"]);
        let latest = lib.latest_streams(10).unwrap();
        assert_eq!(latest.iter().map(|p| p.id).collect::<Vec<_>>(), [tv, radio]);
        assert_eq!(lib.latest_streams(1).unwrap().len(), 1);
    }

    fn item(path: &str) -> MediaItem {
        MediaItem::unindexed(path.to_owned())
    }

    fn sorted(order: &str, mut items: Vec<MediaItem>) -> Vec<String> {
        SortOrder::from_name(order).sort(&mut items);
        items.into_iter().map(|item| item.path[3..].to_owned()).collect()
    }

    #[test]
    fn sort_orders() {
        let items = || {
            vec![
                MediaItem { modified: Some(30), artist: Some("Zed".into()), ..item("/v/b.mkv") },
                MediaItem { modified: Some(10), position: 5.0, artist: Some("abba".into()), ..item("/v/C.mkv") },
                MediaItem { modified: Some(20), watched: true, ..item("/v/a.mkv") },
                MediaItem { modified: Some(20), artist: Some("Abba".into()), ..item("/v/d.mkv") },
            ]
        };
        assert_eq!(sorted("title", items()), ["a.mkv", "b.mkv", "C.mkv", "d.mkv"]);
        assert_eq!(sorted("no such order", items()), ["a.mkv", "b.mkv", "C.mkv", "d.mkv"]);
        assert_eq!(sorted("title-desc", items()), ["d.mkv", "C.mkv", "b.mkv", "a.mkv"]);
        assert_eq!(sorted("unwatched", items()), ["b.mkv", "d.mkv", "a.mkv", "C.mkv"]);
        assert_eq!(sorted("watched", items()), ["a.mkv", "C.mkv", "b.mkv", "d.mkv"]);
        assert_eq!(sorted("newest", items()), ["b.mkv", "a.mkv", "d.mkv", "C.mkv"]);
        assert_eq!(sorted("oldest", items()), ["C.mkv", "a.mkv", "d.mkv", "b.mkv"]);
        assert_eq!(sorted("artist", items()), ["a.mkv", "C.mkv", "d.mkv", "b.mkv"]);
        assert_eq!(sorted("artist-desc", items()), ["b.mkv", "d.mkv", "C.mkv", "a.mkv"]);
    }

    #[test]
    fn album_track_and_disc_orders() {
        let song = |path: &str, album: &str, disc, track| MediaItem {
            album: Some(album.to_owned()).filter(|album| !album.is_empty()),
            disc,
            track,
            ..item(path)
        };
        let items = || {
            vec![
                song("/m/a.mp3", "Zoo", Some(1), Some(2)),
                song("/m/b.mp3", "abbey", Some(2), Some(1)),
                song("/m/c.mp3", "Abbey", Some(1), Some(9)),
                song("/m/d.mp3", "", None, None),
                song("/m/e.mp3", "Zoo", Some(1), Some(1)),
            ]
        };
        assert_eq!(sorted("album", items()), ["d.mp3", "c.mp3", "b.mp3", "e.mp3", "a.mp3"]);
        assert_eq!(sorted("album-desc", items()), ["e.mp3", "a.mp3", "c.mp3", "b.mp3", "d.mp3"]);
        assert_eq!(sorted("track", items()), ["e.mp3", "b.mp3", "a.mp3", "c.mp3", "d.mp3"]);
        assert_eq!(sorted("track-desc", items()), ["c.mp3", "a.mp3", "e.mp3", "b.mp3", "d.mp3"]);
        assert_eq!(sorted("disc", items()), ["e.mp3", "a.mp3", "c.mp3", "b.mp3", "d.mp3"]);
        assert_eq!(sorted("disc-desc", items()), ["b.mp3", "e.mp3", "a.mp3", "c.mp3", "d.mp3"]);
    }

    #[test]
    fn music_tags_are_read_once() {
        let dir = sample_tree();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        let songs = lib.untagged_songs().unwrap();
        assert!(!songs.is_empty() && songs.iter().all(|path| MediaKind::of(Path::new(path)) == Some(MediaKind::Audio)));
        let tags = MusicTags { artist: None, album: Some("Record".into()), track: Some(3), disc: Some(1) };
        lib.set_music_tags(&songs[0], &tags).unwrap();
        lib.set_tags(&songs[0], "", "Band").unwrap();
        lib.set_music_tags(&songs[0], &tags).unwrap();
        let item = lib.media_item(&songs[0]).unwrap().unwrap();
        assert_eq!(
            (item.album.as_deref(), item.track, item.disc, item.artist.as_deref()),
            (Some("Record"), Some(3), Some(1), Some("Band"))
        );
        assert!(!lib.untagged_songs().unwrap().contains(&songs[0]), "a rescan does not read it again");
        lib.scan(dir.path(), false).unwrap();
        assert!(!lib.untagged_songs().unwrap().contains(&songs[0]));
    }

    #[test]
    fn marking_as_watched_fills_the_progress_until_played_again() {
        let dir = sample_tree();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        let path = dir.path().join("top.webm").to_string_lossy().into_owned();
        let top = |lib: &Library| lib.search("top", SortOrder::default()).unwrap().remove(0);
        assert!(top(&lib).modified.is_some_and(|time| time > 1_600_000_000));

        lib.save_position(&path, 40.0, 1).unwrap();
        lib.set_duration(&path, 100.0).unwrap();
        lib.mark_watched(&path).unwrap();
        assert_eq!((top(&lib).progress(), top(&lib).position), (1.0, 0.0));
        assert!(lib.continue_watching(5).unwrap().is_empty());

        lib.save_position(&path, 10.0, 2).unwrap();
        assert_eq!(top(&lib).progress(), 0.1);
    }

    #[test]
    fn playlists_keep_their_entries_in_order() {
        let mut lib = Library::open_in_memory().unwrap();
        lib.save_position("/v/b.mkv", 12.0, 1).unwrap();
        let paths = ["/v/b.mkv".to_owned(), "https://example.com/a.mp3".to_owned()];
        let zed = lib.create_playlist("zed", &paths).unwrap();
        let abc = lib.create_playlist("Abc", &[]).unwrap();
        lib.add_to_playlist(zed, "/v/a.mkv").unwrap();
        lib.add_to_playlist(abc, "/v/a.mkv").unwrap();
        lib.add_to_playlist(999, "/v/a.mkv").unwrap();

        let listed = lib.playlists().unwrap();
        assert_eq!(
            listed,
            [
                Playlist { id: abc, name: "Abc".into(), length: 1, streams: false, image: None },
                Playlist { id: zed, name: "zed".into(), length: 3, streams: false, image: None }
            ]
        );
        let items = lib.playlist_items(zed).unwrap();
        let entries: Vec<_> = items.iter().map(|item| (item.path.as_str(), item.kind, item.position)).collect();
        assert_eq!(
            entries,
            [
                ("/v/b.mkv", MediaKind::Video, 12.0),
                ("https://example.com/a.mp3", MediaKind::Audio, 0.0),
                ("/v/a.mkv", MediaKind::Video, 0.0)
            ]
        );

        lib.remove_from_playlist(zed, 1).unwrap();
        lib.remove_from_playlist(zed, 5).unwrap();
        let paths: Vec<_> = lib.playlist_items(zed).unwrap().into_iter().map(|item| item.path).collect();
        assert_eq!(paths, ["/v/b.mkv", "/v/a.mkv"]);
        assert_eq!(lib.newest_playlist("/v/a.mkv").unwrap(), Some(abc.max(zed)));
        assert_eq!(lib.newest_playlist("/nowhere").unwrap(), None);
        // A later entry goes after the others even with a gap in the positions.
        lib.add_to_playlist(zed, "/v/c.mkv").unwrap();
        let paths: Vec<_> = lib.playlist_items(zed).unwrap().into_iter().map(|item| item.path).collect();
        assert_eq!(paths, ["/v/b.mkv", "/v/a.mkv", "/v/c.mkv"]);
        lib.rename_playlist(zed, "Best of").unwrap();
        lib.move_playlist_item(zed, 2, 0).unwrap();
        let paths: Vec<_> = lib.playlist_items(zed).unwrap().into_iter().map(|item| item.path).collect();
        assert_eq!(paths, ["/v/c.mkv", "/v/b.mkv", "/v/a.mkv"]);
        lib.set_playlist_image(zed, "/pictures/cover.png").unwrap();
        assert_eq!(
            lib.playlists().unwrap()[1],
            Playlist {
                id: zed,
                name: "Best of".into(),
                length: 3,
                streams: false,
                image: Some("/pictures/cover.png".into())
            }
        );

        lib.delete_playlist(zed).unwrap();
        assert_eq!(lib.playlists().unwrap().len(), 1);
        assert!(lib.playlist_items(zed).unwrap().is_empty());
    }

    #[test]
    fn recent_lists_played_files_newest_first() {
        let dir = sample_tree();
        let mut lib = Library::open_in_memory().unwrap();
        lib.scan(dir.path(), false).unwrap();
        lib.save_position("/elsewhere/old.mkv", 1.0, 10).unwrap();
        lib.save_position("https://example.com/live", 0.0, 30).unwrap();
        lib.save_position(&dir.path().join("top.webm").to_string_lossy(), 5.0, 20).unwrap();
        let paths = |limit| lib.recent(limit).unwrap().into_iter().map(|item| item.path).collect::<Vec<_>>();
        assert_eq!(
            paths(2),
            ["https://example.com/live".to_owned(), dir.path().join("top.webm").to_string_lossy().into_owned()]
        );
        assert_eq!(paths(10).len(), 3);

        lib.clear_history().unwrap();
        assert!(paths(10).is_empty());
        assert!(lib.continue_watching(10).unwrap().is_empty());
        let root = dir.path().to_str().unwrap();
        assert_eq!(
            names(&lib.folder(root, SortOrder::default(), None).unwrap(), root),
            ["Music/", "Shows/", "top.webm"]
        );
    }

    #[test]
    fn bookmarks_are_kept_per_file_in_playing_order() {
        let lib = Library::open_in_memory().unwrap();
        let late = lib.add_bookmark("/a.mkv", 44.125, "Second").unwrap();
        let early = lib.add_bookmark("/a.mkv", 42.023, "First").unwrap();
        lib.add_bookmark("/b.mkv", 1.0, "Other file").unwrap();
        assert_eq!(
            lib.bookmarks("/a.mkv").unwrap(),
            [
                Bookmark { id: early, position: 42.023, title: "First".into() },
                Bookmark { id: late, position: 44.125, title: "Second".into() },
            ]
        );
        lib.remove_bookmark(early).unwrap();
        assert_eq!(lib.bookmarks("/a.mkv").unwrap(), [Bookmark { id: late, position: 44.125, title: "Second".into() }]);
        assert_eq!(lib.bookmarks("/b.mkv").unwrap().len(), 1);
        assert!(lib.bookmarks("/c.mkv").unwrap().is_empty());
    }

    /// Migrations are only ever appended: a database left by any earlier
    /// version must open, whatever step it stopped at.
    #[test]
    fn databases_of_every_earlier_version_open() {
        let dir = tempfile::tempdir().unwrap();
        for version in 0..=MIGRATIONS.len() {
            let path = dir.path().join(format!("v{version}.db"));
            let db = Connection::open(&path).unwrap();
            for sql in &MIGRATIONS[..version] {
                db.execute_batch(sql).unwrap();
            }
            db.pragma_update(None, "user_version", version as i64).unwrap();
            drop(db);
            let mut lib = Library::open(&path).unwrap_or_else(|err| panic!("version {version}: {err}"));
            lib.create_playlist("p", &[]).unwrap();
            lib.attach(Attachment::Subtitle, "/v/a.mkv", &["/s/a.srt".into()]).unwrap();
            lib.attach(Attachment::Audio, "/v/a.mkv", &["/s/a.mka".into()]).unwrap();
        }
        assert!(MIGRATIONS[4].contains("CREATE TABLE playlists"), "the fifth migration is the playlists one");
    }

    #[test]
    fn files_match_videos_by_name() {
        let subs: Vec<String> = [
            "The_Wand_S01E01_Spanish.srt",
            "the_wand_s01e01.SRT",
            "The_Wand_S01E010.srt",
            "The_Wand_S01E01.en.ass",
            "The_Wand_S01E02.srt",
            "notes.txt",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            matching_files("/v/The_Wand_S01E01.mp4", &subs),
            ["the_wand_s01e01.SRT", "The_Wand_S01E01_Spanish.srt", "The_Wand_S01E01.en.ass"]
        );
        assert_eq!(matching_files("The_Wand_S01E02.mkv", &subs), ["The_Wand_S01E02.srt"]);
        assert!(matching_files("The_Wand_S01E03.mkv", &subs).is_empty());
        assert!(is_subtitle(Path::new("/s/a.VTT")) && !is_subtitle(Path::new("/s/a.mp4")));
    }

    #[test]
    fn attached_files_are_replaced_as_a_set_per_kind() {
        let mut lib = Library::open_in_memory().unwrap();
        let (sub, audio) = (Attachment::Subtitle, Attachment::Audio);
        assert!(lib.attached(sub, "/v/a.mkv").unwrap().is_empty());
        lib.attach(sub, "/v/a.mkv", &["/s/b.srt".into(), "/s/a.srt".into()]).unwrap();
        lib.attach(sub, "/v/other.mkv", &["/s/c.srt".into()]).unwrap();
        assert_eq!(lib.attached(sub, "/v/a.mkv").unwrap(), ["/s/b.srt", "/s/a.srt"]);
        lib.attach(sub, "/v/a.mkv", &["/s/a.srt".into()]).unwrap();
        assert_eq!(lib.attached(sub, "/v/a.mkv").unwrap(), ["/s/a.srt"]);
        assert_eq!(lib.attached(sub, "/v/other.mkv").unwrap(), ["/s/c.srt"]);
        // Audio tracks are kept apart from subtitles.
        lib.attach(audio, "/v/a.mkv", &["/s/a.French.mka".into()]).unwrap();
        assert_eq!(lib.attached(audio, "/v/a.mkv").unwrap(), ["/s/a.French.mka"]);
        assert_eq!(lib.attached(sub, "/v/a.mkv").unwrap(), ["/s/a.srt"]);
        assert!(audio.accepts(Path::new("/s/a.AC3")) && !audio.accepts(Path::new("/s/a.srt")));
        assert!(sub.accepts(Path::new("/s/a.srt")) && !sub.accepts(Path::new("/s/a.mka")));
    }

    #[test]
    fn media_kind_comes_from_the_extension() {
        assert_eq!(MediaKind::of(Path::new("/a/Film.MKV")), Some(MediaKind::Video));
        assert_eq!(MediaKind::of(Path::new("song.opus")), Some(MediaKind::Audio));
        assert_eq!(MediaKind::of(Path::new("cover.jpg")), None);
        assert_eq!(MediaKind::of(Path::new("README")), None);
    }

    #[test]
    fn favorites_are_marked_listed_last_first_and_unmarked() {
        let mut lib = Library::open_in_memory().unwrap();
        lib.set_favorite("/m/a.mkv", true, 10).unwrap();
        lib.set_favorite("/m/b.mkv", true, 20).unwrap();
        assert!(lib.is_favorite("/m/a.mkv").unwrap());
        assert!(!lib.is_favorite("/m/c.mkv").unwrap());
        let paths: Vec<String> = lib.favorites(10).unwrap().into_iter().map(|item| item.path).collect();
        assert_eq!(paths, ["/m/b.mkv", "/m/a.mkv"]);
        lib.set_favorite("/m/b.mkv", false, 30).unwrap();
        assert!(!lib.is_favorite("/m/b.mkv").unwrap());
        assert_eq!(lib.favorites(10).unwrap().len(), 1);
        let id = lib.create_playlist("Trip", &["/m/a.mkv".to_owned()]).unwrap();
        lib.set_playlist_favorite(id, true, 40).unwrap();
        assert!(lib.is_playlist_favorite(id).unwrap());
        assert_eq!(lib.favorite_playlists(10).unwrap()[0].name, "Trip");
    }

    #[test]
    fn a_favorite_survives_play_history_and_clearing_it() {
        let lib = Library::open_in_memory().unwrap();
        lib.set_favorite("https://x.example/live", true, 10).unwrap();
        lib.save_position("https://x.example/live", 5.0, 11).unwrap();
        lib.clear_history().unwrap();
        assert!(lib.is_favorite("https://x.example/live").unwrap());
    }

    #[test]
    fn a_rescan_keeps_favorites_and_a_removed_file_drops_out() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.mkv"), b"").unwrap();
        std::fs::write(dir.path().join("b.mkv"), b"").unwrap();
        let mut lib = Library::open_in_memory().unwrap();
        let root = dir.path().display().to_string();
        lib.scan(dir.path(), false).unwrap();
        let (a, b) = (format!("{root}/a.mkv"), format!("{root}/b.mkv"));
        lib.set_favorite(&a, true, 1).unwrap();
        lib.set_favorite(&b, true, 2).unwrap();
        std::fs::remove_file(&b).unwrap();
        lib.scan(dir.path(), false).unwrap();
        assert!(lib.is_favorite(&a).unwrap());
        assert!(lib.favorites(10).unwrap().iter().all(|item| item.path != b));
    }

    #[test]
    fn folder_artwork_takes_vlcs_names_in_its_order_whatever_the_case() {
        let dir = tempfile::tempdir().unwrap();
        let song = dir.path().join("01 Song.flac");
        std::fs::write(&song, b"").unwrap();
        assert_eq!(folder_artwork(&song), None);
        std::fs::write(dir.path().join("Front.JPG"), b"").unwrap();
        std::fs::write(dir.path().join("poster.jpg"), b"").unwrap();
        assert_eq!(folder_artwork(&song), Some(dir.path().join("Front.JPG")));
        std::fs::write(dir.path().join("Cover.jpg"), b"").unwrap();
        assert_eq!(folder_artwork(&song), Some(dir.path().join("Cover.jpg")));
    }
}
