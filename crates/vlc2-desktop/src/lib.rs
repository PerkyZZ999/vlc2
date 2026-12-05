//! The app's place on the desktop over D-Bus, without Qt: MPRIS2 for media keys and the
//! desktop's media controls, and keeping the screen awake and the computer from sleeping.

pub mod inhibit;
pub mod mpris;

/// A connection builder for the session bus, or for the bus at `address`.
fn bus(address: Option<&str>) -> zbus::conn::Builder<'static> {
    match address {
        Some(address) => zbus::conn::Builder::address(address),
        None => zbus::conn::Builder::session(),
    }
}

/// Runs `work` on a thread named `name`.
fn spawn(name: &str, work: impl FnOnce() + Send + 'static) -> zbus::Result<()> {
    std::thread::Builder::new()
        .name(name.into())
        .spawn(work)
        .map(drop)
        .map_err(|err| zbus::Error::Failure(err.to_string()))
}

#[cfg(test)]
mod test_bus {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    /// A private session bus for one test, stopped when dropped.
    pub(crate) struct Bus(Child, pub(crate) String);

    impl Bus {
        pub(crate) fn start() -> Bus {
            let mut daemon = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("dbus-daemon");
            let mut address = String::new();
            BufReader::new(daemon.stdout.take().unwrap()).read_line(&mut address).unwrap();
            Bus(daemon, address.trim().to_owned())
        }
    }

    impl Drop for Bus {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
