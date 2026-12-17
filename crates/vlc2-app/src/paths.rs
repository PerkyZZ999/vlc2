//! File URLs from QML (`file:///a%20b`) as local paths and back, the app's own
//! folders, and stable cache keys for files.

use std::path::Path;
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

/// The app's folders (`~/.cache/vlc2`, `~/.local/share/vlc2`, …); `None` without a home directory.
pub fn dirs() -> Option<&'static directories::ProjectDirs> {
    static DIRS: OnceLock<Option<directories::ProjectDirs>> = OnceLock::new();
    DIRS.get_or_init(|| directories::ProjectDirs::from("org", "vlc2", "vlc2")).as_ref()
}

/// The `file://` URL of a local path, for QML `Image` sources and the like.
pub fn file_url(path: impl AsRef<Path>) -> String {
    format!("file://{}", path.as_ref().display())
}

/// 64-bit FNV-1a: a stable hash for cache file names (std's hasher may change between releases).
pub fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Cache key of the local file `media` and `tag`: from its path, size and modification time,
/// so a changed file gets a new key. `None` if the file cannot be read.
pub fn file_key(media: &Path, tag: &str) -> Option<u64> {
    let meta = std::fs::metadata(media).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(fnv1a(format!("{}\0{}\0{modified}{tag}", media.display(), meta.len()).as_bytes()))
}

/// `url` without its `file://` scheme and with `%XX` escapes decoded; other
/// paths and URLs (`https://…`) come back unchanged.
pub fn local_path(url: &str) -> String {
    let Some(path) = url.strip_prefix("file://") else {
        return url.to_owned();
    };
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| path.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                i += 3;
            }
            None => {
                decoded.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_the_reference_vectors() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn file_urls_become_paths() {
        assert_eq!(local_path("file:///home/me/My%20Videos/caf%C3%A9.mkv"), "/home/me/My Videos/café.mkv");
        assert_eq!(local_path("file:///home/me/100%"), "/home/me/100%");
        assert_eq!(local_path("file:///a/%zz"), "/a/%zz");
        assert_eq!(local_path("/plain/My%20path"), "/plain/My%20path");
        assert_eq!(local_path("https://example.com/a%20b"), "https://example.com/a%20b");
    }
}
