use qt_build_utils::{MocArguments, QtBuild};

fn main() {
    let modules = ["Core", "Gui", "Qml", "Quick", "OpenGL"].map(String::from).to_vec();
    let mut qt = QtBuild::new(modules).expect("Qt installation not found (set QMAKE or put qmake6 on PATH)");
    let moc = qt.moc().compile("cpp/mpvvideoitem.h", MocArguments::default());

    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").file("cpp/mpvvideoitem.cpp").file(&moc.cpp).include("cpp");
    for p in qt.include_paths() { build.include(p); }
    for p in qt.framework_paths() { build.flag(format!("-F{}", p.display())); }
    if let Ok(lib) = pkg_mpv() { for p in lib { build.include(p); } }
    qt.cargo_link_libraries(&mut build);
    build.compile("vlc2_video");

    println!("cargo::rustc-link-lib=mpv");
    println!("cargo::rerun-if-changed=cpp");
}

fn pkg_mpv() -> Result<Vec<String>, ()> {
    let out = std::process::Command::new("pkg-config").args(["--cflags-only-I", "mpv"]).output().map_err(|_| ())?;
    if !out.status.success() { return Err(()); }
    Ok(String::from_utf8_lossy(&out.stdout).split_whitespace().map(|s| s.trim_start_matches("-I").to_string()).collect())
}
