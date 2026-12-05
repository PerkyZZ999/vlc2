//! The database schema and its migrations.

use rusqlite::Connection;

use crate::{Library, Result};

pub(crate) const MIGRATIONS: &[&str] = &[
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
    // are history of files outside the library folders. A scan marks the files of
    // its folder 2 while it runs, and deletes those still marked at the end.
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

impl Library {
    pub(crate) fn init(db: Connection) -> Result<Self> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            db.execute_batch(sql)?;
            db.pragma_update(None, "user_version", (i + 1) as i64)?;
        }
        Ok(Self { db })
    }
}
