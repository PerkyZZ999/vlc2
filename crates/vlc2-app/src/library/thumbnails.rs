//! Thumbnails of library media, made one at a time on a worker and cached on disk.

use std::path::{Path, PathBuf};

use crossbeam_channel::{Sender, unbounded};

use super::{LibraryBridge, Message};

impl LibraryBridge {
    /// URL of the cached thumbnail of `path`; if there is none yet, asks the worker for it.
    /// With `folder`, a file without a picture of its own takes its folder's.
    pub(super) fn thumbnail_url(&mut self, path: &str, folder: bool) -> Option<String> {
        let target = thumbnail_path(Path::new(path), folder)?;
        if target.exists() {
            return Some(crate::paths::file_url(&target));
        }
        if self.requested.insert(target.display().to_string()) {
            let _ = self.thumbnail_worker().send((path.to_owned(), target, folder));
        }
        None
    }

    fn thumbnail_worker(&mut self) -> &Sender<(String, PathBuf, bool)> {
        let notifier = self.notifier();
        self.thumbnails.get_or_insert_with(|| {
            let (tx, rx) = unbounded::<(String, PathBuf, bool)>();
            std::thread::spawn(move || {
                for (done, (path, target, folder)) in rx.iter().enumerate() {
                    if let Some(dir) = target.parent() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                    let own = vlc2_core::thumbnail(&path, &target, THUMBNAIL_WIDTH);
                    if let Err(err) = &own {
                        tracing::warn!("no thumbnail for {path}: {err}");
                    }
                    if folder
                        && !matches!(own, Ok(true))
                        && let Some(art) = vlc2_library::folder_artwork(Path::new(&path))
                        && let Err(err) = vlc2_core::thumbnail(&art.display().to_string(), &target, THUMBNAIL_WIDTH)
                    {
                        tracing::warn!("no folder picture for {path}: {err}");
                    }
                    // Refresh the view in batches, and when the queue runs dry.
                    if rx.is_empty() || done % 8 == 7 {
                        notifier.send(Message::Thumbnails);
                    }
                }
            });
            tx
        })
    }
}

/// Twice the 316 px card width of the Figma grid, for sharp pictures.
const THUMBNAIL_WIDTH: u32 = 632;

/// Cache file for the thumbnail of `media`, after its path, size and modification time;
/// with `folder` (D-054) apart, so switching the setting shows the matching picture.
/// `None` if the file cannot be read.
fn thumbnail_path(media: &Path, folder: bool) -> Option<PathBuf> {
    let key = crate::paths::file_key(media, if folder { "\0folder" } else { "" })?;
    Some(crate::paths::dirs()?.cache_dir().join("thumbnails").join(format!("{key:016x}.jpg")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_name_follows_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.mkv"), dir.path().join("b.mkv"));
        std::fs::write(&a, b"one").unwrap();
        std::fs::write(&b, b"one").unwrap();
        let first = thumbnail_path(&a, false).unwrap();
        assert_eq!(thumbnail_path(&a, false).unwrap(), first);
        assert_ne!(thumbnail_path(&b, false).unwrap(), first);
        std::fs::write(&a, b"longer").unwrap();
        assert_ne!(thumbnail_path(&a, false).unwrap(), first);
        assert!(thumbnail_path(&dir.path().join("missing.mkv"), false).is_none());
        assert_ne!(thumbnail_path(&a, true).unwrap(), thumbnail_path(&a, false).unwrap(), "folder art is cached apart");
    }
}
