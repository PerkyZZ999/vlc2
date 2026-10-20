//! A short speaker test on a private audio-only player, leaving playback intact.

use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use libmpv2::Mpv;
use libmpv2::events::Event;

use crate::{Error, Result};

// Quiet left tone, a gap, then a different right tone. Both transitions fall at zero crossings.
const SOURCE: &str =
    "av://lavfi:aevalsrc=0.1*sin(2*PI*440*t)*lt(t\\,0.6)|0.1*sin(2*PI*660*t)*gte(t\\,0.8):s=48000:d=1.4:c=stereo";
const TIMEOUT: Duration = Duration::from_secs(5);

type Settings = Vec<(&'static str, String)>;

/// Called on the command thread, after queued output/filter changes have applied.
pub(crate) fn start(mpv: &Mpv, active: &mut Option<JoinHandle<()>>, reply: Sender<Result<()>>) {
    if active.as_ref().is_some_and(|thread| !thread.is_finished()) {
        let _ = reply.send(Err(Error::AudioTest("a speaker test is already running".into())));
        return;
    }
    if let Some(thread) = active.take()
        && thread.join().is_err()
    {
        tracing::warn!("speaker test worker panicked");
    }
    let settings = match settings(mpv) {
        Ok(settings) => settings,
        Err(error) => {
            let _ = reply.send(Err(error));
            return;
        }
    };
    let finished = reply.clone();
    match std::thread::Builder::new().name("speaker-test".into()).spawn(move || {
        let _ = finished.send(play(&settings));
    }) {
        Ok(thread) => *active = Some(thread),
        Err(error) => {
            let _ = reply.send(Err(error.into()));
        }
    }
}

fn settings(mpv: &Mpv) -> Result<Settings> {
    ["ao", "audio-device", "audio-channels", "af", "volume-max", "volume", "mute"]
        .into_iter()
        .map(|name| Ok((name, mpv.get_property::<String>(&format!("options/{name}"))?)))
        .collect()
}

fn play(settings: &Settings) -> Result<()> {
    let mpv = Mpv::with_initializer(|init| {
        init.set_property("vo", "null")?;
        init.set_property("vid", "no")?;
        init.set_property("terminal", "no")?;
        init.set_property("msg-level", "all=no")?;
        init.set_property("stop-screensaver", "no")?;
        init.set_property("audio-client-name", "VLC speaker test")?;
        for (name, value) in settings {
            if !value.is_empty() {
                init.set_property(name, value.as_str())?;
            }
        }
        Ok(())
    })?;
    mpv.command("loadfile", &[SOURCE, "replace"])?;
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        match mpv.wait_event(0.1) {
            Some(Ok(Event::EndFile(_))) => return Ok(()),
            Some(Ok(Event::Shutdown)) => return Err(Error::AudioTest("the audio output stopped".into())),
            Some(Err(error)) => return Err(error.into()),
            _ => {}
        }
    }
    Err(Error::AudioTest("the audio output did not finish within five seconds".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AudioEffects, Player, PlayerConfig, PlayerEvent, StereoMode, audio_filters};

    #[test]
    fn the_tones_follow_the_selected_stereo_mode() {
        let player = Player::new(
            &PlayerConfig { audio_output: Some("null".into()), video_output: "null".into(), ..PlayerConfig::default() },
            |_| {},
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        for (mode, muted) in [
            (StereoMode::Stereo, false),
            (StereoMode::Reverse, false),
            (StereoMode::Mono, false),
            (StereoMode::Stereo, true),
        ] {
            let filters = audio_filters(&AudioEffects { stereo_mode: mode, ..AudioEffects::default() }, None);
            // Apply synchronously here to check the snapshot and rendered samples together.
            player.mpv.set_property("af", filters.as_str()).unwrap();
            player.mpv.set_property("mute", muted).unwrap();
            let mut output = settings(&player.mpv).unwrap();
            output.retain(|(name, _)| !["ao", "audio-device"].contains(name));
            let path = dir.path().join("tone.pcm");
            output.extend([
                ("ao", "pcm".into()),
                ("ao-pcm-file", path.to_str().unwrap().into()),
                ("ao-pcm-waveheader", "no".into()),
                ("audio-format", "s16".into()),
                ("audio-samplerate", "48000".into()),
            ]);
            play(&output).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            let frames: Vec<_> = bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|frame| {
                    [i16::from_le_bytes([frame[0], frame[1]]) as f64, i16::from_le_bytes([frame[2], frame[3]]) as f64]
                })
                .collect();
            assert!(frames.len() >= 60_000, "the whole stereo signal was written");
            if muted {
                assert!(frames.iter().all(|frame| *frame == [0.0, 0.0]), "mute stays silent");
                continue;
            }
            let energy = |start: usize, channel: usize| {
                frames[start..start + 4800].iter().map(|frame| frame[channel].powi(2)).sum::<f64>()
            };
            let (left, right) = (energy(4800, 0), energy(4800, 1));
            let (later_left, later_right) = (energy(48000, 0), energy(48000, 1));
            match mode {
                StereoMode::Stereo => assert!(left > 1e6 && right == 0.0 && later_left == 0.0 && later_right > 1e6),
                StereoMode::Reverse => assert!(right > 1e6 && left == 0.0 && later_right == 0.0 && later_left > 1e6),
                StereoMode::Mono => {
                    assert!(left > 1e6 && (left - right).abs() < 1.0 && (later_left - later_right).abs() < 1.0)
                }
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn an_unavailable_output_reports_failure() {
        crate::ensure_c_numeric_locale();
        assert!(play(&vec![("ao", "vlc2-missing-output".into())]).is_err());
    }

    #[test]
    fn testing_keeps_the_queue_pause_and_position_and_does_not_block_commands() {
        let (tx, rx) = std::sync::mpsc::channel();
        let player = Player::new(
            &PlayerConfig { audio_output: Some("null".into()), video_output: "null".into(), ..PlayerConfig::default() },
            move |event| {
                let _ = tx.send(event);
            },
        )
        .unwrap();
        let source = "av://lavfi:sine=duration=30";
        player.open(source);
        while !matches!(rx.recv_timeout(TIMEOUT).unwrap(), PlayerEvent::FileLoaded) {}
        player.set_paused(true);
        let first = player.test_stereo();
        let overlap = player.test_stereo();
        player.set_volume(42.0);
        while !matches!(rx.recv_timeout(TIMEOUT).unwrap(), PlayerEvent::Volume(v) if v == 42.0) {}
        assert!(overlap.recv_timeout(TIMEOUT).unwrap().is_err(), "overlapping tests are refused");
        first.recv_timeout(TIMEOUT).unwrap().unwrap();
        assert_eq!(player.mpv.get_property::<String>("path").unwrap(), source);
        assert!(player.mpv.get_property::<bool>("pause").unwrap());
        assert!(player.mpv.get_property::<f64>("time-pos").unwrap() < 1.0);
        assert_eq!(player.mpv.get_property::<i64>("playlist-count").unwrap(), 1);
    }
}
