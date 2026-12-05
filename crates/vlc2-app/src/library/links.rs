//! Subtitle and audio tracks downloaded from an http(s) link into the cache.

use std::path::Path;

use vlc2_library::Attachment;

/// A finished download, on its way to the Qt thread.
pub(super) struct LinkDownload {
    pub(super) request: u64,
    pub(super) target: String,
    pub(super) videos: Vec<String>,
    pub(super) kind: Attachment,
    pub(super) file: Result<String, String>,
}

/// The file name an http(s) link would be saved as, or why it is not a file of `kind`.
fn link_file_name(url: &str, kind: Attachment) -> Result<String, String> {
    let Some((scheme, _)) = url.split_once("://") else {
        return Err("Enter an http or https link.".into());
    };
    if (scheme != "http" && scheme != "https") || url.chars().any(char::is_control) {
        return Err("Enter an http or https link.".into());
    }
    let bare = url.split(['?', '#']).next().unwrap_or(url);
    let name = bare.rsplit('/').next().filter(|name| !name.is_empty()).unwrap_or("");
    let name = crate::paths::local_path(&format!("file://{name}"));
    if name.contains(['/', '\\']) || name.chars().any(char::is_control) || !kind.accepts(Path::new(&name)) {
        return Err(if kind == Attachment::Subtitle {
            "That link is not a subtitle file.".into()
        } else {
            "That link is not an audio file.".into()
        });
    }
    Ok(name)
}

/// Downloads `url` into the cache and returns the saved path.
pub(super) fn cache_link(url: &str, kind: Attachment) -> Result<String, String> {
    let dirs = crate::paths::dirs().ok_or("No cache folder.")?;
    let dir = dirs.cache_dir().join(if kind == Attachment::Subtitle { "subtitles" } else { "audio" });
    cache_link_into(url, kind, &dir)
}

fn cache_link_into(url: &str, kind: Attachment, dir: &Path) -> Result<String, String> {
    let name = link_file_name(url, kind)?;
    let dir = dir.join(format!("{:016x}", crate::paths::fnv1a(url.as_bytes())));
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let dest = dir.join(name);
    static NEXT_PART: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = NEXT_PART.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let part = dir.join(format!(".download-{}-{serial}.part", std::process::id()));
    let output = std::process::Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--max-time",
            "30",
            "--max-filesize",
            "20000000",
            "--output",
        ])
        .arg(&part)
        .arg(url)
        .output()
        .map_err(|_| "Could not run curl.".to_string())?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&part);
        let err = String::from_utf8_lossy(&output.stderr);
        let err = err.trim();
        return Err(if err.is_empty() { "Could not download that link.".into() } else { err.to_owned() });
    }
    if part.metadata().map(|meta| meta.len() == 0).unwrap_or(true) {
        let _ = std::fs::remove_file(&part);
        return Err("The download was empty.".into());
    }
    if let Err(error) = std::fs::rename(&part, &dest) {
        let _ = std::fs::remove_file(&part);
        return Err(error.to_string());
    }
    Ok(dest.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::file_name;

    #[test]
    fn a_subtitle_link_must_be_http_and_a_subtitle_name() {
        assert!(link_file_name("file:///etc/passwd", Attachment::Subtitle).is_err());
        assert!(link_file_name("https://example.com/movie.mp4", Attachment::Subtitle).is_err());
        assert!(link_file_name("https://example.com/no-name", Attachment::Subtitle).is_err());
        assert_eq!(
            link_file_name("https://cdn.example/Show.en.srt?dl=1", Attachment::Subtitle).unwrap(),
            "Show.en.srt"
        );
        assert!(link_file_name("https://cdn.example/track.m4a", Attachment::Audio).is_ok());
        assert_eq!(
            link_file_name("https://cdn.example/Show%20One.en.srt?dl=1#part", Attachment::Subtitle).unwrap(),
            "Show One.en.srt"
        );
        assert!(link_file_name("https://cdn.example/a%2Fmovie.srt", Attachment::Subtitle).is_err());
        assert!(link_file_name("https://cdn.example/a%00.srt", Attachment::Subtitle).is_err());
    }

    #[test]
    fn a_subtitle_link_is_saved_in_the_cache() {
        let body = b"1\n00:00:00,000 --> 00:00:01,000\nHi\n";
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            for status in ["200 OK", "500 Internal Server Error"] {
                let (mut sock, _) = listener.accept().unwrap();
                std::io::Read::read(&mut sock, &mut [0; 2048]).unwrap();
                let head = format!("HTTP/1.0 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                std::io::Write::write_all(&mut sock, head.as_bytes()).unwrap();
                std::io::Write::write_all(&mut sock, body).unwrap();
            }
        });
        let dir = tempfile::tempdir().unwrap();
        let url = format!("http://127.0.0.1:{port}/Episode.srt");
        let saved = cache_link_into(&url, Attachment::Subtitle, dir.path()).unwrap();
        assert_eq!(file_name(&saved), "Episode.srt", "matching needs the original file name");
        assert_eq!(std::fs::read(&saved).unwrap(), body);
        assert!(cache_link_into(&url, Attachment::Subtitle, dir.path()).is_err());
        assert_eq!(std::fs::read(&saved).unwrap(), body, "failed retry preserves the existing download");
        assert_eq!(
            std::fs::read_dir(Path::new(&saved).parent().unwrap()).unwrap().count(),
            1,
            "no partial files remain"
        );
        server.join().unwrap();
    }
}
