//! Whether a PipeWire server answers. Without one, mpv 0.41's PipeWire output sometimes
//! never returns from its probe (about one open in six), and the whole player waits on it (D-060).

use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

/// The socket libpipewire connects to, from the variables it reads itself.
fn socket(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let remote = var("PIPEWIRE_REMOTE").filter(|remote| !remote.is_empty()).unwrap_or_else(|| "pipewire-0".to_owned());
    if remote.starts_with('/') {
        return Some(remote.into());
    }
    let dir = var("PIPEWIRE_RUNTIME_DIR").or_else(|| var("XDG_RUNTIME_DIR")).filter(|dir| !dir.is_empty())?;
    Some(Path::new(&dir).join(remote))
}

fn answers(socket: &Path) -> bool {
    UnixStream::connect(socket).is_ok()
}

pub(crate) fn running() -> bool {
    socket(|name| std::env::var(name).ok()).is_some_and(|path| answers(&path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        |name| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
    }

    #[test]
    fn the_socket_is_found_where_libpipewire_looks() {
        assert_eq!(socket(vars(&[("XDG_RUNTIME_DIR", "/run/user/1000")])), Some("/run/user/1000/pipewire-0".into()));
        assert_eq!(
            socket(vars(&[("XDG_RUNTIME_DIR", "/run/user/1000"), ("PIPEWIRE_RUNTIME_DIR", "/run/pw")])),
            Some("/run/pw/pipewire-0".into())
        );
        assert_eq!(
            socket(vars(&[("XDG_RUNTIME_DIR", "/run/user/1000"), ("PIPEWIRE_REMOTE", "pipewire-1")])),
            Some("/run/user/1000/pipewire-1".into())
        );
        assert_eq!(socket(vars(&[("PIPEWIRE_REMOTE", "/tmp/pw.sock")])), Some("/tmp/pw.sock".into()));
        assert_eq!(socket(vars(&[])), None);
    }

    #[test]
    fn only_a_listening_socket_answers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pipewire-0");
        assert!(!answers(&path));
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        assert!(answers(&path));
        drop(listener);
        assert!(!answers(&path), "a socket file left behind by a stopped server");
    }
}
