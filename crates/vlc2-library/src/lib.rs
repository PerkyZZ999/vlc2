//! Media library store (SQLite). Slice S0 provides the schema and resume
//! positions; scanning, thumbnails and playlists arrive in S4/S5.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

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
];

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

    /// Stores the playback position (seconds) for resume.
    pub fn save_position(&self, path: &str, position: f64, unix_time: i64) -> Result<()> {
        self.db.execute(
            "INSERT INTO media (path, position, last_played) VALUES (?1, ?2, ?3)
             ON CONFLICT(path) DO UPDATE SET position = ?2, last_played = ?3",
            params![path, position, unix_time],
        )?;
        Ok(())
    }

    pub fn position(&self, path: &str) -> Result<Option<f64>> {
        Ok(self
            .db
            .query_row("SELECT position FROM media WHERE path = ?1", [path], |r| r.get(0))
            .optional()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_position_round_trip() {
        let lib = Library::open_in_memory().unwrap();
        assert_eq!(lib.position("/v/a.mkv").unwrap(), None);
        lib.save_position("/v/a.mkv", 12.5, 1).unwrap();
        lib.save_position("/v/a.mkv", 30.0, 2).unwrap();
        assert_eq!(lib.position("/v/a.mkv").unwrap(), Some(30.0));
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
}
