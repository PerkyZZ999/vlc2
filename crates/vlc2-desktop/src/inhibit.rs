//! Keeps the screen awake while a video plays and the computer from sleeping while anything
//! plays, through the desktop portal's Inhibit (D-067). mpv's own `stop-screensaver` needs a
//! window of mpv's, which the app's embedded video does not have.

use crossbeam_channel::{Receiver, Sender, unbounded};
use zbus::{Connection, OwnedObjectPath};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";

/// What to keep from happening; both off releases the inhibition.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Keep {
    /// The screen stays on (no blanking, no screensaver).
    pub awake: bool,
    /// The computer does not suspend.
    pub running: bool,
}

impl Keep {
    /// The portal's flags: 4 suspend, 8 idle.
    fn flags(self) -> u32 {
        (if self.running { 4 } else { 0 }) | (if self.awake { 8 } else { 0 })
    }
}

/// Asks the portal on its own thread, so a slow or missing portal never holds the player up.
pub struct Inhibitor {
    wanted: Sender<Keep>,
}

impl Inhibitor {
    /// Talks to the session bus, or to the bus at `address`.
    pub fn start(address: Option<String>) -> zbus::Result<Self> {
        let connection = zbus::block_on(async {
            match address {
                Some(address) => zbus::conn::Builder::address(address.as_str()).build().await,
                None => Connection::session().await,
            }
        })?;
        let (wanted, queue) = unbounded();
        std::thread::Builder::new()
            .name("inhibit".into())
            .spawn(move || serve(&connection, &queue))
            .map_err(|err| zbus::Error::Failure(err.to_string()))?;
        Ok(Inhibitor { wanted })
    }

    pub fn set(&self, keep: Keep) {
        let _ = self.wanted.send(keep);
    }
}

fn serve(connection: &Connection, queue: &Receiver<Keep>) {
    let mut current = Keep::default();
    let mut held: Option<OwnedObjectPath> = None;
    while let Ok(mut keep) = queue.recv() {
        // Only the latest wish counts.
        while let Ok(later) = queue.try_recv() {
            keep = later;
        }
        if keep == current {
            continue;
        }
        current = keep;
        if let Some(request) = held.take()
            && let Err(err) = zbus::block_on(release(connection, &request))
        {
            tracing::warn!("cannot end the inhibition: {err}");
        }
        if keep.flags() != 0 {
            match zbus::block_on(inhibit(connection, keep.flags())) {
                Ok(request) => held = Some(request),
                Err(err) => tracing::info!("no inhibition (desktop portal): {err}"),
            }
        }
    }
}

async fn inhibit(connection: &Connection, flags: u32) -> zbus::Result<OwnedObjectPath> {
    let options = std::collections::HashMap::from([("reason", zbus::Variant::from("Playing media"))]);
    let reply = connection
        .call_method(
            Some(PORTAL),
            PORTAL_PATH,
            Some("org.freedesktop.portal.Inhibit"),
            "Inhibit",
            &("", flags, options),
        )
        .await?;
    reply.body().deserialize::<OwnedObjectPath>()
}

async fn release(connection: &Connection, request: &OwnedObjectPath) -> zbus::Result<()> {
    connection
        .call_method(Some(PORTAL), request.as_str(), Some("org.freedesktop.portal.Request"), "Close", &())
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use zbus::interface;

    #[derive(Debug, PartialEq)]
    enum Call {
        Inhibit(u32),
        Close(String),
    }

    type Calls = Arc<Mutex<Vec<Call>>>;

    struct Portal {
        calls: Calls,
        next: u32,
    }

    #[interface(name = "org.freedesktop.portal.Inhibit")]
    impl Portal {
        async fn inhibit(
            &mut self,
            #[zbus(object_server)] server: &zbus::ObjectServer,
            _window: &str,
            flags: u32,
            _options: std::collections::HashMap<String, zbus::OwnedVariant>,
        ) -> OwnedObjectPath {
            self.next += 1;
            let path = format!("/org/freedesktop/portal/desktop/request/test/t{}", self.next);
            self.calls.lock().unwrap().push(Call::Inhibit(flags));
            server.at(path.as_str(), Request { calls: Arc::clone(&self.calls), path: path.clone() }).await.unwrap();
            OwnedObjectPath::try_from(path).unwrap()
        }
    }

    struct Request {
        calls: Calls,
        path: String,
    }

    #[interface(name = "org.freedesktop.portal.Request")]
    impl Request {
        fn close(&self) {
            self.calls.lock().unwrap().push(Call::Close(self.path.clone()));
        }
    }

    #[test]
    fn the_portal_is_asked_for_what_playback_needs_and_released() {
        let mut daemon = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut address = String::new();
        BufReader::new(daemon.stdout.take().unwrap()).read_line(&mut address).unwrap();
        let address = address.trim().to_owned();
        let calls = Calls::default();
        let _portal = zbus::block_on(
            zbus::conn::Builder::address(address.as_str())
                .name(PORTAL)
                .serve_at(PORTAL_PATH, Portal { calls: Arc::clone(&calls), next: 0 })
                .build(),
        )
        .unwrap();

        let inhibitor = Inhibitor::start(Some(address)).unwrap();
        let after = |keep: Keep, count: usize| {
            inhibitor.set(keep);
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            while calls.lock().unwrap().len() < count && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            std::thread::sleep(Duration::from_millis(100));
            assert_eq!(calls.lock().unwrap().len(), count, "{:?}", calls.lock().unwrap());
        };
        after(Keep { awake: true, running: true }, 1);
        after(Keep { awake: true, running: true }, 1);
        after(Keep { awake: false, running: true }, 3);
        after(Keep::default(), 4);
        let request = |n| format!("/org/freedesktop/portal/desktop/request/test/t{n}");
        assert_eq!(
            *calls.lock().unwrap(),
            [Call::Inhibit(12), Call::Close(request(1)), Call::Inhibit(4), Call::Close(request(2))]
        );
        let _ = daemon.kill();
        let _ = daemon.wait();
    }
}
