//! "Only allow one VLC window" (Library settings): a second launch hands its files to the
//! window already open, over a Unix socket in the runtime directory, and exits.
//! "Apply to files opened from the file manager" does the same for launches from the desktop
//! entry (`--from-file-manager`) only, as VLC 3's one-instance-from-file-manager option (D-044).

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use vlc2_settings::Value;

const KEY: &str = "library/opening-files/only-allow-one-vlc-window";
const FILE_MANAGER_KEY: &str = "library/opening-files/apply-to-files-opened-from-the-file-manager";

fn on(values: &BTreeMap<String, Value>, key: &str) -> bool {
    matches!(values.get(key), Some(Value::Bool(true)))
}

/// Whether this launch hands its files to a running window.
fn hands_over(values: &BTreeMap<String, Value>, from_file_manager: bool) -> bool {
    on(values, KEY) || (from_file_manager && on(values, FILE_MANAGER_KEY))
}

/// Whether a window that keeps running listens for later launches.
fn listens(values: &BTreeMap<String, Value>) -> bool {
    on(values, KEY) || on(values, FILE_MANAGER_KEY)
}

/// Bound by the first window at start; `AppContext.listen` takes it.
static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

/// With the settings on, hands `media` to a running window and returns true (the caller exits);
/// otherwise becomes the window that receives later launches.
pub fn start(values: &BTreeMap<String, Value>, media: &[String], from_file_manager: bool) -> bool {
    if !listens(values) {
        return false;
    }
    let Some(path) = socket_path() else {
        return false;
    };
    let media: Vec<String> = media.iter().map(|item| absolute(item)).collect();
    if hands_over(values, from_file_manager) && hand_over(&path, &media) {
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

    fn values(one_window: bool, file_manager: bool) -> BTreeMap<String, Value> {
        BTreeMap::from([
            (KEY.to_owned(), Value::Bool(one_window)),
            (FILE_MANAGER_KEY.to_owned(), Value::Bool(file_manager)),
        ])
    }

    #[test]
    fn file_manager_launches_go_to_the_open_window_with_their_setting_alone() {
        assert!(hands_over(&values(false, true), true));
        assert!(!hands_over(&values(false, true), false), "other launches open their own window");
        assert!(listens(&values(false, true)), "the first window waits for file-manager launches");
    }

    #[test]
    fn one_window_hands_every_launch_over() {
        assert!(hands_over(&values(true, false), false));
        assert!(hands_over(&values(true, false), true));
        assert!(!hands_over(&values(false, false), true));
        assert!(!listens(&values(false, false)));
    }

    #[test]
    fn the_desktop_entry_marks_its_launches() {
        let entry = include_str!("../../../packaging/vlc2.desktop");
        assert!(entry.lines().any(|line| line == "Exec=vlc2 --from-file-manager %F"));
    }

    #[test]
    fn off_by_default() {
        assert!(!start(&BTreeMap::new(), &[], true));
        assert!(take_listener().is_none());
    }
}
