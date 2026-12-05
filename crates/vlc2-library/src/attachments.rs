//! Files attached to a media file by hand, and bookmarks.

use std::path::Path;

use rusqlite::params;

use crate::media::{SUBTITLE_EXTENSIONS, has_extension};
use crate::playlists::write_list;
use crate::{Library, MediaKind, Result};

/// Files attached to a media file by hand and loaded with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attachment {
    Subtitle,
    Audio,
}

impl Attachment {
    /// "audio" is an audio track; anything else a subtitle.
    pub fn from_name(name: &str) -> Self {
        if name == "audio" { Self::Audio } else { Self::Subtitle }
    }

    fn table(self) -> &'static str {
        match self {
            Self::Subtitle => "subtitles",
            Self::Audio => "audio_tracks",
        }
    }

    /// Whether `path` is a file of this kind, by its extension.
    pub fn accepts(self, path: &Path) -> bool {
        match self {
            Self::Subtitle => has_extension(path, SUBTITLE_EXTENSIONS),
            Self::Audio => MediaKind::of(path) == Some(MediaKind::Audio),
        }
    }
}

impl Library {
    /// Replaces the files of `kind` attached to `media` (in order).
    pub fn attach(&mut self, kind: Attachment, media: &str, files: &[String]) -> Result<()> {
        let tx = self.db.transaction()?;
        write_list(&tx, kind.table(), "media", &media, files)?;
        tx.commit()?;
        Ok(())
    }

    /// The files of `kind` attached to `media`, in order.
    pub fn attached(&self, kind: Attachment, media: &str) -> Result<Vec<String>> {
        self.strings(&format!("SELECT path FROM {} WHERE media = ?1 ORDER BY position", kind.table()), [media])
    }

    /// Adds `file` to the attachments of `kind` of each of `videos` that lacks it; with
    /// `by_name`, only of the videos it matches by name (see [`matching_files`](crate::matching_files)).
    /// Returns how many videos have it now.
    pub fn attach_to_each(&mut self, kind: Attachment, file: &str, videos: &[String], by_name: bool) -> Result<usize> {
        let file = file.to_owned();
        let mut attached = 0;
        for video in videos {
            if by_name && crate::matching_files(video, std::slice::from_ref(&file)).is_empty() {
                continue;
            }
            let mut files = self.attached(kind, video)?;
            if !files.contains(&file) {
                files.push(file.clone());
                self.attach(kind, video, &files)?;
            }
            attached += 1;
        }
        Ok(attached)
    }
}

/// A marked position in a media file.
#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    pub id: i64,
    /// Seconds from the start.
    pub position: f64,
    pub title: String,
}

impl Library {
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
}
