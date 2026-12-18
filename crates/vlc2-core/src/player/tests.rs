//! Playback tests against a real, headless mpv.

use super::*;
use crate::effects::audio_filters_with;
use crate::test_support::{headless, only, started, wait_for};
use crate::*;
use std::time::{Duration, Instant};

#[test]
fn a_fixed_output_lists_no_devices() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=30");
    let deadline = Instant::now() + Duration::from_secs(3);
    let events: Vec<_> =
        std::iter::from_fn(|| rx.recv_timeout(deadline.checked_duration_since(Instant::now())?).ok()).collect();
    assert!(events.contains(&PlayerEvent::FileLoaded), "{events:?}");
    assert!(!events.iter().any(|e| matches!(e, PlayerEvent::AudioDevices(_))), "{events:?}");
}

#[test]
fn plays_lavfi_source_and_reports_time() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=frequency=440:duration=3");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Duration(d) if (*d - 3.0).abs() < 0.1)));
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)));
}

#[test]
fn statistics_show_and_hide_once_each() {
    let player = Player::new(&headless(), |_| {}).unwrap();
    // While the overlay is up, the stats script holds its page keys in a forced section.
    let shown = || {
        let bindings = player.mpv.get_property::<String>("input-bindings").unwrap_or_default();
        bindings.contains("input_forced_stats")
    };
    let settle = |want: bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while shown() != want && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        shown() == want
    };
    assert!(!shown());
    player.show_statistics(true);
    player.show_statistics(true);
    assert!(settle(true), "on shows the overlay, and a repeat leaves it up");
    std::thread::sleep(Duration::from_millis(300));
    assert!(shown(), "a repeated on does not toggle it off");
    player.show_statistics(false);
    player.show_statistics(false);
    assert!(settle(false), "off hides it");
    std::thread::sleep(Duration::from_millis(300));
    assert!(!shown(), "a repeated off does not toggle it on");
}

#[test]
fn options_given_with_a_file_hold_for_that_file_only() {
    let (player, rx) = started();
    let tracks = |want: i64| {
        let deadline = Instant::now() + Duration::from_secs(10);
        while player.mpv.get_property::<i64>("track-list/count").unwrap_or(-1) != want && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        player.mpv.get_property::<i64>("track-list/count").unwrap_or(-1)
    };
    // A capture's picture with its sound from elsewhere.
    player.open_with("av://lavfi:testsrc=duration=5", "audio-file=av://lavfi:sine=duration=5");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    assert_eq!(tracks(2), 2, "the picture and the added sound");
    player.open("av://lavfi:testsrc=duration=5");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    assert_eq!(tracks(1), 1, "the next file has no added sound");
}

#[test]
fn versions_name_mpv_and_ffmpeg() {
    let player = Player::new(&headless(), |_| {}).unwrap();
    let (mpv, ffmpeg) = player.versions();
    assert!(mpv.starts_with("mpv "), "{mpv}");
    assert!(!ffmpeg.is_empty());
}

#[test]
fn the_mixer_shows_the_app_as_mediacone() {
    let player = Player::new(&headless(), |_| {}).unwrap();
    assert_eq!(player.mpv.get_property::<String>("audio-client-name").unwrap(), "MediaCone");
}

#[test]
fn a_json_log_records_playback() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vlc2.log");
    let mut config = headless();
    config.log_level = "all=info".into();
    let player = Player::new(&config, |_| {}).unwrap();
    player.set_log(path.to_str().unwrap(), LogFormat::Json, LogDetails::Everything);
    player.open("av://lavfi:sine=frequency=440:duration=1");
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut text = String::new();
    while Instant::now() < deadline {
        text = std::fs::read_to_string(&path).unwrap_or_default();
        if text.lines().any(|line| serde_json::from_str::<serde_json::Value>(line).is_ok()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("no json log line in {text:?}");
}

#[test]
fn log_details_choose_how_much_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let read = |details, name: &str| {
        let path = dir.path().join(name);
        // The terminal level must not decide what the log keeps.
        let player = Player::new(&headless(), |_| {}).unwrap();
        player.set_log(path.to_str().unwrap(), LogFormat::Plain, details);
        player.open("av://lavfi:sine=frequency=440:duration=0.3");
        player.open("/vlc2-missing/file.mkv");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !std::fs::read_to_string(&path).unwrap_or_default().contains("vlc2-missing")
        {
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(player);
        std::fs::read_to_string(&path).unwrap_or_default()
    };
    let everything = read(LogDetails::Everything, "all.log");
    assert!(everything.lines().any(|line| line.starts_with("[debug]")), "everything keeps debug lines");
    assert!(everything.lines().all(|line| line.starts_with('[') && line.contains("][")), "plain lines: {everything}");
    let errors = read(LogDetails::Errors, "errors.log");
    assert!(errors.contains("vlc2-missing"), "the failed open is an error: {errors}");
    assert!(errors.lines().all(|line| line.starts_with("[error]") || line.starts_with("[fatal]")), "{errors}");
    let warnings = read(LogDetails::Warnings, "warnings.log");
    assert!(warnings.lines().all(|line| ["[error]", "[fatal]", "[warn]"].iter().any(|level| line.starts_with(level))));
}

#[test]
fn the_last_file_reports_its_end() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=0.3");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Ended(true)));
    // Paused, so the short clip cannot reach its end again before mpv reports
    // `eof-reached` false: mpv only reports a property's latest value.
    player.set_paused(true);
    player.seek_to(0.0);
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Ended(false)), "seeking back leaves the end");
}

#[test]
fn reports_the_size_of_the_picture() {
    let (player, rx) = started();
    player.open("av://lavfi:testsrc=size=320x240:rate=10:duration=2");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 320, height: 240 }));
}

#[test]
fn crop_follows_the_next_file_and_comes_off() {
    let (player, rx) = started();
    player.open("av://lavfi:testsrc=size=640x360:rate=10:duration=30");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 640, height: 360 }));
    player.crop_to(Some(4.0 / 3.0));
    assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 480, height: 360 }));
    // Another file is cropped to the same aspect from its own size.
    player.open("av://lavfi:testsrc=size=320x180:rate=10:duration=30");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 240, height: 180 }));
    player.crop_to(None);
    assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 320, height: 180 }));
}

#[test]
fn an_audio_file_joins_the_tracks_once() {
    let (player, rx) = started();
    player.open("av://lavfi:testsrc=size=320x240:rate=10:duration=30");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    let dub = "av://lavfi:sine=frequency=330:duration=30";
    let external_audio = |tracks: &[Track]| tracks.iter().filter(|t| t.kind == TrackKind::Audio && t.external).count();
    player.add_audio(dub);
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Tracks(tracks) if external_audio(tracks) == 1)));
    // The second add is skipped; the volume change after it marks the end of the check.
    player.add_audio(dub);
    player.set_volume(55.0);
    let twice = std::cell::Cell::new(false);
    assert!(wait_for(&rx, |e| {
        twice.set(twice.get() || matches!(e, PlayerEvent::Tracks(tracks) if external_audio(tracks) > 1));
        *e == PlayerEvent::Volume(55.0)
    }));
    assert!(!twice.get(), "added twice");
}

#[test]
fn pause_and_volume_round_trip() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=5");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    player.set_paused(true);
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Paused(true)));
    player.set_volume(42.0);
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Volume(42.0)));
    player.open("av://lavfi:sine=duration=5");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Paused(false)), "opening a file plays it");
}

#[test]
fn options_reach_mpv_and_bad_ones_are_ignored() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=5");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    // Rejected names and values must not stop later ones from arriving.
    player.set_option("no-such-option", "1");
    player.set_option("mute", "not a flag");
    player.set_option("mute", "yes");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Muted(true)));
    player.set_option("volume", "37");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Volume(37.0)));
}

#[test]
fn seek_moves_position() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=30");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    player.set_paused(true);
    assert!(wait_for(&rx, |e| *e == PlayerEvent::Paused(true)));
    player.seek_to(20.0);
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if (*t - 20.0).abs() < 0.5)));
    // mpv can report the requested timestamp before the absolute seek has settled.
    let deadline = Instant::now() + Duration::from_secs(5);
    while player.mpv.get_property::<bool>("seeking").unwrap() {
        assert!(Instant::now() < deadline, "absolute seek did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
    player.seek_by(-5.0);
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if (*t - 15.0).abs() < 0.5)));
}

#[test]
fn queue_next_and_previous() {
    let (player, rx) = started();
    let playing = |rx: &crossbeam_channel::Receiver<PlayerEvent>, hz: &str| {
        wait_for(rx, |e| matches!(e, PlayerEvent::Title(t) if t.contains(hz)))
    };
    player.open("av://lavfi:sine=frequency=440:duration=30");
    player.enqueue("av://lavfi:sine=frequency=880:duration=30");
    assert!(playing(&rx, "440"));
    player.next();
    assert!(playing(&rx, "880"));
    // Already at the end: `next` must not stop playback.
    player.next();
    player.previous();
    assert!(playing(&rx, "440"));
}

#[test]
fn queue_lists_jumps_moves_and_removes() {
    let (player, rx) = started();
    let tone = |hz: u32| format!("av://lavfi:sine=frequency={hz}:duration=30");
    let queue_is = |rx: &crossbeam_channel::Receiver<PlayerEvent>, expected: &[(u32, bool)]| {
        let expected: Vec<QueueEntry> =
            expected.iter().map(|&(hz, current)| QueueEntry { path: tone(hz), current }).collect();
        wait_for(rx, |e| matches!(e, PlayerEvent::Queue(queue) if *queue == expected))
    };
    player.open(&tone(440));
    player.enqueue(&tone(550));
    player.enqueue(&tone(660));
    assert!(queue_is(&rx, &[(440, true), (550, false), (660, false)]));
    // mpv drops a jump that arrives while it is still starting a file (seen under load).
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    player.play_queued(2);
    assert!(queue_is(&rx, &[(440, false), (550, false), (660, true)]));
    player.move_queued(0, 1);
    assert!(queue_is(&rx, &[(550, false), (440, false), (660, true)]));
    player.move_queued(2, 0);
    assert!(queue_is(&rx, &[(660, true), (550, false), (440, false)]));
    player.remove_queued(1);
    assert!(queue_is(&rx, &[(660, true), (440, false)]));

    // Shuffling keeps the entries and the playing one; unshuffling restores the order.
    for hz in [770, 880, 990, 1100, 1210, 1320] {
        player.enqueue(&tone(hz));
    }
    let ordered = [
        (660, true),
        (440, false),
        (770, false),
        (880, false),
        (990, false),
        (1100, false),
        (1210, false),
        (1320, false),
    ];
    assert!(queue_is(&rx, &ordered));
    player.shuffle_queue(true);
    let mut wanted: Vec<String> = ordered.iter().map(|&(hz, _)| tone(hz)).collect();
    wanted.sort();
    assert!(wait_for(&rx, |e| match e {
        PlayerEvent::Queue(queue) => {
            let mut paths: Vec<String> = queue.iter().map(|entry| entry.path.clone()).collect();
            let moved = paths != ordered.iter().map(|&(hz, _)| tone(hz)).collect::<Vec<_>>();
            paths.sort();
            moved && paths == wanted && queue.iter().any(|entry| entry.current && entry.path == tone(660))
        }
        _ => false,
    }));
    player.shuffle_queue(false);
    assert!(queue_is(&rx, &ordered));
}

#[test]
fn external_subtitle_is_listed_selected_and_can_be_turned_off() {
    let dir = std::env::temp_dir().join(format!("vlc2-core-subs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let srt = dir.join("Episode_EN.srt");
    std::fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,000\nHello\n").unwrap();

    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=30");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    let subtitles =
        |tracks: &[Track]| tracks.iter().filter(|t| t.kind == TrackKind::Subtitle).cloned().collect::<Vec<_>>();

    player.add_subtitle(srt.to_str().unwrap());
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks)
    == [Track {
        id: 1,
        kind: TrackKind::Subtitle,
        title: "Episode_EN.srt".into(),
        selected: true,
        secondary: false,
        external: true,
        image: false,
        file: Some(srt.to_str().unwrap().into()),
        stream: Some(0),
    }])));

    player.select_track(TrackKind::Subtitle, None);
    assert!(wait_for(
        &rx,
        |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().all(|t| !t.selected))
    ));
    // Adding the same file again selects it instead of listing it twice.
    player.add_subtitle(srt.to_str().unwrap());
    assert!(wait_for(
        &rx,
        |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).len() == 1 && subtitles(tracks)[0].selected)
    ));
    player.select_track(TrackKind::Subtitle, None);
    assert!(wait_for(
        &rx,
        |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().all(|t| !t.selected))
    ));
    player.select_track(TrackKind::Subtitle, Some(1));
    assert!(wait_for(
        &rx,
        |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().any(|t| t.selected))
    ));
    // Cycling goes past the last track to "off" and back to the first.
    player.cycle_track(TrackKind::Subtitle);
    assert!(wait_for(
        &rx,
        |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().all(|t| !t.selected))
    ));
    player.cycle_track(TrackKind::Subtitle);
    assert!(wait_for(
        &rx,
        |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().any(|t| t.selected))
    ));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_position_is_thinned_while_playing_only() {
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    let mut position = Position::default();
    let mut passes = |seconds: f64, ms: u64| position.passes(&PlayerEvent::TimePos(seconds), at(ms));
    assert!(passes(1.0, 0));
    assert!(!passes(1.016, 16), "a frame later");
    assert!(!passes(1.033, 33));
    assert!(passes(1.05, 50), "50 ms later");
    assert!(passes(30.0, 60), "a seek");
    let mut position = Position::default();
    assert!(position.passes(&PlayerEvent::Paused(true), at(0)));
    assert!(position.passes(&PlayerEvent::TimePos(2.0), at(1)));
    assert!(position.passes(&PlayerEvent::TimePos(2.04), at(10)), "a frame step while paused");
    assert!(position.passes(&PlayerEvent::Volume(50.0), at(11)), "other events always pass");
}

#[test]
fn crop_keeps_the_centre_at_the_shown_aspect() {
    assert_eq!(crop_size(1920.0, 1080.0, 1.0, 2.35), Some((1920, 817)));
    assert_eq!(crop_size(1920.0, 1080.0, 1.0, 4.0 / 3.0), Some((1440, 1080)));
    assert_eq!(crop_size(1920.0, 1080.0, 1.0, 16.0 / 9.0), None, "already 16:9");
    // Anamorphic DVD: 720x576 stored, 16:9 shown.
    let par = 16.0 / 9.0 * 576.0 / 720.0;
    assert_eq!(crop_size(720.0, 576.0, par, 4.0 / 3.0), Some((540, 576)));
    assert_eq!(crop_size(0.0, 0.0, 1.0, 1.0), None);
}

#[test]
fn mpv_plays_each_fallback_spatial_chain() {
    let phones = Spatial::Headphones { sofa: None, hrir: None };
    for (spatial, has) in [
        (phones.clone(), only(&[])),
        (Spatial::Crossfeed, only(&[])),
        (Spatial::Speakers, only(&[])),
        (phones, only(&["crossfeed"])),
    ] {
        let (player, rx) = started();
        let effects = AudioEffects { spatial: Some(spatial.clone()), ..AudioEffects::default() };
        player.set_option("af", &audio_filters_with(&effects, None, &has));
        player.open("av://lavfi:sine=duration=1");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)), "{spatial:?} plays");
    }
}

#[test]
fn mpv_shows_each_visualizer_as_video() {
    for visualizer in [Visualizer::Spectrometer, Visualizer::Scope, Visualizer::Spectrum, Visualizer::Waveform] {
        let (player, rx) = started();
        player.set_option("lavfi-complex", &visualizer.graph(320, 180).unwrap());
        player.open("av://lavfi:sine=duration=2");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert!(
            wait_for(&rx, |e| matches!(e, PlayerEvent::VideoSize { width: 320, height: 180, .. })),
            "{visualizer:?} gives a 320x180 picture"
        );
    }
}

#[test]
fn a_visualizer_set_while_a_song_plays_takes_over_the_picture() {
    let (player, rx) = started();
    player.open("av://lavfi:sine=duration=5");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    player.set_graph(&Visualizer::Spectrum.graph(320, 180).unwrap(), 1.0);
    assert!(
        wait_for(&rx, |e| matches!(e, PlayerEvent::VideoSize { width: 320, height: 180, .. })),
        "the graph applies at runtime"
    );
    player.set_graph("", 1.0);
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded), "clearing it restarts the file");
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 1.2)), "from where it was, with sound");
}

#[test]
fn mpv_plays_through_each_spatial_mode() {
    for spatial in [Spatial::Headphones { sofa: None, hrir: None }, Spatial::Crossfeed, Spatial::Speakers] {
        let (player, rx) = started();
        let effects = AudioEffects { spatial: Some(spatial.clone()), ..AudioEffects::default() };
        player.set_option("af", &audio_filters(&effects, None));
        player.open("av://lavfi:sine=duration=1");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)), "{spatial:?} plays");
    }
}

#[test]
fn mpv_accepts_the_full_effects_chain() {
    let (player, rx) = started();
    let all = AudioEffects {
        stereo_mode: StereoMode::Mono,
        normalize: true,
        loudness_target: None,
        night_mode: true,
        compressor: true,
        compressor_params: None,
        stereo_widening: true,
        karaoke: true,
        chorus: true,
        pitch: 2.0,
        two_pass: true,
        spatial: None,
    };
    let equalizer = Equalizer { preamp: 2.0, bands: vec![(60.0, 3.0)] };
    player.set_option("af", &audio_filters(&all, Some(&equalizer)));
    player.open("av://lavfi:sine=duration=1");
    assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)), "audio plays through the chain");
}

#[test]
fn chapters_are_listed_and_can_be_jumped_to() {
    // Four seconds of silence as a WAV file, cut into two titled parts by an EDL.
    let dir = std::env::temp_dir().join(format!("vlc2-core-chapters-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wav = dir.join("silence.wav");
    let samples = 4 * 8000u32;
    let mut bytes = Vec::new();
    bytes.extend(b"RIFF");
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0]);
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend([1, 0, 8, 0]);
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, 128);
    std::fs::write(&wav, bytes).unwrap();
    let path = wav.to_str().unwrap();

    let (player, rx) = started();
    player.set_paused(true);
    player.open(&format!("edl://{path},0,2,title=One;{path},2,2,title=Two"));
    let expected = [Chapter { title: "One".into(), time: 0.0 }, Chapter { title: "Two".into(), time: 2.0 }];
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Chapters(chapters) if *chapters == expected)));

    // The new chapter and the new position are reported in either order.
    player.set_chapter(1);
    let (chapter, position) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    assert!(wait_for(&rx, |e| {
        match e {
            PlayerEvent::Chapter(Some(1)) => chapter.set(true),
            PlayerEvent::TimePos(seconds) if (*seconds - 2.0).abs() < 0.2 => position.set(true),
            _ => {}
        }
        chapter.get() && position.get()
    }));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unplayable_file_reports_error() {
    let (player, rx) = started();
    player.open("/nonexistent/file.mkv");
    assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::EndFile { error: Some(_) })));
}
