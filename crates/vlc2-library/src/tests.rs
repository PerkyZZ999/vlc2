use super::*;
use crate::schema::MIGRATIONS;

#[test]
fn xspf_lists_each_tracks_location_in_order() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<playlist xmlns="http://xspf.org/ns/0/" xmlns:vlc="http://www.videolan.org/vlc/playlist/ns/0/" version="1">
  <title>Playlist</title>
  <trackList>
<track><location>file:///m/one%20song.flac</location><title>One</title><duration>182000</duration></track>
<track><location>Films/A &amp; B.mkv</location></track>
<track><title>no location</title></track>
<track><location>https://example.com/live.m3u8</location></track>
  </trackList>
</playlist>"#;
    assert_eq!(
        xspf(text, Path::new("/home/me")).unwrap(),
        ["file:///m/one%20song.flac", "/home/me/Films/A & B.mkv", "https://example.com/live.m3u8"]
    );
    assert_eq!(xspf("#EXTM3U\n/m/one.flac\n", Path::new("/")), None);
    assert_eq!(xspf("<html/>", Path::new("/")), None);
}

#[test]
fn m3u_lists_length_title_and_path() {
    let mut song = MediaItem::unindexed("/m/one.flac".to_owned());
    (song.title, song.artist, song.duration) = (Some("Song".to_owned()), Some("Band".to_owned()), Some(181.6));
    let film = MediaItem::unindexed("/v/A film.mkv".to_owned());
    let stream = MediaItem::unindexed("https://example.com/live.m3u8".to_owned());
    assert_eq!(
        m3u(&[song, film, stream]),
        "#EXTM3U\n#EXTINF:182,Band - Song\n/m/one.flac\n#EXTINF:-1,A film\n/v/A film.mkv\n#EXTINF:-1,live\nhttps://example.com/live.m3u8\n"
    );
    assert_eq!(m3u(&[]), "#EXTM3U\n");
}

#[test]
fn resume_position_round_trip() {
    let lib = Library::open_in_memory().unwrap();
    assert_eq!(lib.position("/v/a.mkv").unwrap(), None);
    lib.save_position("/v/a.mkv", 12.5, 1).unwrap();
    lib.save_position("/v/a.mkv", 30.0, 2).unwrap();
    assert_eq!(lib.position("/v/a.mkv").unwrap(), Some(30.0));
    assert_eq!(lib.duration("/v/a.mkv").unwrap(), None);
    assert_eq!(lib.duration("/v/missing.mkv").unwrap(), None);
    lib.set_duration("/v/a.mkv", 90.5).unwrap();
    assert_eq!(lib.duration("/v/a.mkv").unwrap(), Some(90.5));
    assert_eq!(lib.media_item("/v/a.mkv").unwrap().map(|m| (m.position, m.duration)), Some((30.0, Some(90.5))));
    assert!(lib.media_item("/v/missing.mkv").unwrap().is_none());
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

/// `root/` with Shows/S01/{e1.mkv,e2.MP4}, Shows/notes.txt, Music/a.flac, top.webm.
fn sample_tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for file in ["Shows/S01/e1.mkv", "Shows/S01/e2.MP4", "Shows/notes.txt", "Music/a.flac", "top.webm"] {
        let path = dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }
    dir
}

fn names(entries: &[Entry], root: &str) -> Vec<String> {
    entries
        .iter()
        .map(|entry| match entry {
            Entry::Folder(path) => format!("{}/", &path[root.len() + 1..]),
            Entry::Media(item) => item.path[root.len() + 1..].to_owned(),
        })
        .collect()
}

#[test]
fn scan_indexes_media_and_lists_folders() {
    let dir = sample_tree();
    let root = dir.path().to_str().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 4, removed: 0 });
    assert_eq!(lib.roots().unwrap(), [root]);

    assert_eq!(names(&lib.folder(root, SortOrder::default(), None).unwrap(), root), ["Music/", "Shows/", "top.webm"]);
    assert_eq!(names(&lib.folder(&format!("{root}/Shows"), SortOrder::default(), None).unwrap(), root), ["Shows/S01/"]);
    let season = lib.folder(&format!("{root}/Shows/S01/"), SortOrder::default(), None).unwrap();
    assert_eq!(names(&season, root), ["Shows/S01/e1.mkv", "Shows/S01/e2.MP4"]);
    assert!(matches!(&season[0], Entry::Media(item) if item.kind == MediaKind::Video && item.position == 0.0));
    let music = lib.folder(&format!("{root}/Music"), SortOrder::default(), None).unwrap();
    assert!(matches!(&music[0], Entry::Media(item) if item.kind == MediaKind::Audio));

    // A kind keeps only that media, and only the folders that hold some.
    let videos = lib.folder(root, SortOrder::default(), Some(MediaKind::Video)).unwrap();
    assert_eq!(names(&videos, root), ["Shows/", "top.webm"]);
    let audio = lib.folder(root, SortOrder::default(), Some(MediaKind::Audio)).unwrap();
    assert_eq!(names(&audio, root), ["Music/"]);
    assert!(lib.folder(&format!("{root}/Music"), SortOrder::default(), Some(MediaKind::Video)).unwrap().is_empty());
}

#[test]
fn a_loose_file_keeps_out_of_scanned_folders() {
    let dir = sample_tree();
    let root = dir.path().to_str().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    let inside = dir.path().join("top.webm");
    assert!(lib.add_loose_file(&inside).unwrap());
    let listed = lib.folder(root, SortOrder::default(), None).unwrap();
    assert!(listed.iter().any(|entry| matches!(entry, Entry::Media(item) if item.path == inside.to_string_lossy())));

    let outside = tempfile::tempdir().unwrap();
    let loose = outside.path().join("song.mp3");
    std::fs::write(&loose, b"").unwrap();
    assert!(lib.add_loose_file(&loose).unwrap());
    assert!(!lib.add_loose_file(&dir.path().join("notes.txt")).unwrap());
    assert!(lib.roots().unwrap().contains(&LOOSE_ROOT.to_owned()));
    let files = lib.folder(LOOSE_ROOT, SortOrder::default(), None).unwrap();
    assert!(
        matches!(&files[..], [Entry::Media(item)] if item.path == loose.to_string_lossy() && item.kind == MediaKind::Audio)
    );

    lib.scan(dir.path(), false).unwrap();
    assert_eq!(lib.folder(LOOSE_ROOT, SortOrder::default(), None).unwrap().len(), 1);
}

#[test]
fn a_folder_summary_counts_everything_below_it() {
    let dir = sample_tree();
    let root = dir.path().to_str().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    lib.set_duration(&format!("{root}/Shows/S01/e1.mkv"), 1200.0).unwrap();
    lib.set_duration(&format!("{root}/Music/a.flac"), 200.5).unwrap();
    assert_eq!(
        lib.folder_summary(root).unwrap(),
        FolderSummary { videos: 3, songs: 1, folders: 3, duration: 1400.5 },
        "Shows, Shows/S01 and Music"
    );
    assert_eq!(
        lib.folder_summary(&format!("{root}/Shows/")).unwrap(),
        FolderSummary { videos: 2, songs: 0, folders: 1, duration: 1200.0 }
    );
    assert_eq!(
        lib.folder_summary(&format!("{root}/Sho")).unwrap(),
        FolderSummary::default(),
        "a name prefix is not a folder"
    );
}

#[test]
fn a_root_folder_summary_excludes_the_root_itself() {
    let lib = Library::open_in_memory().unwrap();
    lib.db
        .execute(
            "INSERT INTO media (path, folder, kind, duration, indexed) VALUES
         ('/movie.mkv', '/', 'video', 30, 1),
         ('/Music/song.flac', '/Music', 'audio', 60, 1),
         ('/outside.mkv', '/', 'video', 100, 0)",
            [],
        )
        .unwrap();
    assert_eq!(lib.folder_summary("/").unwrap(), FolderSummary { videos: 1, songs: 1, folders: 1, duration: 90.0 });
    assert_eq!(lib.folder_summary("").unwrap(), FolderSummary::default());
}

#[test]
fn hidden_files_and_folders_are_indexed_only_on_request() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.mkv", ".b.mkv", ".hidden/c.mkv", "shown/.d.mp3", "shown/e.mp3"] {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }
    let mut lib = Library::open_in_memory().unwrap();
    assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 2, removed: 0 });
    assert_eq!(lib.scan(dir.path(), true).unwrap(), ScanReport { added: 3, removed: 0 });
    assert_eq!(
        lib.scan(dir.path(), false).unwrap(),
        ScanReport { added: 0, removed: 3 },
        "turning it off forgets them again"
    );
}

#[test]
fn rescan_adds_new_files_and_drops_deleted_ones() {
    let dir = sample_tree();
    let root = dir.path().to_str().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    lib.save_position(&format!("{root}/top.webm"), 42.0, 7).unwrap();

    std::fs::remove_file(dir.path().join("Shows/S01/e1.mkv")).unwrap();
    std::fs::write(dir.path().join("Music/b.mp3"), b"").unwrap();
    assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 1, removed: 1 });
    assert_eq!(
        names(&lib.folder(&format!("{root}/Shows/S01"), SortOrder::default(), None).unwrap(), root),
        ["Shows/S01/e2.MP4"]
    );
    assert_eq!(
        names(&lib.folder(&format!("{root}/Music"), SortOrder::default(), None).unwrap(), root),
        ["Music/a.flac", "Music/b.mp3"]
    );
    // A rescan keeps what is known about the files that are still there.
    assert_eq!(lib.position(&format!("{root}/top.webm")).unwrap(), Some(42.0));
    assert_eq!(lib.scan(dir.path(), false).unwrap(), ScanReport { added: 0, removed: 0 });
}

#[test]
fn search_matches_file_names_only() {
    let dir = sample_tree();
    let root = dir.path().to_str().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    let found = |text: &str| {
        lib.search(text, SortOrder::default())
            .unwrap()
            .into_iter()
            .map(|m| m.path[root.len() + 1..].to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(found("E2"), ["Shows/S01/e2.MP4"]);
    assert_eq!(found("shows"), Vec::<String>::new());
    assert_eq!(found("."), ["Music/a.flac", "Shows/S01/e1.mkv", "Shows/S01/e2.MP4", "top.webm"]);
}

#[test]
fn home_rows_follow_playback_history() {
    let lib = Library::open_in_memory().unwrap();
    for (path, time) in [("/v/a.mkv", 10), ("/v/b.mkv", 20), ("/m/x.flac", 30), ("/m/y.mp3", 40), ("/m/x.flac", 50)] {
        lib.record_play(path, time).unwrap();
    }
    lib.save_position("/v/a.mkv", 300.0, 60).unwrap();
    lib.save_position("/v/b.mkv", 0.0, 70).unwrap();
    lib.set_duration("/v/a.mkv", 1200.0).unwrap();
    let watching = lib.continue_watching(10).unwrap();
    assert_eq!((watching[0].duration, watching[0].progress()), (Some(1200.0), 0.25));
    assert_eq!(lib.listen_again(1).unwrap()[0].progress(), 0.0);

    lib.set_tags("/m/x.flac", "untangle", "juxtopposed").unwrap();
    lib.set_tags("/m/y.mp3", "", "").unwrap();
    let songs = lib.listen_again(10).unwrap();
    assert_eq!((songs[0].title.as_deref(), songs[0].artist.as_deref()), (Some("untangle"), Some("juxtopposed")));
    assert_eq!((songs[1].title.as_deref(), songs[1].artist.as_deref()), (None, None));

    let paths = |items: Vec<MediaItem>| items.into_iter().map(|m| m.path).collect::<Vec<_>>();
    assert_eq!(paths(lib.continue_watching(10).unwrap()), ["/v/a.mkv"]);
    assert_eq!(paths(lib.listen_again(10).unwrap()), ["/m/x.flac", "/m/y.mp3"]);
    assert_eq!(paths(lib.listen_again(1).unwrap()), ["/m/x.flac"]);
    assert_eq!(lib.frequent_folders(10).unwrap(), ["/m", "/v"]);
}

#[test]
fn frequent_playlists_and_artists_follow_plays() {
    let mut lib = Library::open_in_memory().unwrap();
    for (path, artist) in [("/m/a.flac", "Zed"), ("/m/b.flac", "abba"), ("/m/c.flac", "abba"), ("/m/d.flac", "")] {
        lib.record_play(path, 1).unwrap();
        lib.set_tags(path, path, artist).unwrap();
    }
    lib.record_play("/m/a.flac", 2).unwrap();
    lib.record_play("/m/a.flac", 3).unwrap();
    lib.record_play("/v/x.mkv", 4).unwrap();
    assert_eq!(lib.frequent_artists(10).unwrap(), ["Zed", "abba"]);
    assert_eq!(lib.frequent_artists(1).unwrap(), ["Zed"]);
    let titles = |items: Vec<MediaItem>| items.into_iter().map(|m| m.path).collect::<Vec<_>>();
    assert_eq!(titles(lib.artist_songs("abba").unwrap()), ["/m/b.flac", "/m/c.flac"]);

    let small = lib.create_playlist("small", &["/m/b.flac".into(), "/m/c.flac".into()]).unwrap();
    let big = lib.create_playlist("big", &["/m/a.flac".into()]).unwrap();
    lib.create_playlist("unplayed", &["/m/never.flac".into()]).unwrap();
    let ids = |lists: Vec<Playlist>| lists.into_iter().map(|p| (p.id, p.length)).collect::<Vec<_>>();
    assert_eq!(ids(lib.frequent_playlists(10).unwrap()), [(big, 1), (small, 2)]);
    assert_eq!(lib.playlists().unwrap().len(), 3);
    assert_eq!(lib.media_count().unwrap(), 0, "played files outside the library folders are not counted");
}

#[test]
fn playlists_of_urls_are_streams() {
    let mut lib = Library::open_in_memory().unwrap();
    let radio =
        lib.create_playlist("Radio", &["https://a.example/live".into(), "rtsp://b.example/cam".into()]).unwrap();
    lib.create_playlist("Mixed", &["https://a.example/live".into(), "/m/a.flac".into()]).unwrap();
    lib.create_playlist("Empty", &[]).unwrap();
    let tv = lib.create_playlist("TV", &["udp://@239.0.0.1:1234".into()]).unwrap();
    let streams = |lists: Vec<Playlist>| lists.into_iter().filter(|p| p.streams).map(|p| p.name).collect::<Vec<_>>();
    assert_eq!(streams(lib.playlists().unwrap()), ["Radio", "TV"]);
    let latest = lib.latest_streams(10).unwrap();
    assert_eq!(latest.iter().map(|p| p.id).collect::<Vec<_>>(), [tv, radio]);
    assert_eq!(lib.latest_streams(1).unwrap().len(), 1);
}

fn item(path: &str) -> MediaItem {
    MediaItem::unindexed(path.to_owned())
}

fn sorted(order: &str, mut items: Vec<MediaItem>) -> Vec<String> {
    SortOrder::from_name(order).sort(&mut items);
    items.into_iter().map(|item| item.path[3..].to_owned()).collect()
}

#[test]
fn sort_orders() {
    let items = || {
        vec![
            MediaItem { modified: Some(30), artist: Some("Zed".into()), ..item("/v/b.mkv") },
            MediaItem { modified: Some(10), position: 5.0, artist: Some("abba".into()), ..item("/v/C.mkv") },
            MediaItem { modified: Some(20), watched: true, ..item("/v/a.mkv") },
            MediaItem { modified: Some(20), artist: Some("Abba".into()), ..item("/v/d.mkv") },
        ]
    };
    assert_eq!(sorted("title", items()), ["a.mkv", "b.mkv", "C.mkv", "d.mkv"]);
    assert_eq!(sorted("no such order", items()), ["a.mkv", "b.mkv", "C.mkv", "d.mkv"]);
    assert_eq!(sorted("title-desc", items()), ["d.mkv", "C.mkv", "b.mkv", "a.mkv"]);
    assert_eq!(sorted("unwatched", items()), ["b.mkv", "d.mkv", "a.mkv", "C.mkv"]);
    assert_eq!(sorted("watched", items()), ["a.mkv", "C.mkv", "b.mkv", "d.mkv"]);
    assert_eq!(sorted("newest", items()), ["b.mkv", "a.mkv", "d.mkv", "C.mkv"]);
    assert_eq!(sorted("oldest", items()), ["C.mkv", "a.mkv", "d.mkv", "b.mkv"]);
    assert_eq!(sorted("artist", items()), ["a.mkv", "C.mkv", "d.mkv", "b.mkv"]);
    assert_eq!(sorted("artist-desc", items()), ["b.mkv", "d.mkv", "C.mkv", "a.mkv"]);
}

#[test]
fn album_track_and_disc_orders() {
    let song = |path: &str, album: &str, disc, track| MediaItem {
        album: Some(album.to_owned()).filter(|album| !album.is_empty()),
        disc,
        track,
        ..item(path)
    };
    let items = || {
        vec![
            song("/m/a.mp3", "Zoo", Some(1), Some(2)),
            song("/m/b.mp3", "abbey", Some(2), Some(1)),
            song("/m/c.mp3", "Abbey", Some(1), Some(9)),
            song("/m/d.mp3", "", None, None),
            song("/m/e.mp3", "Zoo", Some(1), Some(1)),
        ]
    };
    assert_eq!(sorted("album", items()), ["d.mp3", "c.mp3", "b.mp3", "e.mp3", "a.mp3"]);
    assert_eq!(sorted("album-desc", items()), ["e.mp3", "a.mp3", "c.mp3", "b.mp3", "d.mp3"]);
    assert_eq!(sorted("track", items()), ["e.mp3", "b.mp3", "a.mp3", "c.mp3", "d.mp3"]);
    assert_eq!(sorted("track-desc", items()), ["c.mp3", "a.mp3", "e.mp3", "b.mp3", "d.mp3"]);
    assert_eq!(sorted("disc", items()), ["e.mp3", "a.mp3", "c.mp3", "b.mp3", "d.mp3"]);
    assert_eq!(sorted("disc-desc", items()), ["b.mp3", "e.mp3", "a.mp3", "c.mp3", "d.mp3"]);
}

#[test]
fn music_tags_are_read_once() {
    let dir = sample_tree();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    let songs = lib.untagged_songs().unwrap();
    assert!(!songs.is_empty() && songs.iter().all(|path| MediaKind::of(Path::new(path)) == Some(MediaKind::Audio)));
    let tags = MusicTags { artist: None, album: Some("Record".into()), track: Some(3), disc: Some(1) };
    lib.set_music_tags(&songs[0], &tags).unwrap();
    lib.set_tags(&songs[0], "", "Band").unwrap();
    lib.set_music_tags(&songs[0], &tags).unwrap();
    let item = lib.media_item(&songs[0]).unwrap().unwrap();
    assert_eq!(
        (item.album.as_deref(), item.track, item.disc, item.artist.as_deref()),
        (Some("Record"), Some(3), Some(1), Some("Band"))
    );
    assert!(!lib.untagged_songs().unwrap().contains(&songs[0]), "a rescan does not read it again");
    lib.scan(dir.path(), false).unwrap();
    assert!(!lib.untagged_songs().unwrap().contains(&songs[0]));
}

#[test]
fn marking_as_watched_fills_the_progress_until_played_again() {
    let dir = sample_tree();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    let path = dir.path().join("top.webm").to_string_lossy().into_owned();
    let top = |lib: &Library| lib.search("top", SortOrder::default()).unwrap().remove(0);
    assert!(top(&lib).modified.is_some_and(|time| time > 1_600_000_000));

    lib.save_position(&path, 40.0, 1).unwrap();
    lib.set_duration(&path, 100.0).unwrap();
    lib.mark_watched(&path).unwrap();
    assert_eq!((top(&lib).progress(), top(&lib).position), (1.0, 0.0));
    assert!(lib.continue_watching(5).unwrap().is_empty());

    lib.save_position(&path, 10.0, 2).unwrap();
    assert_eq!(top(&lib).progress(), 0.1);
}

#[test]
fn playlists_keep_their_entries_in_order() {
    let mut lib = Library::open_in_memory().unwrap();
    lib.save_position("/v/b.mkv", 12.0, 1).unwrap();
    let paths = ["/v/b.mkv".to_owned(), "https://example.com/a.mp3".to_owned()];
    let zed = lib.create_playlist("zed", &paths).unwrap();
    let abc = lib.create_playlist("Abc", &[]).unwrap();
    lib.add_to_playlist(zed, "/v/a.mkv").unwrap();
    lib.add_to_playlist(abc, "/v/a.mkv").unwrap();
    lib.add_to_playlist(999, "/v/a.mkv").unwrap();

    let listed = lib.playlists().unwrap();
    assert_eq!(
        listed,
        [
            Playlist { id: abc, name: "Abc".into(), length: 1, streams: false, image: None },
            Playlist { id: zed, name: "zed".into(), length: 3, streams: false, image: None }
        ]
    );
    let items = lib.playlist_items(zed).unwrap();
    let entries: Vec<_> = items.iter().map(|item| (item.path.as_str(), item.kind, item.position)).collect();
    assert_eq!(
        entries,
        [
            ("/v/b.mkv", MediaKind::Video, 12.0),
            ("https://example.com/a.mp3", MediaKind::Audio, 0.0),
            ("/v/a.mkv", MediaKind::Video, 0.0)
        ]
    );

    lib.remove_from_playlist(zed, 1).unwrap();
    lib.remove_from_playlist(zed, 5).unwrap();
    let paths: Vec<_> = lib.playlist_items(zed).unwrap().into_iter().map(|item| item.path).collect();
    assert_eq!(paths, ["/v/b.mkv", "/v/a.mkv"]);
    assert_eq!(lib.newest_playlist("/v/a.mkv").unwrap(), Some(abc.max(zed)));
    assert_eq!(lib.newest_playlist("/nowhere").unwrap(), None);
    // A later entry goes after the others even with a gap in the positions.
    lib.add_to_playlist(zed, "/v/c.mkv").unwrap();
    let paths: Vec<_> = lib.playlist_items(zed).unwrap().into_iter().map(|item| item.path).collect();
    assert_eq!(paths, ["/v/b.mkv", "/v/a.mkv", "/v/c.mkv"]);
    lib.rename_playlist(zed, "Best of").unwrap();
    lib.move_playlist_item(zed, 2, 0).unwrap();
    let paths: Vec<_> = lib.playlist_items(zed).unwrap().into_iter().map(|item| item.path).collect();
    assert_eq!(paths, ["/v/c.mkv", "/v/b.mkv", "/v/a.mkv"]);
    lib.set_playlist_image(zed, "/pictures/cover.png").unwrap();
    assert_eq!(
        lib.playlists().unwrap()[1],
        Playlist {
            id: zed,
            name: "Best of".into(),
            length: 3,
            streams: false,
            image: Some("/pictures/cover.png".into())
        }
    );

    lib.delete_playlist(zed).unwrap();
    assert_eq!(lib.playlists().unwrap().len(), 1);
    assert!(lib.playlist_items(zed).unwrap().is_empty());
}

#[test]
fn recent_lists_played_files_newest_first() {
    let dir = sample_tree();
    let mut lib = Library::open_in_memory().unwrap();
    lib.scan(dir.path(), false).unwrap();
    lib.save_position("/elsewhere/old.mkv", 1.0, 10).unwrap();
    lib.save_position("https://example.com/live", 0.0, 30).unwrap();
    lib.save_position(&dir.path().join("top.webm").to_string_lossy(), 5.0, 20).unwrap();
    let paths = |limit| lib.recent(limit).unwrap().into_iter().map(|item| item.path).collect::<Vec<_>>();
    assert_eq!(
        paths(2),
        ["https://example.com/live".to_owned(), dir.path().join("top.webm").to_string_lossy().into_owned()]
    );
    assert_eq!(paths(10).len(), 3);

    lib.clear_history().unwrap();
    assert!(paths(10).is_empty());
    assert!(lib.continue_watching(10).unwrap().is_empty());
    let root = dir.path().to_str().unwrap();
    assert_eq!(names(&lib.folder(root, SortOrder::default(), None).unwrap(), root), ["Music/", "Shows/", "top.webm"]);
}

#[test]
fn bookmarks_are_kept_per_file_in_playing_order() {
    let lib = Library::open_in_memory().unwrap();
    let late = lib.add_bookmark("/a.mkv", 44.125, "Second").unwrap();
    let early = lib.add_bookmark("/a.mkv", 42.023, "First").unwrap();
    lib.add_bookmark("/b.mkv", 1.0, "Other file").unwrap();
    assert_eq!(
        lib.bookmarks("/a.mkv").unwrap(),
        [
            Bookmark { id: early, position: 42.023, title: "First".into() },
            Bookmark { id: late, position: 44.125, title: "Second".into() },
        ]
    );
    lib.remove_bookmark(early).unwrap();
    assert_eq!(lib.bookmarks("/a.mkv").unwrap(), [Bookmark { id: late, position: 44.125, title: "Second".into() }]);
    assert_eq!(lib.bookmarks("/b.mkv").unwrap().len(), 1);
    assert!(lib.bookmarks("/c.mkv").unwrap().is_empty());
}

/// Migrations are only ever appended: a database left by any earlier
/// version must open, whatever step it stopped at.
#[test]
fn databases_of_every_earlier_version_open() {
    let dir = tempfile::tempdir().unwrap();
    for version in 0..=MIGRATIONS.len() {
        let path = dir.path().join(format!("v{version}.db"));
        let db = Connection::open(&path).unwrap();
        for sql in &MIGRATIONS[..version] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", version as i64).unwrap();
        drop(db);
        let mut lib = Library::open(&path).unwrap_or_else(|err| panic!("version {version}: {err}"));
        lib.create_playlist("p", &[]).unwrap();
        lib.attach(Attachment::Subtitle, "/v/a.mkv", &["/s/a.srt".into()]).unwrap();
        lib.attach(Attachment::Audio, "/v/a.mkv", &["/s/a.mka".into()]).unwrap();
    }
    assert!(MIGRATIONS[4].contains("CREATE TABLE playlists"), "the fifth migration is the playlists one");
}

#[test]
fn files_match_videos_by_name() {
    let subs: Vec<String> = [
        "The_Wand_S01E01_Spanish.srt",
        "the_wand_s01e01.SRT",
        "The_Wand_S01E010.srt",
        "The_Wand_S01E01.en.ass",
        "The_Wand_S01E02.srt",
        "notes.txt",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(
        matching_files("/v/The_Wand_S01E01.mp4", &subs),
        ["the_wand_s01e01.SRT", "The_Wand_S01E01_Spanish.srt", "The_Wand_S01E01.en.ass"]
    );
    assert_eq!(matching_files("The_Wand_S01E02.mkv", &subs), ["The_Wand_S01E02.srt"]);
    assert!(matching_files("The_Wand_S01E03.mkv", &subs).is_empty());
    assert!(
        Attachment::Subtitle.accepts(Path::new("/s/a.VTT")) && !Attachment::Subtitle.accepts(Path::new("/s/a.mp4"))
    );
}

#[test]
fn a_file_attached_to_each_video_matches_only_its_video_and_keeps_other_tracks() {
    let mut lib = Library::open_in_memory().unwrap();
    let videos: Vec<String> = vec!["/Shows/Episode.mkv".into(), "/Shows/Second.mkv".into()];
    lib.attach(Attachment::Subtitle, &videos[0], &["/subs/Episode.local.srt".into()]).unwrap();
    let file = "/cache/subtitles/hash/Episode.en.srt";
    assert_eq!(lib.attach_to_each(Attachment::Subtitle, file, &videos, true).unwrap(), 1);
    assert_eq!(lib.attached(Attachment::Subtitle, &videos[0]).unwrap(), ["/subs/Episode.local.srt", file]);
    assert!(lib.attached(Attachment::Subtitle, &videos[1]).unwrap().is_empty());
    lib.attach_to_each(Attachment::Subtitle, file, &videos, true).unwrap();
    assert_eq!(lib.attached(Attachment::Subtitle, &videos[0]).unwrap().len(), 2, "retry does not duplicate it");
    assert_eq!(lib.attach_to_each(Attachment::Subtitle, "/cache/Unrelated.srt", &videos, true).unwrap(), 0);
    assert_eq!(lib.attach_to_each(Attachment::Subtitle, "/cache/Unrelated.srt", &videos[1..], false).unwrap(), 1);
}

#[test]
fn attached_files_are_replaced_as_a_set_per_kind() {
    let mut lib = Library::open_in_memory().unwrap();
    let (sub, audio) = (Attachment::Subtitle, Attachment::Audio);
    assert!(lib.attached(sub, "/v/a.mkv").unwrap().is_empty());
    lib.attach(sub, "/v/a.mkv", &["/s/b.srt".into(), "/s/a.srt".into()]).unwrap();
    lib.attach(sub, "/v/other.mkv", &["/s/c.srt".into()]).unwrap();
    assert_eq!(lib.attached(sub, "/v/a.mkv").unwrap(), ["/s/b.srt", "/s/a.srt"]);
    lib.attach(sub, "/v/a.mkv", &["/s/a.srt".into()]).unwrap();
    assert_eq!(lib.attached(sub, "/v/a.mkv").unwrap(), ["/s/a.srt"]);
    assert_eq!(lib.attached(sub, "/v/other.mkv").unwrap(), ["/s/c.srt"]);
    // Audio tracks are kept apart from subtitles.
    lib.attach(audio, "/v/a.mkv", &["/s/a.French.mka".into()]).unwrap();
    assert_eq!(lib.attached(audio, "/v/a.mkv").unwrap(), ["/s/a.French.mka"]);
    assert_eq!(lib.attached(sub, "/v/a.mkv").unwrap(), ["/s/a.srt"]);
    assert!(audio.accepts(Path::new("/s/a.AC3")) && !audio.accepts(Path::new("/s/a.srt")));
    assert!(sub.accepts(Path::new("/s/a.srt")) && !sub.accepts(Path::new("/s/a.mka")));
}

#[test]
fn media_kind_comes_from_the_extension() {
    assert_eq!(MediaKind::of(Path::new("/a/Film.MKV")), Some(MediaKind::Video));
    assert_eq!(MediaKind::of(Path::new("song.opus")), Some(MediaKind::Audio));
    assert_eq!(MediaKind::of(Path::new("cover.jpg")), None);
    assert_eq!(MediaKind::of(Path::new("README")), None);
}

#[test]
fn favorites_are_marked_listed_last_first_and_unmarked() {
    let mut lib = Library::open_in_memory().unwrap();
    lib.set_favorite("/m/a.mkv", true, 10).unwrap();
    lib.set_favorite("/m/b.mkv", true, 20).unwrap();
    assert!(lib.is_favorite("/m/a.mkv").unwrap());
    assert!(!lib.is_favorite("/m/c.mkv").unwrap());
    let paths: Vec<String> = lib.favorites(10).unwrap().into_iter().map(|item| item.path).collect();
    assert_eq!(paths, ["/m/b.mkv", "/m/a.mkv"]);
    lib.set_favorite("/m/b.mkv", false, 30).unwrap();
    assert!(!lib.is_favorite("/m/b.mkv").unwrap());
    assert_eq!(lib.favorites(10).unwrap().len(), 1);
    let id = lib.create_playlist("Trip", &["/m/a.mkv".to_owned()]).unwrap();
    lib.set_playlist_favorite(id, true, 40).unwrap();
    assert!(lib.is_playlist_favorite(id).unwrap());
    assert_eq!(lib.favorite_playlists(10).unwrap()[0].name, "Trip");
}

#[test]
fn a_favorite_survives_play_history_and_clearing_it() {
    let lib = Library::open_in_memory().unwrap();
    lib.set_favorite("https://x.example/live", true, 10).unwrap();
    lib.save_position("https://x.example/live", 5.0, 11).unwrap();
    lib.clear_history().unwrap();
    assert!(lib.is_favorite("https://x.example/live").unwrap());
}

#[test]
fn a_rescan_keeps_favorites_and_a_removed_file_drops_out() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.mkv"), b"").unwrap();
    std::fs::write(dir.path().join("b.mkv"), b"").unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    let root = dir.path().display().to_string();
    lib.scan(dir.path(), false).unwrap();
    let (a, b) = (format!("{root}/a.mkv"), format!("{root}/b.mkv"));
    lib.set_favorite(&a, true, 1).unwrap();
    lib.set_favorite(&b, true, 2).unwrap();
    std::fs::remove_file(&b).unwrap();
    lib.scan(dir.path(), false).unwrap();
    assert!(lib.is_favorite(&a).unwrap());
    assert!(lib.favorites(10).unwrap().iter().all(|item| item.path != b));
}

#[test]
fn folder_artwork_takes_vlcs_names_in_its_order_whatever_the_case() {
    let dir = tempfile::tempdir().unwrap();
    let song = dir.path().join("01 Song.flac");
    std::fs::write(&song, b"").unwrap();
    assert_eq!(folder_artwork(&song), None);
    std::fs::write(dir.path().join("Front.JPG"), b"").unwrap();
    std::fs::write(dir.path().join("poster.jpg"), b"").unwrap();
    assert_eq!(folder_artwork(&song), Some(dir.path().join("Front.JPG")));
    std::fs::write(dir.path().join("Cover.jpg"), b"").unwrap();
    assert_eq!(folder_artwork(&song), Some(dir.path().join("Cover.jpg")));
}

#[test]
fn filtering_roots_respects_nested_paths_kind_and_removed_files() {
    let tree = sample_tree();
    let mut lib = Library::open_in_memory().unwrap();
    let root = tree.path().to_str().unwrap();
    lib.scan(tree.path(), false).unwrap();
    assert_eq!(lib.roots_for_kind(MediaKind::Audio).unwrap(), [root]);
    assert!(lib.holds_kind(&format!("{root}/Shows/"), MediaKind::Video).unwrap());
    assert!(!lib.holds_kind(&format!("{root}/Show"), MediaKind::Video).unwrap());
    assert!(!lib.holds_kind(&format!("{root}/Shows"), MediaKind::Audio).unwrap());
    std::fs::remove_file(tree.path().join("Music/a.flac")).unwrap();
    lib.scan(tree.path(), false).unwrap();
    assert!(lib.roots_for_kind(MediaKind::Audio).unwrap().is_empty());
    assert_eq!(lib.roots_for_kind(MediaKind::Video).unwrap(), [root]);
}
