//! What a media file holds (container, length, streams), read by a private mpv
//! for the Properties dialog.

use libmpv2::events::Event;

use crate::oneshot::private_mpv;
use crate::{Result, TrackKind, list};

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
    let mpv = private_mpv(|init| {
        init.set_property("vo", "null")?;
        init.set_property("ao", "null")?;
        init.set_property("pause", true)?;
        init.set_property("hwdec", "no")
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
    let streams = list::read(&mpv, "track-list", |track| {
        let text = |key: &str| track.text(key).filter(|v| !v.is_empty());
        let int = |key: &str| track.int(key).filter(|v| *v > 0);
        Some(Stream {
            kind: TrackKind::from_mpv(&text("type")?)?,
            codec: text("codec").unwrap_or_default(),
            language: text("lang"),
            title: text("title"),
            width: int("demux-w"),
            height: int("demux-h"),
            fps: track.float("demux-fps").filter(|v| *v > 0.0),
            channels: int("demux-channel-count"),
            sample_rate: int("demux-samplerate"),
        })
    });
    // Tag keys differ in case between formats ("ALBUM", "album", "Album").
    let tags = list::read(&mpv, "metadata/list", |tag| {
        let text = |key: &str| tag.text(key).filter(|v| !v.is_empty());
        Some((text("key")?.to_lowercase(), text("value")?))
    });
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
