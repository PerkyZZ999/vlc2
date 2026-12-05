//! Helpers shared by the tests of the crate.

use crossbeam_channel::unbounded;
use std::time::{Duration, Instant};

use crate::{Player, PlayerConfig, PlayerEvent};

pub(crate) fn headless() -> PlayerConfig {
    PlayerConfig {
        hwdec: "no".into(),
        audio_output: Some("null".into()),
        video_output: "null".into(),
        log_level: "all=no".into(),
        ipc_server: None,
    }
}

/// A headless player and the receiver of its events.
pub(crate) fn started() -> (Player, crossbeam_channel::Receiver<PlayerEvent>) {
    let (tx, rx) = unbounded();
    let player = Player::new(&headless(), move |ev| {
        let _ = tx.send(ev);
    })
    .unwrap();
    (player, rx)
}

pub(crate) fn wait_for(rx: &crossbeam_channel::Receiver<PlayerEvent>, pred: impl Fn(&PlayerEvent) -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(ev) if pred(&ev) => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    false
}

/// A fake libavfilter with only these filters, plus `pan`.
pub(crate) fn only(filters: &'static [&'static str]) -> impl Fn(&str) -> bool {
    move |name| name == "pan" || filters.contains(&name)
}
