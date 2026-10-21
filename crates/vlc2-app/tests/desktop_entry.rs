//! The desktop entry in `packaging/` launches the app the way the command line expects.

const ENTRY: &str = include_str!("../../../packaging/vlc2.desktop");

fn value(key: &str) -> Option<&'static str> {
    ENTRY.lines().find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
}

#[test]
fn opens_the_chosen_files_as_local_paths() {
    assert_eq!(value("Exec"), Some("vlc2 --from-file-manager %F"));
    assert_eq!(value("StartupWMClass"), Some("vlc2"));
}

#[test]
fn offers_itself_for_video_and_audio() {
    let types: Vec<&str> = value("MimeType").unwrap_or_default().split(';').filter(|kind| !kind.is_empty()).collect();
    assert!(types.iter().any(|kind| kind.starts_with("video/")));
    assert!(types.iter().any(|kind| kind.starts_with("audio/")));
}
