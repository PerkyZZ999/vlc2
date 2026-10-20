//! "Only allow one VLC window" (Library settings): a second launch hands its files to the
//! window already open, over a Unix socket in the runtime directory, and exits.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use vlc2_settings::Value;

const KEY: &str = "library/opening-files/only-allow-one-vlc-window";

/// Bound by the first window at start; `AppContext.listen` takes it.
static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

/// With the setting on, hands `media` to a running window and returns true (the caller exits);
/// otherwise becomes the window that receives later launches.
pub fn start(values: &BTreeMap<String, Value>, media: &[String]) -> bool {
    if !matches!(values.get(KEY), Some(Value::Bool(true))) {
        return false;
    }
    let Some(path) = socket_path() else {
        return false;
    };
    let media: Vec<String> = media.iter().map(|item| absolute(item)).collect();
    if hand_over(&path, &media) {
        return true;
    }
    match bind(&path) {
        Ok(listener) => *LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(listener),
        Err(error) => tracing::warn!("cannot listen on {}: {error}", path.display()),
    }
    false
}

/// The listener `start` bound, once.
pub fn take_listener() -> Option<UnixListener> {
    LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
}

/// One socket per settings file, so separate configurations (tests) keep separate windows.
fn socket_path() -> Option<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")?;
    let settings = vlc2_settings::Settings::default_path()?;
    let hash = settings
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3));
    Some(Path::new(&runtime).join(format!("vlc2-{hash:016x}.sock")))
}

/// A URL as it is; a file path made absolute, since the receiver runs elsewhere.
fn absolute(item: &str) -> String {
    if item.contains("://") {
        return item.to_owned();
    }
    let path = std::path::absolute(item).unwrap_or_else(|_| PathBuf::from(item));
    path.display().to_string()
}

/// Sends one item per line; false when no window listens there.
fn hand_over(path: &Path, media: &[String]) -> bool {
    let Ok(mut stream) = UnixStream::connect(path) else {
        return false;
    };
    let text: String = media.iter().filter(|item| !item.contains('\n')).map(|item| format!("{item}\n")).collect();
    stream.write_all(text.as_bytes()).is_ok()
}

/// Binds `path`, replacing a socket file left by a window that is gone.
fn bind(path: &Path) -> std::io::Result<UnixListener> {
    let _ = std::fs::remove_file(path);
    UnixListener::bind(path)
}

/// The items of one handed-over launch.
pub fn read(stream: UnixStream) -> Vec<String> {
    BufReader::new(stream).lines().map_while(Result::ok).filter(|line| !line.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_launch_hands_its_files_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vlc2.sock");
        assert!(!hand_over(&path, &["/a.mkv".into()]), "no window yet");
        std::fs::write(&path, "").unwrap();
        let listener = bind(&path).expect("a stale socket file is replaced");
        let sender = std::thread::spawn({
            let path = path.clone();
            move || hand_over(&path, &["/films/a b.mkv".into(), "https://x.example/live".into()])
        });
        let (stream, _) = listener.accept().unwrap();
        assert!(sender.join().unwrap());
        assert_eq!(read(stream), ["/films/a b.mkv", "https://x.example/live"]);
    }

    #[test]
    fn paths_become_absolute_and_urls_stay() {
        assert_eq!(absolute("https://x.example/a.mkv"), "https://x.example/a.mkv");
        assert_eq!(absolute("/m/a.mkv"), "/m/a.mkv");
        assert_eq!(absolute("a.mkv"), std::env::current_dir().unwrap().join("a.mkv").display().to_string());
    }

    #[test]
    fn off_by_default() {
        assert!(!start(&BTreeMap::new(), &[]));
        assert!(take_listener().is_none());
    }
}
