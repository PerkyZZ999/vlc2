//! Media library store (SQLite): the indexed folders, what was played and
//! where playback stopped.

mod attachments;
mod files;
mod history;
mod index;
mod media;
mod playlists;
mod schema;

use std::path::Path;

use rusqlite::{Connection, OptionalExtension};

pub use attachments::{Attachment, Bookmark};
pub use files::{folder_artwork, m3u, matching_files, xspf};
pub use index::{Entry, FolderSummary, ScanReport};
pub use media::{MediaItem, MediaKind, MusicTags, SortOrder};
pub use playlists::Playlist;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("library database: {0}")]
    Db(#[from] rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Library root that holds files added one at a time, outside the scanned folders.
pub const LOOSE_ROOT: &str = "vlc2:files";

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

    fn media(&self, clause: &str, params: impl rusqlite::Params) -> Result<Vec<MediaItem>> {
        let mut query = self.db.prepare(&format!("SELECT {} FROM media {clause}", MediaItem::COLUMNS))?;
        Ok(query.query_map(params, MediaItem::from_row)?.collect::<rusqlite::Result<_>>()?)
    }

    /// The truth value of the one-column query `sql`; false when it finds no row.
    fn holds(&self, sql: &str, params: impl rusqlite::Params) -> Result<bool> {
        Ok(self.db.query_row(sql, params, |row| row.get(0)).optional()?.unwrap_or(false))
    }

    fn strings(&self, sql: &str, params: impl rusqlite::Params) -> Result<Vec<String>> {
        let mut query = self.db.prepare(sql)?;
        Ok(query.query_map(params, |row| row.get(0))?.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests;
