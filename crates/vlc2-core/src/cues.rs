//! When each subtitle of a track shows, for the seek bar's subtitle timeline (D-059).

use std::process::Command;

use crate::{Error, Result};

/// Bitmap subtitle packets this small (PGS) only clear the screen.
const CLEARING_PACKET: u64 = 64;

/// One subtitle on screen, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
}

/// Whether the cues of a file at `url` can be read: local files only, like the waveform.
pub fn has_cues(url: &str) -> bool {
    match url.split_once("://") {
        Some((scheme, _)) => scheme.eq_ignore_ascii_case("file"),
        None => !url.is_empty(),
    }
}

/// Reads the cues of stream `stream` (FFmpeg's stream index, mpv's `ff-index`) of the
/// local file `file` with ffprobe. Reads the whole file, so call it from a worker thread.
pub fn subtitle_cues(file: &str, stream: i64) -> Result<Vec<Cue>> {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-select_streams", &stream.to_string()])
        .args(["-show_entries", "packet=pts_time,duration_time,size", "-of", "csv=p=0"])
        .arg(file)
        .output()?;
    if !out.status.success() {
        return Err(Error::Clip(String::from_utf8_lossy(&out.stderr).trim().to_owned()));
    }
    Ok(parse_cues(&String::from_utf8_lossy(&out.stdout)))
}

/// Cues from ffprobe's `pts_time,duration_time,size` lines, in time order. A packet
/// without a duration (PGS) shows until the next one, unless it only clears the screen.
fn parse_cues(csv: &str) -> Vec<Cue> {
    let mut packets: Vec<(f64, Option<f64>, u64)> = csv
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(',').map(str::trim);
            let start = fields.next()?.parse::<f64>().ok()?;
            let duration = fields.next().and_then(|d| d.parse::<f64>().ok()).filter(|d| *d > 0.0);
            let size = fields.next().and_then(|s| s.parse().ok()).unwrap_or(u64::MAX);
            Some((start, duration, size))
        })
        .collect();
    packets.sort_by(|a, b| a.0.total_cmp(&b.0));
    packets
        .iter()
        .enumerate()
        .filter_map(|(i, &(start, duration, size))| {
            let end = match duration {
                Some(duration) => start + duration,
                None if size > CLEARING_PACKET => packets.get(i + 1)?.0,
                None => return None,
            };
            (end > start).then_some(Cue { start, end })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: f64, end: f64) -> Cue {
        Cue { start, end }
    }

    #[test]
    fn text_cues_keep_their_durations_in_time_order() {
        let csv = "12.500000,2.000000,40\n1.000000,1.500000,22\n4.000000,N/A,30\n";
        assert_eq!(parse_cues(csv), [cue(1.0, 2.5), cue(12.5, 14.5)]);
    }

    #[test]
    fn bitmap_cues_show_until_the_next_packet_and_clearing_packets_add_none() {
        let csv = "10.0,N/A,5120\n13.0,N/A,30\n20.0,N/A,4800\n";
        assert_eq!(parse_cues(csv), [cue(10.0, 13.0)]);
        // Some containers give them a zero duration instead.
        let csv = "10.0,0.000000,5120\n13.0,0.000000,30\n";
        assert_eq!(parse_cues(csv), [cue(10.0, 13.0)]);
    }

    #[test]
    fn only_local_files_have_cues() {
        assert!(has_cues("/media/film.mkv"));
        assert!(has_cues("file:///media/film.mkv"));
        assert!(!has_cues("https://example.org/film.mkv"));
        assert!(!has_cues("av://lavfi:testsrc"));
        assert!(!has_cues(""));
    }

    #[test]
    fn ffprobe_reads_the_cues_of_an_embedded_track() {
        let dir = tempfile::tempdir().unwrap();
        let srt = dir.path().join("cues.srt");
        std::fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,500\nOne\n\n2\n00:00:04,000 --> 00:00:05,000\nTwo\n")
            .unwrap();
        let film = dir.path().join("film.mkv");
        let made = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=160x120:d=6", "-i"])
            .arg(&srt)
            .args(["-map", "0", "-map", "1", "-c:v", "libx264", "-c:s", "srt"])
            .arg(&film)
            .status()
            .unwrap();
        assert!(made.success());

        let cues = subtitle_cues(film.to_str().unwrap(), 1).unwrap();
        assert_eq!(cues.len(), 2, "{cues:?}");
        assert!((cues[0].start - 1.0).abs() < 0.01 && (cues[0].end - 2.5).abs() < 0.01, "{cues:?}");
        assert!((cues[1].start - 4.0).abs() < 0.01 && (cues[1].end - 5.0).abs() < 0.01, "{cues:?}");
        assert!(subtitle_cues(dir.path().join("missing.mkv").to_str().unwrap(), 0).is_err());
    }
}
