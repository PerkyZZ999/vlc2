//! What mpv reports: tracks, the queue, chapters and audio devices, and the events that carry them.

use libmpv2::Mpv;

use crate::{TrackKind, list};

/// A video, audio or subtitle track of the current file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// mpv track id, unique per kind.
    pub id: i64,
    pub kind: TrackKind,
    /// Display name: the file name for external tracks, else the track title,
    /// the language, or "Track N".
    pub title: String,
    pub selected: bool,
    /// Shown together with the selected subtitle (`secondary-sid`). Never set for video or audio.
    pub secondary: bool,
    /// Loaded from a separate file (e.g. an `.srt`).
    pub external: bool,
    /// A still picture, such as the cover art of a music file.
    pub image: bool,
    /// The file holding the track: the separate file of an external track, otherwise `None` (the media itself).
    pub file: Option<String>,
    /// FFmpeg's index of the stream in its file (mpv `ff-index`).
    pub stream: Option<i64>,
}

/// What kind of file is playing, sent whenever the track list changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    /// mpv `path` of the file (path or URL).
    pub path: String,
    /// Audio without moving pictures: at most a cover image.
    pub music: bool,
    pub artist: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    /// mpv device name, e.g. `pipewire/alsa_output…`; `auto` picks the default.
    pub name: String,
    pub description: String,
    pub selected: bool,
}

/// One entry of the play queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry {
    /// Path or URL as it was queued.
    pub path: String,
    /// The one that is playing (or about to).
    pub current: bool,
}

/// A chapter of the current file.
#[derive(Debug, Clone, PartialEq)]
pub struct Chapter {
    pub title: String,
    /// Where it starts, in seconds.
    pub time: f64,
}

/// State changes reported by mpv.
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerEvent {
    TimePos(f64),
    Duration(f64),
    Paused(bool),
    Volume(f64),
    Muted(bool),
    Title(String),
    /// mpv is idle: nothing loaded.
    Idle(bool),
    /// The last file of the queue played to its end and stays on its last frame.
    Ended(bool),
    /// Size of the picture as shown (after aspect correction); zero without video.
    VideoSize {
        width: u32,
        height: u32,
    },
    /// The track list or the selection changed.
    Tracks(Vec<Track>),
    /// Follows every `Tracks` event while a file is loaded.
    Media(Media),
    /// The audio output devices or the selected one changed.
    AudioDevices(Vec<AudioDevice>),
    /// The play queue or the entry being played changed.
    Queue(Vec<QueueEntry>),
    Chapters(Vec<Chapter>),
    /// Index of the chapter being played; `None` before the first one or without chapters.
    Chapter(Option<usize>),
    FileLoaded,
    /// Playback stopped; `error` is set when the file could not be played.
    EndFile {
        error: Option<String>,
    },
    Shutdown,
}

pub(crate) fn read_tracks(mpv: &Mpv) -> Vec<Track> {
    let secondary = mpv.get_property::<i64>("secondary-sid").ok();
    list::read(mpv, "track-list", |track| {
        let kind = TrackKind::from_mpv(&track.text("type")?)?;
        let id = track.int("id")?;
        let external = track.flag("external");
        let file = track.text("external-filename").filter(|_| external);
        let file_name = file.as_deref().map(|path| base_name(path).to_owned());
        let title = file_name
            .or_else(|| track.text("title"))
            .or_else(|| track.text("lang").map(|code| language_name(&code).to_owned()))
            .unwrap_or_else(|| format!("Track {id}"));
        Some(Track {
            id,
            kind,
            title,
            selected: track.flag("selected"),
            secondary: kind == TrackKind::Subtitle && secondary == Some(id),
            external,
            image: track.flag("image") || track.flag("albumart"),
            file,
            stream: track.int("ff-index"),
        })
    })
}

/// Track id of the file `path` if it is loaded already (mpv finds subtitle files
/// named like the video by itself); adding it again would list it twice.
pub(crate) fn loaded_track(mpv: &Mpv, path: &str) -> Option<i64> {
    list::read(mpv, "track-list", |track| {
        track.int("id").filter(|_| track.text("external-filename").as_deref() == Some(path))
    })
    .into_iter()
    .next()
}

pub(crate) fn read_queue(mpv: &Mpv) -> Vec<QueueEntry> {
    let current = mpv.get_property::<i64>("playlist-pos").unwrap_or(-1);
    list::read(mpv, "playlist", |entry| {
        Some(QueueEntry { path: entry.text("filename")?, current: entry.index == current })
    })
}

pub(crate) fn read_chapters(mpv: &Mpv) -> Vec<Chapter> {
    list::read(mpv, "chapter-list", |chapter| {
        Some(Chapter { time: chapter.float("time")?, title: chapter.text("title").unwrap_or_default() })
    })
}

pub(crate) fn read_media(mpv: &Mpv, tracks: &[Track]) -> Option<Media> {
    let path = mpv.get_property::<String>("path").ok()?;
    let has_audio = tracks.iter().any(|t| t.kind == TrackKind::Audio);
    let has_video = tracks.iter().any(|t| t.kind == TrackKind::Video && !t.image);
    let artist = mpv.get_property::<String>("metadata/by-key/artist").ok().filter(|artist| !artist.is_empty());
    Some(Media { path, music: has_audio && !has_video, artist })
}

pub(crate) fn read_audio_devices(mpv: &Mpv) -> Vec<AudioDevice> {
    let current = mpv.get_property::<String>("audio-device").unwrap_or_default();
    list::read(mpv, "audio-device-list", |device| {
        let name = device.text("name")?;
        Some(AudioDevice {
            description: device.text("description").unwrap_or_else(|| name.clone()),
            selected: name == current,
            name,
        })
    })
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// English name for an ISO 639 language code; unknown codes are returned as they are.
fn language_name(code: &str) -> &str {
    const NAMES: &[(&[&str], &str)] = &[
        (&["en", "eng"], "English"),
        (&["fr", "fre", "fra"], "French"),
        (&["de", "ger", "deu"], "German"),
        (&["es", "spa"], "Spanish"),
        (&["it", "ita"], "Italian"),
        (&["pt", "por"], "Portuguese"),
        (&["nl", "dut", "nld"], "Dutch"),
        (&["sv", "swe"], "Swedish"),
        (&["no", "nor", "nob"], "Norwegian"),
        (&["da", "dan"], "Danish"),
        (&["fi", "fin"], "Finnish"),
        (&["pl", "pol"], "Polish"),
        (&["cs", "cze", "ces"], "Czech"),
        (&["hu", "hun"], "Hungarian"),
        (&["ro", "rum", "ron"], "Romanian"),
        (&["el", "gre", "ell"], "Greek"),
        (&["tr", "tur"], "Turkish"),
        (&["ru", "rus"], "Russian"),
        (&["uk", "ukr"], "Ukrainian"),
        (&["ar", "ara"], "Arabic"),
        (&["he", "heb"], "Hebrew"),
        (&["hi", "hin"], "Hindi"),
        (&["th", "tha"], "Thai"),
        (&["vi", "vie"], "Vietnamese"),
        (&["id", "ind"], "Indonesian"),
        (&["ja", "jpn"], "Japanese"),
        (&["ko", "kor"], "Korean"),
        (&["zh", "chi", "zho"], "Chinese"),
    ];
    let lower = code.to_ascii_lowercase();
    NAMES.iter().find(|(codes, _)| codes.contains(&lower.as_str())).map_or(code, |(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_codes_become_names() {
        assert_eq!(language_name("eng"), "English");
        assert_eq!(language_name("JA"), "Japanese");
        assert_eq!(language_name("tlh"), "tlh");
        assert_eq!(base_name("/media/subs/The_Wand_S01_EN.srt"), "The_Wand_S01_EN.srt");
    }
}
