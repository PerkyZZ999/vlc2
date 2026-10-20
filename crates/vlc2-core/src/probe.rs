//! What a media file holds (container, length, streams), read by a private mpv
//! for the Properties dialog.

use libmpv2::Mpv;
use libmpv2::events::Event;

use crate::{Result, TrackKind, ensure_c_numeric_locale};

/// One stream of a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Stream {
    pub kind: TrackKind,
    pub codec: String,
    pub language: Option<String>,
    pub title: Option<String>,
    /// Pictures: size and frame rate.
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub fps: Option<f64>,
    /// Sound: channels and sample rate.
    pub channels: Option<i64>,
    pub sample_rate: Option<i64>,
}

/// What `probe` found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Probe {
    pub container: String,
    pub duration: Option<f64>,
    pub title: String,
    pub streams: Vec<Stream>,
    /// Music tags; empty when the file has none.
    pub artist: Option<String>,
    pub album: Option<String>,
    pub track: Option<i64>,
    pub disc: Option<i64>,
}

/// Opens `url` paused in a private mpv and reads its streams; `None` when it
/// cannot be played. Blocks until mpv has opened it, so call it from a worker thread.
pub fn probe(url: &str) -> Result<Option<Probe>> {
    ensure_c_numeric_locale();
    let mpv = Mpv::with_initializer(|init| {
        init.set_property("vo", "null")?;
        init.set_property("ao", "null")?;
        init.set_property("pause", true)?;
        init.set_property("hwdec", "no")?;
        init.set_property("msg-level", "all=no")?;
        Ok(())
    })?;
    mpv.command("loadfile", &[url, "replace"])?;
    loop {
        match mpv.wait_event(10.0) {
            Some(Ok(Event::FileLoaded)) => break,
            Some(Ok(Event::EndFile(_) | Event::Shutdown) | Err(_)) | None => return Ok(None),
            _ => {}
        }
    }
    let text = |name: &str| mpv.get_property::<String>(name).ok().filter(|v| !v.is_empty());
    let int = |name: &str| mpv.get_property::<i64>(name).ok().filter(|v| *v > 0);
    let count = mpv.get_property::<i64>("track-list/count").unwrap_or(0);
    let streams = (0..count)
        .filter_map(|i| {
            let field = |name: &str| format!("track-list/{i}/{name}");
            let kind = match text(&field("type"))?.as_str() {
                "video" => TrackKind::Video,
                "audio" => TrackKind::Audio,
                "sub" => TrackKind::Subtitle,
                _ => return None,
            };
            Some(Stream {
                kind,
                codec: text(&field("codec")).unwrap_or_default(),
                language: text(&field("lang")),
                title: text(&field("title")),
                width: int(&field("demux-w")),
                height: int(&field("demux-h")),
                fps: mpv.get_property::<f64>(&field("demux-fps")).ok().filter(|v| *v > 0.0),
                channels: int(&field("demux-channel-count")),
                sample_rate: int(&field("demux-samplerate")),
            })
        })
        .collect();
    // Tag keys differ in case between formats ("ALBUM", "album", "Album").
    let tags: Vec<(String, String)> = (0..mpv.get_property::<i64>("metadata/list/count").unwrap_or(0))
        .filter_map(|i| {
            Some((text(&format!("metadata/list/{i}/key"))?.to_lowercase(), text(&format!("metadata/list/{i}/value"))?))
        })
        .collect();
    let tag = |key: &str| tags.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone());
    let number = |key: &str| tag(key).and_then(|value| leading_number(&value));
    Ok(Some(Probe {
        artist: tag("artist"),
        album: tag("album"),
        track: number("track"),
        disc: number("disc"),
        container: text("file-format").unwrap_or_default(),
        duration: mpv.get_property::<f64>("duration").ok().filter(|v| *v > 0.0),
        title: text("media-title").unwrap_or_default(),
        streams,
    }))
}

/// "3" or "3/12" (number of total): the 3.
fn leading_number(value: &str) -> Option<i64> {
    value.split('/').next()?.trim().parse().ok().filter(|number| *number > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_numbers_drop_their_total() {
        assert_eq!(leading_number("3/12"), Some(3));
        assert_eq!(leading_number(" 7 "), Some(7));
        assert_eq!(leading_number("A"), None);
        assert_eq!(leading_number("0"), None);
    }

    #[test]
    fn music_tags_are_read() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("song.flac");
        let made = std::process::Command::new("ffmpeg")
            .args(["-loglevel", "error", "-f", "lavfi", "-i", "sine=duration=1"])
            .args([
                "-metadata",
                "artist=Band",
                "-metadata",
                "album=Record",
                "-metadata",
                "track=3/12",
                "-metadata",
                "disc=2",
            ])
            .arg(&file)
            .status()
            .unwrap();
        assert!(made.success());
        let found = probe(file.to_str().unwrap()).unwrap().unwrap();
        assert_eq!(
            (found.artist.as_deref(), found.album.as_deref(), found.track, found.disc),
            (Some("Band"), Some("Record"), Some(3), Some(2))
        );
    }

    #[test]
    fn video_and_sound_are_described() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("film.mkv");
        let made = std::process::Command::new("ffmpeg")
            .args(["-loglevel", "error", "-f", "lavfi", "-i", "testsrc=size=320x240:rate=25:duration=4"])
            .args([
                "-f",
                "lavfi",
                "-i",
                "sine=sample_rate=48000:duration=4",
                "-ac",
                "2",
                "-c:v",
                "libx264",
                "-c:a",
                "aac",
            ])
            .args(["-metadata:s:a:0", "language=fre"])
            .arg(&file)
            .status()
            .unwrap();
        assert!(made.success());

        let found = probe(file.to_str().unwrap()).unwrap().unwrap();
        assert_eq!(found.container, "mkv");
        assert!((found.duration.unwrap() - 4.0).abs() < 0.1, "{:?}", found.duration);
        let video = found.streams.iter().find(|s| s.kind == TrackKind::Video).unwrap();
        assert_eq!(
            (video.codec.as_str(), video.width, video.height, video.fps),
            ("h264", Some(320), Some(240), Some(25.0))
        );
        let sound = found.streams.iter().find(|s| s.kind == TrackKind::Audio).unwrap();
        assert_eq!((sound.codec.as_str(), sound.channels, sound.sample_rate), ("aac", Some(2), Some(48000)));
        assert_eq!(sound.language.as_deref(), Some("fre"));

        assert_eq!(probe("/nonexistent/film.mkv").unwrap(), None);
    }
}
