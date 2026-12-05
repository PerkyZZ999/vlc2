use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crossbeam_channel::{Sender, unbounded};
use qtbridge::{QmlObject, qobject};
use serde_json::json;
use vlc2_library::{Attachment, Entry, Library, MediaItem, MediaKind, Playlist, SortOrder, matching_files};

struct LinkDownload {
    request: u64,
    target: String,
    videos: Vec<String>,
    kind: Attachment,
    file: Result<String, String>,
}

/// The media library as the `LibraryBridge` QML singleton.
///
/// Queries run on the Qt thread against the SQLite index; folder scans run on a
/// worker thread with their own connection and end with `scanFinished`.
/// Thumbnails are made one at a time on another worker and cached on disk.
#[derive(Default)]
pub struct LibraryBridge {
    library: Option<Library>,
    /// Bumped whenever the index changed, so QML bindings re-run their queries.
    revision: i64,
    scanning: bool,
    /// "Show hidden files" (Library settings): scans include dot files and folders.
    include_hidden: bool,
    /// "Fetch titles and artwork" is "From the file and its folder" (D-054):
    /// music without cover art takes the folder's `cover.jpg` and the like.
    folder_artwork: bool,
    /// "Use the media library" off: new scans are skipped. On by default.
    library_off: bool,
    /// Queue of the thumbnail worker, started on first use.
    thumbnails: Option<Sender<(String, PathBuf, bool)>>,
    /// Thumbnails already asked of the worker in this run (some have no picture).
    requested: HashSet<String>,
    /// JSON of the last `requestProperties`; "" while it is being read.
    properties: String,
    /// Handed over by the properties worker, then moved into `properties`.
    probed: std::sync::Arc<std::sync::Mutex<String>>,
    link_request: u64,
    downloads: std::sync::Arc<std::sync::Mutex<Vec<LinkDownload>>>,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl LibraryBridge {
    qproperty!("revision", Member = revision, Notify = changed);
    qproperty!("scanning", Member = scanning, Notify = changed);
    qproperty!("properties", Member = properties, Notify = properties_changed);

    #[qsignal]
    fn properties_changed(&mut self);
    /// Completion of an asynchronous attachment request; canceled requests emit nothing.
    #[qsignal]
    fn link_finished(&mut self, request: String, result: String);

    /// Reads what `path` holds on a worker thread; `properties` then has a JSON object
    /// `{ path, title, artist, container, duration, size, modified, lastPlayed,
    /// streams: [{ kind, codec, language, title, width, height, fps, channels, sampleRate }] }`
    /// (`streams` empty and `container` "" when it cannot be opened).
    #[qslot]
    fn request_properties(&mut self, path: String) {
        let known = self.library().and_then(|lib| lib.media_item(&path).ok().flatten());
        self.properties.clear();
        self.properties_changed();
        let (probed, invoker) = (std::sync::Arc::clone(&self.probed), self.get_qml_method_invoker());
        std::thread::spawn(move || {
            let found = vlc2_core::probe(&path).ok().flatten().unwrap_or_default();
            let file = std::fs::metadata(&path).ok();
            let streams = found.streams.iter().map(|s| {
                let kind = match s.kind {
                    vlc2_core::TrackKind::Video => "video",
                    vlc2_core::TrackKind::Audio => "audio",
                    vlc2_core::TrackKind::Subtitle => "subtitle",
                };
                json!({ "kind": kind, "codec": s.codec, "language": s.language, "title": s.title, "width": s.width,
                    "height": s.height, "fps": s.fps, "channels": s.channels, "sampleRate": s.sample_rate })
            });
            let known = known.as_ref();
            let properties = json!({
                "path": path,
                "title": known.and_then(|m| m.title.clone()).unwrap_or_else(|| found.title.clone()),
                "artist": known.and_then(|m| m.artist.clone()),
                "container": found.container,
                "duration": found.duration,
                "size": file.as_ref().map(std::fs::Metadata::len),
                "modified": file.and_then(|f| f.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()),
                "lastPlayed": known.and_then(|m| m.last_played),
                "streams": streams.collect::<Vec<_>>(),
            });
            *probed.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = properties.to_string();
            invoker.invoke_method("propertiesReady");
        });
    }

    #[qslot]
    fn properties_ready(&mut self) {
        self.properties = std::mem::take(&mut *self.probed.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        self.properties_changed();
    }

    #[qsignal]
    fn changed(&mut self);

    /// Whether later scans include files and folders whose names start with a dot.
    #[qslot]
    fn set_include_hidden(&mut self, hidden: bool) {
        self.include_hidden = hidden;
    }

    /// Whether music without cover art takes the picture in its folder.
    #[qslot]
    fn set_folder_artwork(&mut self, on: bool) {
        if self.folder_artwork != on {
            self.folder_artwork = on;
            self.changed();
        }
    }

    /// "Use the media library". Turning it back on scans the folders already stored.
    #[qslot]
    fn set_library_enabled(&mut self, on: bool) {
        let resume = on && self.library_off;
        self.library_off = !on;
        self.changed();
        if resume {
            for root in self.roots() {
                self.add_folder(root);
            }
        }
    }

    /// The library folders.
    #[qslot]
    fn roots(&mut self) -> Vec<String> {
        self.library().and_then(|lib| lib.roots().ok()).unwrap_or_default()
    }

    /// JSON array of the entries of `folder`:
    /// `{ kind: "folder" | "video" | "audio", path, title, progress, thumbnail }`.
    /// `thumbnail` is a file URL, or empty until the picture has been made.
    /// `order` is a `SortOrder` name.
    #[qslot]
    fn folder(&mut self, folder: String, order: String, kind: String) -> String {
        let order = SortOrder::from_name(&order);
        let kind = match kind.as_str() {
            "video" => Some(MediaKind::Video),
            "audio" => Some(MediaKind::Audio),
            _ => None,
        };
        let entries = self.library().and_then(|lib| lib.folder(&folder, order, kind).ok()).unwrap_or_default();
        serde_json::Value::from_iter(entries.iter().map(|entry| match entry {
            Entry::Folder(path) => json!({ "kind": "folder", "path": path, "title": file_name(path), "progress": 0 }),
            Entry::Media(item) => self.media_json(item),
        }))
        .to_string()
    }

    /// JSON array (as `folder`) of the indexed media whose file name contains `text`.
    #[qslot]
    fn search(&mut self, text: String, order: String) -> String {
        let order = SortOrder::from_name(&order);
        let found = self.library().and_then(|lib| lib.search(&text, order).ok()).unwrap_or_default();
        serde_json::Value::from_iter(found.iter().map(|item| self.media_json(item))).to_string()
    }

    /// JSON object for the Home views: `{ watching, listening, folders, playlists,
    /// artists, streams, count, favorites }` (`favorites`: marked media, last marked
    /// first, then marked playlists; D-048), the arrays as `folder` / `playlists` return
    /// (artists are `{ kind: "artist", title }`; streams are the latest playlists of
    /// network streams), `count` the media in the library;
    /// songs also carry `subtitle` (the artist).
    #[qslot]
    fn home(&mut self) -> String {
        const SHELF: usize = 12;
        let (watching, listening, folders, playlists, artists, streams, count, favorites, favorite_lists) =
            match self.library() {
                Some(lib) => (
                    lib.continue_watching(SHELF).unwrap_or_default(),
                    lib.listen_again(SHELF).unwrap_or_default(),
                    lib.frequent_folders(SHELF).unwrap_or_default(),
                    lib.frequent_playlists(SHELF).unwrap_or_default(),
                    lib.frequent_artists(SHELF).unwrap_or_default(),
                    lib.latest_streams(SHELF).unwrap_or_default(),
                    lib.media_count().unwrap_or_default(),
                    lib.favorites(SHELF).unwrap_or_default(),
                    lib.favorite_playlists(SHELF).unwrap_or_default(),
                ),
                None => Default::default(),
            };
        json!({
            "watching": watching.iter().map(|item| self.media_json(item)).collect::<Vec<_>>(),
            "listening": listening.iter().map(|item| self.media_json(item)).collect::<Vec<_>>(),
            "folders": folders.iter().map(|path| json!({ "kind": "folder", "path": path, "title": file_name(path), "progress": 0 })).collect::<Vec<_>>(),
            "playlists": playlists.iter().map(playlist_json).collect::<Vec<_>>(),
            "artists": artists.iter().map(|name| json!({ "kind": "artist", "title": name, "progress": 0 })).collect::<Vec<_>>(),
            "streams": streams.iter().map(playlist_json).collect::<Vec<_>>(),
            "count": count,
            "favorites": favorites.iter().map(|item| self.media_json(item)).chain(favorite_lists.iter().map(playlist_json)).take(SHELF).collect::<Vec<_>>(),
        })
        .to_string()
    }

    /// Stores the title and artist tags of a local file that is playing.
    #[qslot]
    fn save_tags(&mut self, path: String, title: String, artist: String) {
        self.update(&path, |lib| lib.set_tags(&path, &title, &artist));
    }

    /// Indexes one media file outside the scanned folders (`vlc2:files`). A file already
    /// in a library folder stays there. Not a media file, or the library off, does nothing.
    #[qslot]
    fn add_file(&mut self, url: String) {
        if self.library_off {
            return;
        }
        let path = PathBuf::from(crate::paths::local_path(&url));
        self.change(|lib| lib.add_loose_file(&path).map(drop));
    }

    /// Makes a folder (path or `file://` URL) part of the library and indexes it in the background.
    #[qslot]
    fn add_folder(&mut self, url: String) {
        if self.library_off {
            return;
        }
        let Some(database) = database_path() else {
            return;
        };
        let folder = PathBuf::from(crate::paths::local_path(&url));
        if folder == Path::new(vlc2_library::LOOSE_ROOT) {
            return;
        }
        let hidden = self.include_hidden;
        let invoker = self.get_qml_method_invoker();
        self.scanning = true;
        self.changed();
        std::thread::spawn(move || {
            match Library::open(&database).and_then(|mut lib| lib.scan(&folder, hidden).map(|report| (lib, report))) {
                Ok((lib, report)) => {
                    tracing::info!("scanned {}: {report:?}", folder.display());
                    read_music_tags(&lib);
                }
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

    /// The thumbnail worker finished some pictures.
    #[qslot]
    fn thumbnails_ready(&mut self) {
        self.revision += 1;
        self.changed();
    }

    /// Counts a playback of a local file.
    #[qslot]
    fn record_play(&mut self, path: String) {
        self.update(&path, |lib| lib.record_play(&path, now()));
    }

    /// Remembers where playback of a local file is, and how long the file is. With
    /// `notify` false QML is not told: views re-query the library on every change, which
    /// during playback cost a dropped frame each time (N-001).
    #[qslot]
    fn save_progress(&mut self, path: String, position: f64, duration: f64, notify: bool) {
        let write = |lib: &Library| {
            lib.save_position(&path, position, now())?;
            lib.set_duration(&path, duration)
        };
        if notify {
            self.update(&path, write);
        } else if path.starts_with('/')
            && let Some(Err(err)) = self.library().map(write)
        {
            tracing::warn!("library update failed: {err}");
        }
    }

    /// JSON array of every favorite: marked files, last marked first, then marked playlists.
    #[qslot]
    fn favorite_items(&mut self) -> String {
        let (media, lists) = match self.library() {
            Some(lib) => (lib.favorites(500).unwrap_or_default(), lib.favorite_playlists(500).unwrap_or_default()),
            None => Default::default(),
        };
        serde_json::Value::from_iter(
            media.iter().map(|item| self.media_json(item)).chain(lists.iter().map(playlist_json)),
        )
        .to_string()
    }

    /// JSON array (as `folder`) of what was played, most recent first.
    #[qslot]
    fn recent(&mut self) -> String {
        let items = self.library().and_then(|lib| lib.recent(200).ok()).unwrap_or_default();
        serde_json::Value::from_iter(items.iter().map(|item| self.media_json(item))).to_string()
    }

    /// JSON array of the playlists: `{ kind: "playlist", id, title, length }`.
    #[qslot]
    fn playlists(&mut self) -> String {
        let playlists = self.library().and_then(|lib| lib.playlists().ok()).unwrap_or_default();
        serde_json::Value::from_iter(playlists.iter().map(playlist_json)).to_string()
    }

    /// JSON array (as `folder`) of the songs tagged with `artist`.
    #[qslot]
    fn artist(&mut self, artist: String) -> String {
        let items = self.library().and_then(|lib| lib.artist_songs(&artist).ok()).unwrap_or_default();
        serde_json::Value::from_iter(items.iter().map(|item| self.media_json(item))).to_string()
    }

    /// `{"videos", "songs", "folders", "duration"}` of a library folder and everything below it,
    /// or `{"error": true}` if the index cannot be read.
    #[qslot]
    fn folder_summary(&mut self, folder: String) -> String {
        let Some(lib) = self.library() else {
            return json!({ "error": true }).to_string();
        };
        let summary = match lib.folder_summary(&folder) {
            Ok(summary) => summary,
            Err(error) => {
                tracing::warn!("cannot read folder summary for {folder}: {error}");
                return json!({ "error": true }).to_string();
            }
        };
        json!({ "videos": summary.videos, "songs": summary.songs, "folders": summary.folders, "duration": summary.duration }).to_string()
    }

    /// JSON array (as `folder`) of the entries of a playlist.
    #[qslot]
    fn playlist(&mut self, id: i32) -> String {
        let items = self.library().and_then(|lib| lib.playlist_items(id.into()).ok()).unwrap_or_default();
        serde_json::Value::from_iter(items.iter().map(|item| self.media_json(item))).to_string()
    }

    /// Writes the playlist as an extended M3U file at `url` (a `file://` URL or a path).
    #[qslot]
    fn export_playlist(&mut self, id: i32, url: String) {
        let items = self.library().and_then(|lib| lib.playlist_items(id.into()).ok()).unwrap_or_default();
        let path = crate::paths::local_path(&url);
        if let Err(err) = std::fs::write(&path, vlc2_library::m3u(&items)) {
            tracing::warn!("cannot export the playlist to {path}: {err}");
        }
    }

    /// Saves a playlist with these entries (a JSON array of paths or URLs).
    /// `image` is a `file://` URL or a path for its picture, or empty.
    #[qslot]
    fn create_playlist(&mut self, name: String, paths: String, image: String) {
        let paths: Vec<String> = serde_json::from_str(&paths).unwrap_or_default();
        let image = crate::paths::local_path(&image);
        self.change(|lib| {
            let id = lib.create_playlist(&name, &paths)?;
            if !image.is_empty() {
                lib.set_playlist_image(id, &image)?;
            }
            Ok(())
        });
    }

    #[qslot]
    fn add_to_playlist(&mut self, id: i32, path: String) {
        self.change(|lib| lib.add_to_playlist(id.into(), &path));
    }

    #[qslot]
    fn rename_playlist(&mut self, id: i32, name: String) {
        self.change(|lib| lib.rename_playlist(id.into(), &name));
    }

    /// Takes the entry at `index` of the playlist's list out of it.
    #[qslot]
    fn remove_from_playlist(&mut self, id: i32, index: i32) {
        if let Ok(index) = usize::try_from(index) {
            self.change(|lib| lib.remove_from_playlist(id.into(), index));
        }
    }

    /// Moves the entry at `from` to index `to` in the playlist's order.
    #[qslot]
    fn move_playlist_item(&mut self, id: i32, from: i32, to: i32) {
        if let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) {
            self.change(|lib| lib.move_playlist_item(id.into(), from, to));
        }
    }

    #[qslot]
    fn delete_playlist(&mut self, id: i32) {
        self.change(|lib| lib.delete_playlist(id.into()));
    }

    /// For "Add Subtitles / Audio Tracks → To This Folder" (`target` "folder") or
    /// "To This Playlist" (`target` "playlist", `path` is the playlist id): each video,
    /// with the file of `kind` in `source` that matches it by name.
    /// JSON array of `{ path, title, file, fileTitle }`; no match leaves the last two empty.
    #[qslot]
    fn track_pairs(&mut self, path: String, source: String, kind: String, target: String) -> String {
        let available = attachable_files(&source, attachment(&kind));
        let videos = self.videos_of(&target, &path);
        serde_json::Value::from_iter(videos.iter().map(|video| {
            let file = matching_files(video, &available)
                .first()
                .map(|file| (*file).to_owned())
                .or_else(|| {
                    self.library()
                        .and_then(|lib| lib.attached(attachment(&kind), video).ok())
                        .and_then(|files| files.into_iter().next())
                })
                .unwrap_or_default();
            json!({ "path": video, "title": file_name(video), "file": file, "fileTitle": file_name(&file) })
        }))
        .to_string()
    }

    /// The newest playlist that contains `path`, or empty.
    #[qslot]
    fn playlist_for(&mut self, path: String) -> String {
        self.library()
            .and_then(|lib| lib.newest_playlist(&path).ok())
            .flatten()
            .map(|id| id.to_string())
            .unwrap_or_default()
    }

    /// Downloads an http(s) subtitle or audio `url` into the cache and attaches it.
    /// A file target always gets it. A folder or playlist gets it where the name matches.
    /// Returns a request id immediately. `linkFinished` reports `{ attached, title, file }` or `{ error }`.
    #[qslot]
    fn attach_link(&mut self, url: String, target: String, path: String, kind: String) -> String {
        self.link_request += 1;
        let request = self.link_request;
        let videos = self.videos_of(&target, &path);
        let kind = attachment(&kind);
        let (downloads, invoker) = (std::sync::Arc::clone(&self.downloads), self.get_qml_method_invoker());
        std::thread::spawn(move || {
            let file = cache_link(&url, kind);
            downloads.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(LinkDownload {
                request,
                target,
                videos,
                kind,
                file,
            });
            invoker.invoke_method("linksReady");
        });
        request.to_string()
    }

    /// Discards the result before any attachment is written; the cache download may finish.
    #[qslot]
    fn cancel_link(&mut self, request: String) {
        if request.parse::<u64>().ok() == Some(self.link_request) {
            self.link_request += 1;
        }
    }

    #[qslot]
    fn links_ready(&mut self) {
        let downloads = std::mem::take(&mut *self.downloads.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        for download in downloads {
            if download.request != self.link_request {
                continue;
            }
            let result = download.file.and_then(|file| {
                self.library();
                let lib = self.library.as_mut().ok_or("The media library is unavailable.")?;
                let attached = attach_download(lib, &download.target, &download.videos, download.kind, &file)?;
                self.revision += 1;
                self.changed();
                Ok(json!({ "attached": attached, "title": file_name(&file), "file": file }))
            });
            let result = result.unwrap_or_else(|error| {
                tracing::warn!("cannot attach downloaded track: {error}");
                json!({ "error": error })
            });
            self.link_finished(download.request.to_string(), result.to_string());
        }
    }

    /// Local videos of a folder, one file, or a playlist (`path` is its id).
    fn videos_of(&mut self, target: &str, path: &str) -> Vec<String> {
        if target == "file" {
            return vec![path.to_owned()];
        }
        if target == "playlist" {
            let Ok(id) = path.parse::<i64>() else {
                return Vec::new();
            };
            return self
                .library()
                .and_then(|lib| lib.playlist_items(id).ok())
                .unwrap_or_default()
                .into_iter()
                .map(|item| item.path)
                .filter(|path| path.starts_with('/') && MediaKind::of(Path::new(path)) == Some(MediaKind::Video))
                .collect();
        }
        let entries =
            self.library().and_then(|lib| lib.folder(path, SortOrder::default(), None).ok()).unwrap_or_default();
        entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Media(item) if item.kind == MediaKind::Video => Some(item.path.clone()),
                _ => None,
            })
            .collect()
    }

    /// For "Add Subtitles / Audio Tracks → To This File": the files of `kind` in `source`
    /// that match `media` by name, then any others already attached. JSON array of
    /// `{ path, title, attached }`.
    #[qslot]
    fn track_candidates(&mut self, media: String, source: String, kind: String) -> String {
        let kind = attachment(&kind);
        let available = attachable_files(&source, kind);
        let attached = self.library().and_then(|lib| lib.attached(kind, &media).ok()).unwrap_or_default();
        let mut candidates: Vec<&str> = matching_files(&media, &available);
        candidates.extend(attached.iter().map(String::as_str).filter(|path| !available.iter().any(|a| a == path)));
        serde_json::Value::from_iter(candidates.iter().map(
            |path| json!({ "path": path, "title": file_name(path), "attached": attached.iter().any(|a| a == path) }),
        ))
        .to_string()
    }

    /// Attaches these files of `kind` (a JSON array of paths) to `media`, replacing earlier ones.
    #[qslot]
    fn set_tracks(&mut self, media: String, files: String, kind: String) {
        let files: Vec<String> = serde_json::from_str(&files).unwrap_or_default();
        self.change(|lib| lib.attach(attachment(&kind), &media, &files));
    }

    /// The files of `kind` ("subtitle" or "audio") attached to `media`.
    #[qslot]
    fn tracks(&mut self, media: String, kind: String) -> Vec<String> {
        self.library().and_then(|lib| lib.attached(attachment(&kind), &media).ok()).unwrap_or_default()
    }

    /// Length of `path` in seconds; 0 until it has been played once.
    #[qslot]
    fn duration(&mut self, path: String) -> f64 {
        self.library().and_then(|lib| lib.duration(&path).ok().flatten()).unwrap_or(0.0)
    }

    /// JSON array of the bookmarks of `media`: `{ id, position, title }`, in playing order.
    #[qslot]
    fn bookmarks(&mut self, media: String) -> String {
        let bookmarks = self.library().and_then(|lib| lib.bookmarks(&media).ok()).unwrap_or_default();
        serde_json::Value::from_iter(
            bookmarks.iter().map(|b| json!({ "id": b.id, "position": b.position, "title": b.title })),
        )
        .to_string()
    }

    #[qslot]
    fn add_bookmark(&mut self, media: String, position: f64, title: String) {
        self.change(|lib| lib.add_bookmark(&media, position, &title).map(|_| ()));
    }

    #[qslot]
    fn remove_bookmark(&mut self, id: i64) {
        self.change(|lib| lib.remove_bookmark(id));
    }

    #[qslot]
    fn rename_bookmark(&mut self, id: i64, title: String) {
        self.change(|lib| lib.rename_bookmark(id, &title));
    }

    #[qslot]
    fn clear_history(&mut self) {
        self.change(|lib| lib.clear_history());
    }

    #[qslot]
    fn mark_watched(&mut self, path: String) {
        self.update(&path, |lib| lib.mark_watched(&path));
    }

    /// Marks or unmarks `path` (a local file or a stream address) as a favorite.
    #[qslot]
    fn set_favorite(&mut self, path: String, on: bool) {
        if !path.is_empty() {
            self.change(|lib| lib.set_favorite(&path, on, now()));
        }
    }

    #[qslot]
    fn is_favorite(&mut self, path: String) -> bool {
        self.library().and_then(|lib| lib.is_favorite(&path).ok()).unwrap_or(false)
    }

    #[qslot]
    fn set_playlist_favorite(&mut self, id: i32, on: bool) {
        self.change(|lib| lib.set_playlist_favorite(i64::from(id), on, now()));
    }

    #[qslot]
    fn is_playlist_favorite(&mut self, id: i32) -> bool {
        self.library().and_then(|lib| lib.is_playlist_favorite(i64::from(id)).ok()).unwrap_or(false)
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

    fn media_json(&mut self, item: &MediaItem) -> serde_json::Value {
        let kind = match item.kind {
            MediaKind::Video => "video",
            MediaKind::Audio => "audio",
        };
        json!({
            "kind": kind,
            "path": item.path,
            "title": item.title.as_deref().filter(|_| item.kind == MediaKind::Audio).unwrap_or_else(|| file_name(&item.path)),
            "subtitle": item.artist.as_deref().unwrap_or_default(),
            "progress": item.progress(),
            "thumbnail": self.thumbnail_url(&item.path, self.folder_artwork && item.kind == MediaKind::Audio).unwrap_or_default(),
        })
    }

    /// URL of the cached thumbnail of `path`; if there is none yet, asks the worker for it.
    /// With `folder`, a file without a picture of its own takes its folder's.
    fn thumbnail_url(&mut self, path: &str, folder: bool) -> Option<String> {
        let target = thumbnail_path(Path::new(path), folder)?;
        if target.exists() {
            return Some(format!("file://{}", target.display()));
        }
        if self.requested.insert(target.display().to_string()) {
            let _ = self.thumbnail_worker().send((path.to_owned(), target, folder));
        }
        None
    }

    fn thumbnail_worker(&mut self) -> &Sender<(String, PathBuf, bool)> {
        let invoker = self.get_qml_method_invoker();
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
                        invoker.invoke_method("thumbnailsReady");
                    }
                }
            });
            tx
        })
    }

    /// Runs a write for a local file and tells QML that the index changed.
    fn update(&mut self, path: &str, write: impl FnOnce(&Library) -> vlc2_library::Result<()>) {
        if path.starts_with('/') {
            self.change(|lib| write(lib));
        }
    }

    /// Runs a write and tells QML that the index changed.
    fn change(&mut self, write: impl FnOnce(&mut Library) -> vlc2_library::Result<()>) {
        self.library();
        let Some(library) = self.library.as_mut() else {
            return;
        };
        match write(library) {
            Ok(()) => {
                self.revision += 1;
                self.changed();
            }
            Err(err) => tracing::warn!("library update failed: {err}"),
        }
    }
}

/// `~/.local/share/vlc2/library.db` (or the platform equivalent).
fn database_path() -> Option<PathBuf> {
    directories::ProjectDirs::from("org", "vlc2", "vlc2").map(|dirs| dirs.data_dir().join("library.db"))
}

/// Twice the 316 px card width of the Figma grid, for sharp pictures.
const THUMBNAIL_WIDTH: u32 = 632;

/// Cache file for the thumbnail of `media`: named after the path, size and
/// modification time, so a changed file gets a new picture. `None` if the file
/// cannot be read.
/// Where the thumbnail of `media` is cached; with `folder` (D-054) apart, so
/// switching the setting shows the matching picture.
fn thumbnail_path(media: &Path, folder: bool) -> Option<PathBuf> {
    let meta = std::fs::metadata(media).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let tag = if folder { "\0folder" } else { "" };
    let key = fnv1a(format!("{}\0{}\0{modified}{tag}", media.display(), meta.len()).as_bytes());
    let dirs = directories::ProjectDirs::from("org", "vlc2", "vlc2")?;
    Some(dirs.cache_dir().join("thumbnails").join(format!("{key:016x}.jpg")))
}

/// The subtitle files directly in `folder`, by name.
/// "audio" or anything else (subtitles) as the library's attachment kind.
fn attachment(kind: &str) -> Attachment {
    if kind == "audio" { Attachment::Audio } else { Attachment::Subtitle }
}

/// The file name an http(s) link would be saved as, or why it is not a file of `kind`.
/// Reads the album, track and disc tags of songs not read yet, for the album / track / disc orders.
/// Runs on the scan worker, which then reports the scan finished.
fn read_music_tags(lib: &Library) {
    let songs = lib.untagged_songs().unwrap_or_default();
    for song in &songs {
        let found = vlc2_core::probe(song).ok().flatten().unwrap_or_default();
        let tags =
            vlc2_library::MusicTags { artist: found.artist, album: found.album, track: found.track, disc: found.disc };
        if let Err(err) = lib.set_music_tags(song, &tags) {
            tracing::warn!("cannot store the tags of {song}: {err}");
        }
    }
    if !songs.is_empty() {
        tracing::info!("read the tags of {} songs", songs.len());
    }
}

fn link_file_name(url: &str, kind: Attachment) -> Result<String, String> {
    let Some((scheme, _)) = url.split_once("://") else {
        return Err("Enter an http or https link.".into());
    };
    if (scheme != "http" && scheme != "https") || url.chars().any(char::is_control) {
        return Err("Enter an http or https link.".into());
    }
    let bare = url.split(['?', '#']).next().unwrap_or(url);
    let name = bare.rsplit('/').next().filter(|name| !name.is_empty()).unwrap_or("");
    let name = crate::paths::local_path(&format!("file://{name}"));
    if name.contains(['/', '\\']) || name.chars().any(char::is_control) || !kind.accepts(Path::new(&name)) {
        return Err(if kind == Attachment::Subtitle {
            "That link is not a subtitle file.".into()
        } else {
            "That link is not an audio file.".into()
        });
    }
    Ok(name)
}

fn attach_download(
    lib: &mut Library,
    target: &str,
    videos: &[String],
    kind: Attachment,
    file: &str,
) -> Result<usize, String> {
    let file = file.to_owned();
    let mut attached = 0;
    for video in videos {
        if target != "file" && matching_files(video, std::slice::from_ref(&file)).is_empty() {
            continue;
        }
        let mut files = lib.attached(kind, video).map_err(|error| error.to_string())?;
        if !files.contains(&file) {
            files.push(file.clone());
            lib.attach(kind, video, &files).map_err(|error| error.to_string())?;
        }
        attached += 1;
    }
    if attached == 0 { Err("No video matches that file name.".into()) } else { Ok(attached) }
}

/// Downloads `url` into the cache and returns the saved path.
fn cache_link(url: &str, kind: Attachment) -> Result<String, String> {
    let dirs = directories::ProjectDirs::from("org", "vlc2", "vlc2").ok_or("No cache folder.")?;
    let dir = dirs.cache_dir().join(if kind == Attachment::Subtitle { "subtitles" } else { "audio" });
    cache_link_into(url, kind, &dir)
}

fn cache_link_into(url: &str, kind: Attachment, dir: &Path) -> Result<String, String> {
    let name = link_file_name(url, kind)?;
    let dir = dir.join(format!("{:016x}", fnv1a(url.as_bytes())));
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let dest = dir.join(name);
    static NEXT_PART: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = NEXT_PART.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let part = dir.join(format!(".download-{}-{serial}.part", std::process::id()));
    let output = std::process::Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--max-time",
            "30",
            "--max-filesize",
            "20000000",
            "--output",
        ])
        .arg(&part)
        .arg(url)
        .output()
        .map_err(|_| "Could not run curl.".to_string())?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&part);
        let err = String::from_utf8_lossy(&output.stderr);
        let err = err.trim();
        return Err(if err.is_empty() { "Could not download that link.".into() } else { err.to_owned() });
    }
    if part.metadata().map(|meta| meta.len() == 0).unwrap_or(true) {
        let _ = std::fs::remove_file(&part);
        return Err("The download was empty.".into());
    }
    if let Err(error) = std::fs::rename(&part, &dest) {
        let _ = std::fs::remove_file(&part);
        return Err(error.to_string());
    }
    Ok(dest.display().to_string())
}

fn attachable_files(folder: &str, kind: Attachment) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file() && kind.accepts(path))
        .map(|path| path.display().to_string())
        .collect();
    files.sort_by_key(|path| path.to_lowercase());
    files
}

/// 64-bit FNV-1a: a stable hash for cache file names (std's hasher may change between releases).
pub(crate) fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

fn playlist_json(list: &Playlist) -> serde_json::Value {
    json!({
        "kind": "playlist",
        "id": list.id,
        "title": list.name,
        "length": list.length,
        "streams": list.streams,
        "progress": 0,
        "thumbnail": list.image.as_ref().map(|path| format!("file://{path}")).unwrap_or_default(),
    })
}

fn file_name(path: &str) -> &str {
    Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path)
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_the_reference_vectors() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn a_subtitle_link_must_be_http_and_a_subtitle_name() {
        assert!(link_file_name("file:///etc/passwd", Attachment::Subtitle).is_err());
        assert!(link_file_name("https://example.com/movie.mp4", Attachment::Subtitle).is_err());
        assert!(link_file_name("https://example.com/no-name", Attachment::Subtitle).is_err());
        assert_eq!(
            link_file_name("https://cdn.example/Show.en.srt?dl=1", Attachment::Subtitle).unwrap(),
            "Show.en.srt"
        );
        assert!(link_file_name("https://cdn.example/track.m4a", Attachment::Audio).is_ok());
        assert_eq!(
            link_file_name("https://cdn.example/Show%20One.en.srt?dl=1#part", Attachment::Subtitle).unwrap(),
            "Show One.en.srt"
        );
        assert!(link_file_name("https://cdn.example/a%2Fmovie.srt", Attachment::Subtitle).is_err());
        assert!(link_file_name("https://cdn.example/a%00.srt", Attachment::Subtitle).is_err());
    }

    #[test]
    fn a_subtitle_link_is_saved_in_the_cache() {
        let body = b"1\n00:00:00,000 --> 00:00:01,000\nHi\n";
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            for status in ["200 OK", "500 Internal Server Error"] {
                let (mut sock, _) = listener.accept().unwrap();
                std::io::Read::read(&mut sock, &mut [0; 2048]).unwrap();
                let head = format!("HTTP/1.0 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                std::io::Write::write_all(&mut sock, head.as_bytes()).unwrap();
                std::io::Write::write_all(&mut sock, body).unwrap();
            }
        });
        let dir = tempfile::tempdir().unwrap();
        let url = format!("http://127.0.0.1:{port}/Episode.srt");
        let saved = cache_link_into(&url, Attachment::Subtitle, dir.path()).unwrap();
        assert_eq!(file_name(&saved), "Episode.srt", "matching needs the original file name");
        assert_eq!(std::fs::read(&saved).unwrap(), body);
        assert!(cache_link_into(&url, Attachment::Subtitle, dir.path()).is_err());
        assert_eq!(std::fs::read(&saved).unwrap(), body, "failed retry preserves the existing download");
        assert_eq!(
            std::fs::read_dir(Path::new(&saved).parent().unwrap()).unwrap().count(),
            1,
            "no partial files remain"
        );
        server.join().unwrap();
    }

    #[test]
    fn a_download_matches_only_its_video_and_keeps_other_tracks() {
        let mut lib = Library::open_in_memory().unwrap();
        let videos: Vec<String> = vec!["/Shows/Episode.mkv".into(), "/Shows/Second.mkv".into()];
        lib.attach(Attachment::Subtitle, &videos[0], &["/subs/Episode.local.srt".into()]).unwrap();
        let file = "/cache/subtitles/hash/Episode.en.srt";
        assert_eq!(attach_download(&mut lib, "playlist", &videos, Attachment::Subtitle, file).unwrap(), 1);
        assert_eq!(lib.attached(Attachment::Subtitle, &videos[0]).unwrap(), ["/subs/Episode.local.srt", file]);
        assert!(lib.attached(Attachment::Subtitle, &videos[1]).unwrap().is_empty());
        attach_download(&mut lib, "playlist", &videos, Attachment::Subtitle, file).unwrap();
        assert_eq!(lib.attached(Attachment::Subtitle, &videos[0]).unwrap().len(), 2, "retry does not duplicate it");
        assert!(attach_download(&mut lib, "folder", &videos, Attachment::Subtitle, "/cache/Unrelated.srt").is_err());
    }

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
