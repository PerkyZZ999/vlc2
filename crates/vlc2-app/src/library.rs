use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use qtbridge::{QmlObject, qobject};
use serde_json::json;
use vlc2_library::{Entry, Library, MediaItem, MediaKind};

/// The media library as the `LibraryBridge` QML singleton.
///
/// Queries run on the Qt thread against the SQLite index; folder scans run on a
/// worker thread with their own connection and end with `scanFinished`.
#[derive(Default)]
pub struct LibraryBridge {
    library: Option<Library>,
    /// Bumped whenever the index changed, so QML bindings re-run their queries.
    revision: i64,
    scanning: bool,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl LibraryBridge {
    qproperty!("revision", Member = revision, Notify = changed);
    qproperty!("scanning", Member = scanning, Notify = changed);

    #[qsignal]
    fn changed(&mut self);

    /// The library folders.
    #[qslot]
    fn roots(&mut self) -> Vec<String> {
        self.library().and_then(|lib| lib.roots().ok()).unwrap_or_default()
    }

    /// JSON array of the entries of `folder`: `{ kind: "folder" | "video" | "audio", path, title, progress }`.
    #[qslot]
    fn folder(&mut self, folder: String) -> String {
        let entries = self.library().and_then(|lib| lib.folder(&folder).ok()).unwrap_or_default();
        serde_json::Value::from_iter(entries.iter().map(|entry| match entry {
            Entry::Folder(path) => json!({ "kind": "folder", "path": path, "title": file_name(path), "progress": 0 }),
            Entry::Media(item) => media_json(item),
        }))
        .to_string()
    }

    /// JSON array (as `folder`) of the indexed media whose file name contains `text`.
    #[qslot]
    fn search(&mut self, text: String) -> String {
        let found = self.library().and_then(|lib| lib.search(&text).ok()).unwrap_or_default();
        serde_json::Value::from_iter(found.iter().map(media_json)).to_string()
    }

    /// Makes a folder (path or `file://` URL) part of the library and indexes it in the background.
    #[qslot]
    fn add_folder(&mut self, url: String) {
        let Some(database) = database_path() else {
            return;
        };
        let folder = PathBuf::from(url.strip_prefix("file://").unwrap_or(&url));
        let invoker = self.get_qml_method_invoker();
        self.scanning = true;
        self.changed();
        std::thread::spawn(move || {
            match Library::open(&database).and_then(|mut lib| lib.scan(&folder)) {
                Ok(report) => tracing::info!("scanned {}: {report:?}", folder.display()),
                Err(err) => tracing::error!("cannot scan {}: {err}", folder.display()),
            }
            invoker.invoke_method("scanFinished");
        });
    }

    #[qslot]
    fn scan_finished(&mut self) {
        self.scanning = false;
        self.revision += 1;
        self.changed();
    }

    /// Counts a playback of a local file.
    #[qslot]
    fn record_play(&mut self, path: String) {
        self.update(&path, |lib| lib.record_play(&path, now()));
    }

    /// Remembers where playback of a local file is, and how long the file is.
    #[qslot]
    fn save_progress(&mut self, path: String, position: f64, duration: f64) {
        self.update(&path, |lib| {
            lib.save_position(&path, position, now())?;
            lib.set_duration(&path, duration)
        });
    }

    /// Where playback of `path` stopped last time, in seconds; 0 if unknown.
    #[qslot]
    fn resume_position(&mut self, path: String) -> f64 {
        self.library().and_then(|lib| lib.position(&path).ok().flatten()).unwrap_or(0.0)
    }
}

impl LibraryBridge {
    /// The index, opened on first use; `None` (logged once) if it cannot be opened.
    fn library(&mut self) -> Option<&Library> {
        if self.library.is_none() {
            let path = database_path()?;
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            match Library::open(&path) {
                Ok(library) => self.library = Some(library),
                Err(err) => tracing::error!("cannot open the library at {}: {err}", path.display()),
            }
        }
        self.library.as_ref()
    }

    /// Runs a write for a local file and tells QML that the index changed.
    fn update(&mut self, path: &str, write: impl FnOnce(&Library) -> vlc2_library::Result<()>) {
        if !path.starts_with('/') {
            return;
        }
        let Some(library) = self.library() else {
            return;
        };
        match write(library) {
            Ok(()) => {
                self.revision += 1;
                self.changed();
            }
            Err(err) => tracing::warn!("library update for {path} failed: {err}"),
        }
    }
}

/// `~/.local/share/vlc2/library.db` (or the platform equivalent).
fn database_path() -> Option<PathBuf> {
    directories::ProjectDirs::from("org", "vlc2", "vlc2").map(|dirs| dirs.data_dir().join("library.db"))
}

fn media_json(item: &MediaItem) -> serde_json::Value {
    let kind = match item.kind {
        MediaKind::Video => "video",
        MediaKind::Audio => "audio",
    };
    json!({ "kind": kind, "path": item.path, "title": file_name(&item.path), "progress": item.progress() })
}

fn file_name(path: &str) -> &str {
    Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path)
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}
