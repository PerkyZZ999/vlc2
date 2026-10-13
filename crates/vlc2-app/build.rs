//! Packs `qml/` into a binary Qt resource (`vlc2_ui.rcc`) that `main.rs`
//! embeds and registers under `qrc:/qt/qml`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let qml_root = Path::new("qml");
    let mut files = Vec::new();
    collect(qml_root, &mut files);
    files.sort();

    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let qrc = out.join("vlc2_ui.qrc");
    let mut xml = String::from("<RCC>\n  <qresource prefix=\"/qt/qml\">\n");
    for file in &files {
        let alias = file.strip_prefix(qml_root).unwrap().display().to_string();
        let abs = std::fs::canonicalize(file).unwrap();
        xml += &format!("    <file alias=\"{alias}\">{}</file>\n", abs.display());
    }
    xml += "  </qresource>\n</RCC>\n";
    std::fs::write(&qrc, xml).unwrap();

    let status = Command::new(rcc())
        .args(["--binary", "--no-zstd", "-o"])
        .arg(out.join("vlc2_ui.rcc"))
        .arg(&qrc)
        .status()
        .expect("failed to run rcc");
    assert!(status.success(), "rcc failed");
    println!("cargo::rerun-if-changed=qml");
    println!("cargo::rerun-if-env-changed=QMAKE");
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}

/// `rcc` lives in Qt's libexec dir, which qmake reports.
fn rcc() -> PathBuf {
    let qmake = std::env::var("QMAKE").unwrap_or_else(|_| "qmake6".into());
    let out = Command::new(&qmake)
        .args(["-query", "QT_HOST_LIBEXECS"])
        .output()
        .expect("qmake not found: set QMAKE or put qmake6 on PATH");
    PathBuf::from(String::from_utf8(out.stdout).unwrap().trim()).join("rcc")
}
