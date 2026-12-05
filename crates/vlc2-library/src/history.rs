//! What was played, where it stopped, favorites and tags.

use std::path::Path;

use rusqlite::params;

use crate::{Library, MediaItem, MediaKind, MusicTags, Playlist, Result};

impl Library {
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

    /// Counts a playback of `path` that started at `unix_time`.
    pub fn record_play(&self, path: &str, unix_time: i64) -> Result<()> {
        let file = Path::new(path);
        let kind = MediaKind::of(file).unwrap_or_default();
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
        self.holds("SELECT favorited_at IS NOT NULL FROM media WHERE path = ?1", [path])
    }

    /// Marks or unmarks a playlist as a favorite.
    pub fn set_playlist_favorite(&self, id: i64, on: bool, unix_time: i64) -> Result<()> {
        self.db
            .execute("UPDATE playlists SET favorited_at = ?2 WHERE id = ?1", params![id, on.then_some(unix_time)])?;
        Ok(())
    }

    /// Whether the playlist is a favorite.
    pub fn is_playlist_favorite(&self, id: i64) -> Result<bool> {
        self.holds("SELECT favorited_at IS NOT NULL FROM playlists WHERE id = ?1", [id])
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
        Ok(self.media_item(path)?.and_then(|item| item.duration))
    }

    /// Where playback of `path` stopped, in seconds, if the index knows the file.
    pub fn position(&self, path: &str) -> Result<Option<f64>> {
        Ok(self.media_item(path)?.map(|item| item.position))
    }
}
