//! Playlists and their ordered entries.

use rusqlite::{OptionalExtension, params};

use crate::{Library, MediaItem, Result};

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

impl Library {
    /// Saves a new playlist with these entries (paths or URLs, in order) and returns its id.
    pub fn create_playlist(&mut self, name: &str, paths: &[String]) -> Result<i64> {
        let tx = self.db.transaction()?;
        tx.execute("INSERT INTO playlists (name) VALUES (?1)", [name])?;
        let id = tx.last_insert_rowid();
        write_list(&tx, "playlist_items", "playlist", &id, paths)?;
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

    /// Stores the playlist's picture, a filesystem path.
    pub fn set_playlist_image(&self, id: i64, path: &str) -> Result<()> {
        self.db.execute("UPDATE playlists SET image = ?2 WHERE id = ?1", params![id, path])?;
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
        write_list(&tx, "playlist_items", "playlist", &id, &paths)?;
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
        self.playlists_where("WHERE streams ORDER BY id DESC LIMIT ?1", [limit as i64])
    }

    pub(crate) fn playlists_where(&self, clause: &str, params: impl rusqlite::Params) -> Result<Vec<Playlist>> {
        let mut query = self.db.prepare(&format!(
            "SELECT id, name, length, streams, image FROM (SELECT *, (length > 0 AND local = 0) AS streams FROM (
                SELECT id, name, image,
                    (SELECT COUNT(*) FROM playlist_items WHERE playlist = playlists.id) AS length,
                    (SELECT COUNT(*) FROM playlist_items WHERE playlist = playlists.id AND path LIKE '/%') AS local,
                    (SELECT coalesce(sum(media.play_count), 0) FROM playlist_items JOIN media ON media.path = playlist_items.path
                     WHERE playlist = playlists.id) AS plays,
                    favorited_at
                FROM playlists)) {clause}"
        ))?;
        let rows = query.query_map(params, |row| {
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                length: row.get::<_, i64>(2)? as usize,
                streams: row.get(3)?,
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

    /// Playback order without reading metadata or changing the saved playlist.
    pub fn playlist_paths(&self, id: i64, shuffle: bool) -> Result<Vec<String>> {
        let order = if shuffle { "random()" } else { "position" };
        self.strings(&format!("SELECT path FROM playlist_items WHERE playlist = ?1 ORDER BY {order}"), [id])
    }

    /// The entries of a playlist in order, with what the index knows about each.
    pub fn playlist_items(&self, id: i64) -> Result<Vec<MediaItem>> {
        let paths = self.playlist_paths(id, false)?;
        paths
            .into_iter()
            .map(|path| Ok(self.media_item(&path)?.unwrap_or_else(|| MediaItem::unindexed(path))))
            .collect()
    }
}

/// Replaces the paths that `owner` holds in the ordered list `table` (`owner_column`, `position`, `path`).
pub(crate) fn write_list(
    tx: &rusqlite::Transaction<'_>,
    table: &str,
    owner_column: &str,
    owner: &dyn rusqlite::ToSql,
    paths: &[String],
) -> rusqlite::Result<()> {
    tx.execute(&format!("DELETE FROM {table} WHERE {owner_column} = ?1"), [owner])?;
    let mut insert =
        tx.prepare(&format!("INSERT INTO {table} ({owner_column}, position, path) VALUES (?1, ?2, ?3)"))?;
    for (position, path) in paths.iter().enumerate() {
        insert.execute(params![owner, position as i64, path])?;
    }
    Ok(())
}
