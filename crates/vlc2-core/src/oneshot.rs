//! Private, short-lived mpv instances for work beside playback (thumbnails,
//! waveforms, probes, the speaker test). They log nothing and block the calling
//! thread, so call them from a worker.

use libmpv2::events::Event;
use libmpv2::{Mpv, MpvInitializer};

use crate::{Result, ensure_c_numeric_locale};

/// A silent mpv instance with the options `setup` sets.
pub(crate) fn private_mpv(setup: impl FnOnce(&MpvInitializer) -> libmpv2::Result<()>) -> Result<Mpv> {
    ensure_c_numeric_locale();
    Ok(Mpv::with_initializer(|init| {
        init.set_property("msg-level", "all=no")?;
        setup(&init)
    })?)
}

/// Opens `url` and waits until mpv has played it to its end, stopped or failed.
pub(crate) fn play_to_end(mpv: &Mpv, url: &str) -> Result<()> {
    mpv.command("loadfile", &[url, "replace"])?;
    loop {
        if let Some(Ok(Event::EndFile(_) | Event::Shutdown) | Err(_)) = mpv.wait_event(-1.0) {
            return Ok(());
        }
    }
}
