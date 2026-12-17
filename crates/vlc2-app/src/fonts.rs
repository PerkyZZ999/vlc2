//! Bundled fonts (Inter 3.19 and DM Mono for key names, both SIL OFL 1.1; see D-014).
//!
//! The files carry the family name "Vlc2 Inter" (`tools/rename-font.py`): Qt
//! picks fonts by family name, and an installed Inter 4 would otherwise replace
//! them. QML loads them from the cache directory they are unpacked to.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FONTS: &[(&str, &[u8])] = &[
    ("Inter-Regular.ttf", include_bytes!("../fonts/Inter-Regular.ttf")),
    ("Inter-Medium.ttf", include_bytes!("../fonts/Inter-Medium.ttf")),
    ("Inter-SemiBold.ttf", include_bytes!("../fonts/Inter-SemiBold.ttf")),
    ("Inter-Bold.ttf", include_bytes!("../fonts/Inter-Bold.ttf")),
    ("Inter-Light.ttf", include_bytes!("../fonts/Inter-Light.ttf")),
    ("DMMono-Regular.ttf", include_bytes!("../fonts/DMMono-Regular.ttf")),
];

/// Unpacks the fonts into the user's cache directory and returns that directory.
pub fn unpack() -> io::Result<PathBuf> {
    let dirs = crate::paths::dirs().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no home directory"))?;
    let dir = dirs.cache_dir().join("fonts");
    unpack_to(&dir)?;
    Ok(dir)
}

/// Writes every font that is missing from `dir` or differs from the embedded copy.
fn unpack_to(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, bytes) in FONTS {
        let path = dir.join(name);
        let same_size = fs::metadata(&path).is_ok_and(|meta| meta.len() == bytes.len() as u64);
        if !same_size || fs::read(&path).ok().as_deref() != Some(*bytes) {
            fs::write(path, bytes)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_and_repairs_fonts() {
        let dir = tempfile::tempdir().unwrap();
        let fonts = dir.path().join("fonts");
        unpack_to(&fonts).unwrap();
        for (name, bytes) in FONTS {
            assert_eq!(fs::read(fonts.join(name)).unwrap(), *bytes);
        }

        let regular = fonts.join("Inter-Regular.ttf");
        fs::write(&regular, b"truncated").unwrap();
        unpack_to(&fonts).unwrap();
        assert_eq!(fs::read(regular).unwrap(), FONTS[0].1);
    }
}
