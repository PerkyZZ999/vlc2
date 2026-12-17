use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crossbeam_channel::{Receiver, Sender, unbounded};
use qtbridge::{QmlObject, qobject};
use serde_json::json;
use vlc2_library::{Attachment, Entry, Library, MediaItem, MediaKind, Playlist, SortOrder, matching_files};

use crate::notifier::Notifier;
use links::{LinkDownload, cache_link};

mod browser;
mod links;
mod thumbnails;

/// What the worker threads hand to the Qt thread.
enum Message {
    /// JSON of the file `requestProperties` asked about.
    Properties(String),
    /// A folder scan ended.
    Scanned,
    /// The thumbnail worker finished some pictures.
    Thumbnails,
    Link(LinkDownload),
}

/// The media library as the `LibraryBridge` QML singleton.
///
/// Queries run on the Qt thread against the SQLite index; folder scans run on a
/// worker thread with their own connection. Workers report through `pumpEvents`.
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
    link_request: u64,
    history: History,
    /// The workers' messages, drained by `pumpEvents`; made on first use.
    mailbox: Option<(Notifier<Message>, Receiver<Message>)>,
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
        let known = self.query(|lib| lib.media_item(&path));
        self.properties.clear();
        self.properties_changed();
        let notifier = self.notifier();
        std::thread::spawn(move || {
            let found = vlc2_core::probe(&path).ok().flatten().unwrap_or_default();
            let file = std::fs::metadata(&path).ok();
            let streams = found.streams.iter().map(|s| {
                json!({ "kind": s.kind.name(), "codec": s.codec, "language": s.language, "title": s.title, "width": s.width,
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
            notifier.send(Message::Properties(properties.to_string()));
        });
    }

    /// Applies what the workers handed over.
    fn pump_events(&mut self) {
        let Some((_, rx)) = &self.mailbox else {
            return;
        };
        let rx = rx.clone();
        for message in rx.try_iter() {
            match message {
                Message::Properties(json) => {
                    self.properties = json;
                    self.properties_changed();
                }
                Message::Scanned => {
                    self.scanning = false;
                    self.revision += 1;
                    self.changed();
                }
                Message::Thumbnails => {
                    self.revision += 1;
                    self.changed();
                }
                Message::Link(download) => self.attach_downloaded(download),
            }
        }
    }

    #[qsignal]
    fn changed(&mut self);

    #[qslot]
    fn apply_library_settings(&mut self, snapshot: String) {
        let rows = match serde_json::from_str::<crate::settings::Rows>(&snapshot) {
            Ok(rows) => rows,
            Err(err) => {
                tracing::warn!("invalid library settings: {err}");
                return;
            }
        };
        self.include_hidden = rows.on("library/opening-files/show-hidden-files", false);
        self.set_folder_artwork(
            rows.text("library/metadata-artwork/fetch-titles-and-artwork", "") == "From the file and its folder",
        );
        self.history = History::new(
            rows.on("privacy/history/save-recently-played-items", true),
            rows.text("privacy/history/never-remember-items-matching", ""),
            rows.on("privacy/history/remember-the-playback-position", true)
                && rows.text("playback/startup/continue-where-you-left-off", "Always") != "Never",
        );
        self.set_library_enabled(rows.on("library/metadata-artwork/use-the-media-library", true));
    }

    /// Whether music without cover art takes the picture in its folder.
    fn set_folder_artwork(&mut self, on: bool) {
        if self.folder_artwork != on {
            self.folder_artwork = on;
            self.changed();
        }
    }

    /// "Use the media library". Turning it back on scans the folders already stored.
    fn set_library_enabled(&mut self, on: bool) {
        if on != self.library_off {
            return;
        }
        let resume = on;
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
        self.query(|lib| lib.roots())
    }

    #[qslot]
    fn roots_for_kind(&mut self, kind: String) -> Vec<String> {
        match MediaKind::from_name(&kind) {
            Some(kind) => self.query(|lib| lib.roots_for_kind(kind)),
            None => self.roots(),
        }
    }

    #[qslot]
    fn holds_kind(&mut self, folder: String, kind: String) -> bool {
        MediaKind::from_name(&kind).is_none_or(|kind| self.query(|lib| lib.holds_kind(&folder, kind)))
    }

    #[qslot]
    fn playlist_paths(&mut self, id: i32, shuffle: bool) -> Vec<String> {
        self.query(|lib| lib.playlist_paths(id.into(), shuffle))
    }

    #[qslot]
    fn playlist_tree(&mut self, id: i32, collapsed: Vec<String>) -> String {
        let items = self.query(|lib| lib.playlist_items(id.into()));
        browser::tree(&items, &collapsed, |item| self.media_json(item)).to_string()
    }

    #[qslot]
    fn playlists_for_section(&mut self, streams: bool) -> String {
        let lists = self.query(|lib| lib.playlists());
        serde_json::Value::from_iter(lists.iter().filter(|list| list.streams == streams).map(playlist_json)).to_string()
    }

    /// JSON array of the entries of `folder`:
    /// `{ kind: "folder" | "video" | "audio", path, title, progress, thumbnail }`.
    /// `thumbnail` is a file URL, or empty until the picture has been made.
    /// `order` is a `SortOrder` name.
    #[qslot]
    fn folder(&mut self, folder: String, order: String, kind: String) -> String {
        let order = SortOrder::from_name(&order);
        let kind = MediaKind::from_name(&kind);
        let entries = self.query(|lib| lib.folder(&folder, order, kind));
        serde_json::Value::from_iter(entries.iter().map(|entry| match entry {
            Entry::Folder(path) => folder_json(path),
            Entry::Media(item) => self.media_json(item),
        }))
        .to_string()
    }

    /// JSON array (as `folder`) of the indexed media whose file name contains `text`.
    #[qslot]
    fn search(&mut self, text: String, order: String) -> String {
        let order = SortOrder::from_name(&order);
        let found = self.query(|lib| lib.search(&text, order));
        self.media_list(&found)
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
        let watching = self.query(|lib| lib.continue_watching(SHELF));
        let listening = self.query(|lib| lib.listen_again(SHELF));
        let folders = self.query(|lib| lib.frequent_folders(SHELF));
        let playlists = self.query(|lib| lib.frequent_playlists(SHELF));
        let artists = self.query(|lib| lib.frequent_artists(SHELF));
        let streams = self.query(|lib| lib.latest_streams(SHELF));
        let count = self.query(|lib| lib.media_count());
        let favorites = self.query(|lib| lib.favorites(SHELF));
        let favorite_lists = self.query(|lib| lib.favorite_playlists(SHELF));
        json!({
            "watching": watching.iter().map(|item| self.media_json(item)).collect::<Vec<_>>(),
            "listening": listening.iter().map(|item| self.media_json(item)).collect::<Vec<_>>(),
            "folders": folders.iter().map(|path| folder_json(path)).collect::<Vec<_>>(),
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
        self.update(&path, true, |lib| lib.set_tags(&path, &title, &artist));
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
        let notifier = self.notifier();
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
            notifier.send(Message::Scanned);
        });
    }

    /// A file started: counts the play unless the Privacy rows keep it out of the history,
    /// and returns where to resume it, in seconds (0 for the start).
    #[qslot]
    fn media_started(&mut self, path: String) -> f64 {
        if !self.history.remembers(&path) {
            return 0.0;
        }
        let resume = if self.history.resume { self.query(|lib| lib.position(&path)).unwrap_or(0.0) } else { 0.0 };
        self.update(&path, true, |lib| lib.record_play(&path, now()));
        resume
    }

    /// Remembers where playback of a local file is, and how long the file is. With
    /// `notify` false QML is not told: views re-query the library on every change, which
    /// during playback cost a dropped frame each time (N-001).
    #[qslot]
    fn save_progress(&mut self, path: String, position: f64, duration: f64, notify: bool) {
        if !self.history.remembers(&path) {
            return;
        }
        self.update(&path, notify, |lib| {
            lib.save_position(&path, position, now())?;
            lib.set_duration(&path, duration)
        });
    }

    /// JSON array of every favorite: marked files, last marked first, then marked playlists.
    #[qslot]
    fn favorite_items(&mut self) -> String {
        let media = self.query(|lib| lib.favorites(500));
        let lists = self.query(|lib| lib.favorite_playlists(500));
        serde_json::Value::from_iter(
            media.iter().map(|item| self.media_json(item)).chain(lists.iter().map(playlist_json)),
        )
        .to_string()
    }

    /// JSON array (as `folder`) of what was played, most recent first.
    #[qslot]
    fn recent(&mut self) -> String {
        let items = self.query(|lib| lib.recent(200));
        self.media_list(&items)
    }

    /// JSON array of the playlists: `{ kind: "playlist", id, title, length }`.
    #[qslot]
    fn playlists(&mut self) -> String {
        let playlists = self.query(|lib| lib.playlists());
        serde_json::Value::from_iter(playlists.iter().map(playlist_json)).to_string()
    }

    /// JSON array (as `folder`) of the songs tagged with `artist`.
    #[qslot]
    fn artist(&mut self, artist: String) -> String {
        let items = self.query(|lib| lib.artist_songs(&artist));
        self.media_list(&items)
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
        let items = self.query(|lib| lib.playlist_items(id.into()));
        self.media_list(&items)
    }

    /// Writes the playlist as an extended M3U file at `url` (a `file://` URL or a path).
    #[qslot]
    fn export_playlist(&mut self, id: i32, url: String) {
        let items = self.query(|lib| lib.playlist_items(id.into()));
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
        let available = attachable_files(&source, Attachment::from_name(&kind));
        let videos = self.videos_of(&target, &path);
        serde_json::Value::from_iter(videos.iter().map(|video| {
            let file = matching_files(video, &available)
                .first()
                .map(|file| (*file).to_owned())
                .or_else(|| self.query(|lib| lib.attached(Attachment::from_name(&kind), video)).into_iter().next())
                .unwrap_or_default();
            json!({ "path": video, "title": file_name(video), "file": file, "fileTitle": file_name(&file) })
        }))
        .to_string()
    }

    /// What the tracks dialog can attach to for `target` ("file", "folder" or "playlist") and
    /// `path` (a file, a folder or a playlist id): `{ file, folder, playlist }`, empty where none.
    /// A playlist's folder is that of its first local file; a file's playlist the newest holding it.
    #[qslot]
    fn track_targets(&mut self, target: String, path: String) -> String {
        let parent = |file: &str| file.rsplit_once('/').map(|(folder, _)| folder.to_owned()).unwrap_or_default();
        let (file, folder, playlist) = match target.as_str() {
            "playlist" => {
                let items = self.query(|lib| lib.playlist_items(path.parse().unwrap_or_default()));
                let folder = items.iter().find(|item| item.path.starts_with('/')).map(|item| parent(&item.path));
                (String::new(), folder.unwrap_or_default(), path)
            }
            "folder" => (String::new(), path, String::new()),
            _ => {
                let playlist = self.query(|lib| lib.newest_playlist(&path)).map(|id| id.to_string());
                let folder = parent(&path);
                (path, folder, playlist.unwrap_or_default())
            }
        };
        json!({ "file": file, "folder": folder, "playlist": playlist }).to_string()
    }

    /// Downloads an http(s) subtitle or audio `url` into the cache and attaches it.
    /// A file target always gets it. A folder or playlist gets it where the name matches.
    /// Returns a request id immediately. `linkFinished` reports `{ attached, title, file }` or `{ error }`.
    #[qslot]
    fn attach_link(&mut self, url: String, target: String, path: String, kind: String) -> String {
        self.link_request += 1;
        let request = self.link_request;
        let videos = self.videos_of(&target, &path);
        let kind = Attachment::from_name(&kind);
        let notifier = self.notifier();
        std::thread::spawn(move || {
            let file = cache_link(&url, kind);
            notifier.send(Message::Link(LinkDownload { request, target, videos, kind, file }));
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
                .query(|lib| lib.playlist_items(id))
                .into_iter()
                .map(|item| item.path)
                .filter(|path| path.starts_with('/') && MediaKind::of(Path::new(path)) == Some(MediaKind::Video))
                .collect();
        }
        let entries = self.query(|lib| lib.folder(path, SortOrder::default(), None));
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
        let kind = Attachment::from_name(&kind);
        let available = attachable_files(&source, kind);
        let attached = self.query(|lib| lib.attached(kind, &media));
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
        self.change(|lib| lib.attach(Attachment::from_name(&kind), &media, &files));
    }

    /// The files of `kind` ("subtitle" or "audio") attached to `media`.
    #[qslot]
    fn tracks(&mut self, media: String, kind: String) -> Vec<String> {
        self.query(|lib| lib.attached(Attachment::from_name(&kind), &media))
    }

    /// Length of `path` in seconds; 0 until it has been played once.
    #[qslot]
    fn duration(&mut self, path: String) -> f64 {
        self.query(|lib| lib.duration(&path)).unwrap_or(0.0)
    }

    /// JSON array of the bookmarks of `media`: `{ id, position, title }`, in playing order.
    #[qslot]
    fn bookmarks(&mut self, media: String) -> String {
        let bookmarks = self.query(|lib| lib.bookmarks(&media));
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
        self.update(&path, true, |lib| lib.mark_watched(&path));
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
        self.query(|lib| lib.is_favorite(&path))
    }

    #[qslot]
    fn set_playlist_favorite(&mut self, id: i32, on: bool) {
        self.change(|lib| lib.set_playlist_favorite(i64::from(id), on, now()));
    }

    #[qslot]
    fn is_playlist_favorite(&mut self, id: i32) -> bool {
        self.query(|lib| lib.is_playlist_favorite(i64::from(id)))
    }
}

/// What the Privacy rows let the playback history keep.
struct History {
    save: bool,
    /// Lowercase words: a path holding one is never remembered.
    never: Vec<String>,
    /// Playback resumes where it stopped ("Remember the playback position", "Continue where you left off").
    resume: bool,
}

impl Default for History {
    fn default() -> Self {
        Self { save: true, never: Vec::new(), resume: true }
    }
}

impl History {
    fn new(save: bool, never: &str, resume: bool) -> Self {
        let never = never.split(',').map(|word| word.trim().to_lowercase()).filter(|word| !word.is_empty()).collect();
        Self { save, never, resume }
    }

    fn remembers(&self, path: &str) -> bool {
        let path = path.to_lowercase();
        self.save && !self.never.iter().any(|word| path.contains(word.as_str()))
    }
}

impl LibraryBridge {
    fn library(&mut self) -> Option<&Library> {
        self.library_mut().map(|lib| &*lib)
    }

    /// The index, opened on first use; `None` (logged once) if it cannot be opened.
    fn library_mut(&mut self) -> Option<&mut Library> {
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
        self.library.as_mut()
    }

    fn media_json(&mut self, item: &MediaItem) -> serde_json::Value {
        json!({
            "kind": item.kind.name(),
            "path": item.path,
            "title": item.title.as_deref().filter(|_| item.kind == MediaKind::Audio).unwrap_or_else(|| file_name(&item.path)),
            "subtitle": item.artist.as_deref().unwrap_or_default(),
            "progress": item.progress(),
            "thumbnail": self.thumbnail_url(&item.path, self.folder_artwork && item.kind == MediaKind::Audio).unwrap_or_default(),
        })
    }

    /// A way back to the Qt thread for a worker.
    fn notifier(&mut self) -> Notifier<Message> {
        if let Some((notifier, _)) = &self.mailbox {
            return notifier.clone();
        }
        let (tx, rx) = unbounded();
        let notifier = Notifier::new(tx, self.get_thread_handle(), Self::pump_events);
        self.mailbox = Some((notifier.clone(), rx));
        notifier
    }

    /// Attaches a finished download, unless its request was canceled, and reports it with `linkFinished`.
    fn attach_downloaded(&mut self, download: LinkDownload) {
        if download.request != self.link_request {
            return;
        }
        let result = download.file.and_then(|file| {
            let lib = self.library_mut().ok_or("The media library is unavailable.")?;
            let by_name = download.target != "file";
            let attached = lib
                .attach_to_each(download.kind, &file, &download.videos, by_name)
                .map_err(|error| error.to_string())?;
            if attached == 0 {
                return Err("No video matches that file name.".to_owned());
            }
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

    /// Runs a write for a local file; with `notify`, tells QML that the index changed.
    fn update(&mut self, path: &str, notify: bool, write: impl FnOnce(&Library) -> vlc2_library::Result<()>) {
        if !path.starts_with('/') {
            return;
        }
        if notify {
            self.change(|lib| write(lib));
        } else if let Some(Err(err)) = self.library().map(write) {
            tracing::warn!("library update failed: {err}");
        }
    }

    /// Runs a write and tells QML that the index changed.
    fn change(&mut self, write: impl FnOnce(&mut Library) -> vlc2_library::Result<()>) {
        let Some(library) = self.library_mut() else {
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

    /// What `read` finds in the index; its default when the index is unavailable or fails.
    fn query<T: Default>(&mut self, read: impl FnOnce(&Library) -> vlc2_library::Result<T>) -> T {
        match self.library().map(read) {
            Some(Ok(found)) => found,
            Some(Err(err)) => {
                tracing::warn!("library query failed: {err}");
                T::default()
            }
            None => T::default(),
        }
    }

    /// JSON array of `items` as `folder` returns them.
    fn media_list(&mut self, items: &[MediaItem]) -> String {
        serde_json::Value::from_iter(items.iter().map(|item| self.media_json(item))).to_string()
    }
}

/// `~/.local/share/vlc2/library.db` (or the platform equivalent).
fn database_path() -> Option<PathBuf> {
    crate::paths::dirs().map(|dirs| dirs.data_dir().join("library.db"))
}

/// Reads the album, track and disc tags of songs not read yet, for the album / track / disc orders.
/// Runs on the scan worker, which then reports the scan finished.
fn read_music_tags(lib: &Library) {
    let songs = match lib.untagged_songs() {
        Ok(songs) => songs,
        Err(err) => {
            tracing::warn!("cannot list untagged songs: {err}");
            return;
        }
    };
    let mut reader = vlc2_core::Prober::default();
    let mut stored = 0;
    for song in &songs {
        let found = match reader.probe(song) {
            Ok(found) => found.unwrap_or_default(),
            Err(err) => {
                tracing::warn!("cannot probe {song}: {err}");
                continue;
            }
        };
        let tags =
            vlc2_library::MusicTags { artist: found.artist, album: found.album, track: found.track, disc: found.disc };
        if let Err(err) = lib.set_music_tags(song, &tags) {
            tracing::warn!("cannot store the tags of {song}: {err}");
        } else {
            stored += 1;
        }
    }
    if stored > 0 {
        tracing::info!("stored the tags of {stored} songs");
    }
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

fn folder_json(path: &str) -> serde_json::Value {
    json!({ "kind": "folder", "path": path, "title": file_name(path), "progress": 0 })
}

fn playlist_json(list: &Playlist) -> serde_json::Value {
    json!({
        "kind": "playlist",
        "id": list.id,
        "title": list.name,
        "length": list.length,
        "streams": list.streams,
        "progress": 0,
        "thumbnail": list.image.as_ref().map(crate::paths::file_url).unwrap_or_default(),
    })
}

fn file_name(path: &str) -> &str {
    Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path)
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}

#[cfg(test)]
mod history_tests {
    use super::History;

    #[test]
    fn the_privacy_rows_choose_what_is_remembered() {
        assert!(History::default().remembers("/films/a.mkv"));
        assert!(!History::new(false, "", true).remembers("/films/a.mkv"));
        let history = History::new(true, " Private, ,secret ", true);
        assert!(!history.remembers("/home/me/PRIVATE/a.mkv"));
        assert!(!history.remembers("https://host/secret.mp4"));
        assert!(history.remembers("/films/a.mkv"));
    }
}
