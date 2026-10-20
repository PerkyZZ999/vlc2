//! File URLs from QML (`file:///a%20b`) as local paths.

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
    fn file_urls_become_paths() {
        assert_eq!(local_path("file:///home/me/My%20Videos/caf%C3%A9.mkv"), "/home/me/My Videos/café.mkv");
        assert_eq!(local_path("file:///home/me/100%"), "/home/me/100%");
        assert_eq!(local_path("file:///a/%zz"), "/a/%zz");
        assert_eq!(local_path("/plain/My%20path"), "/plain/My%20path");
        assert_eq!(local_path("https://example.com/a%20b"), "https://example.com/a%20b");
    }
}
