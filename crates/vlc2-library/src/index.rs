//! Indexing the library folders and listing what they hold.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, params};
use walkdir::WalkDir;

use crate::{LOOSE_ROOT, Library, MediaItem, MediaKind, Result, SortOrder};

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

impl Library {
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
            index_file(&tx, file.path(), kind, &folder)?;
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
        index_file(&tx, path, kind, LOOSE_ROOT)?;
        tx.execute("INSERT OR IGNORE INTO roots (path) VALUES (?1)", [LOOSE_ROOT])?;
        tx.commit()?;
        Ok(true)
    }

    /// The library folders, in the order they sort.
    pub fn roots(&self) -> Result<Vec<String>> {
        self.strings("SELECT path FROM roots ORDER BY path", [])
    }

    /// Whether this folder or a descendant contains indexed media of the requested kind.
    pub fn holds_kind(&self, folder: &str, kind: MediaKind) -> Result<bool> {
        self.holds(
            "SELECT EXISTS(SELECT 1 FROM media WHERE indexed = 1 AND kind = ?2
             AND (folder = ?1 OR substr(folder, 1, length(?1) + 1) = ?1 || '/'))",
            params![folder.trim_end_matches('/'), kind],
        )
    }

    /// Filter all roots in one query without fetching media rows or triggering thumbnails.
    pub fn roots_for_kind(&self, kind: MediaKind) -> Result<Vec<String>> {
        self.strings(
            "SELECT path FROM roots r WHERE EXISTS (
                SELECT 1 FROM media WHERE indexed = 1 AND kind = ?1
                AND (folder = r.path OR substr(folder, 1, length(r.path) + 1) = r.path || '/')
             ) ORDER BY path",
            [kind],
        )
    }

    /// Sub-folders with media below them by name, then the media directly in `folder` in `order`;
    /// with a `kind`, only that kind of media counts.
    pub fn folder(&self, folder: &str, order: SortOrder, kind: Option<MediaKind>) -> Result<Vec<Entry>> {
        let folder = folder.trim_end_matches('/');
        let prefix = format!("{folder}/");
        let below = self.strings(
            "SELECT DISTINCT folder FROM media
             WHERE indexed = 1 AND substr(folder, 1, length(?1)) = ?1 AND (?2 IS NULL OR kind = ?2)",
            params![prefix, kind],
        )?;
        let children: BTreeSet<String> = below
            .iter()
            .filter_map(|path| path[prefix.len()..].split('/').next())
            .map(|name| format!("{prefix}{name}"))
            .collect();
        let mut entries: Vec<Entry> = children.into_iter().map(Entry::Folder).collect();
        let mut media =
            self.media("WHERE indexed = 1 AND folder = ?1 AND (?2 IS NULL OR kind = ?2)", params![folder, kind])?;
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
            Ok((row.get::<_, MediaKind>(0)?, row.get::<_, i64>(1)?, row.get::<_, f64>(2)?))
        })?;
        for row in rows {
            let (kind, count, duration) = row?;
            match kind {
                MediaKind::Audio => summary.songs += count as usize,
                MediaKind::Video => summary.videos += count as usize,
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

    /// Number of media files in the library folders.
    pub fn media_count(&self) -> Result<usize> {
        Ok(self.db.query_row("SELECT COUNT(*) FROM media WHERE indexed = 1", [], |row| row.get::<_, i64>(0))? as usize)
    }
}

/// Puts the media file `path` in the index under `folder`, with its kind and modification time.
fn index_file(tx: &rusqlite::Transaction<'_>, path: &Path, kind: MediaKind, folder: &str) -> rusqlite::Result<()> {
    let modified = path.metadata().ok().and_then(|data| data.modified().ok()).and_then(unix_seconds);
    tx.execute(
        "INSERT INTO media (path, kind, folder, indexed, modified) VALUES (?1, ?2, ?3, 1, ?4)
         ON CONFLICT(path) DO UPDATE SET kind = ?2, folder = ?3, indexed = 1, modified = ?4",
        params![path.to_string_lossy(), kind, folder, modified],
    )?;
    Ok(())
}

fn unix_seconds(time: SystemTime) -> Option<i64> {
    time.duration_since(UNIX_EPOCH).ok().map(|elapsed| elapsed.as_secs() as i64)
}
