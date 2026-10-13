use qt_build_utils::{MocArguments, QtBuild};

fn main() {
    let modules = ["Core", "Gui", "Qml", "Quick", "OpenGL"].map(String::from).to_vec();
    let mut qt = QtBuild::new(modules).expect("Qt not found: set QMAKE or put qmake6 on PATH");
    let moc = qt.moc().compile("cpp/mpvvideoitem.h", MocArguments::default());

    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").file("cpp/mpvvideoitem.cpp").file(&moc.cpp).include("cpp");
    for path in qt.include_paths() {
        build.include(path);
    }
    for path in qt.framework_paths() {
        build.flag(format!("-F{}", path.display()));
    }
    for path in mpv_include_paths() {
        build.include(path);
    }
    qt.cargo_link_libraries(&mut build);
    build.compile("vlc2_video");

    println!("cargo::rustc-link-lib=mpv");
    println!("cargo::rerun-if-changed=cpp");
}

fn mpv_include_paths() -> Vec<String> {
    let Ok(out) = std::process::Command::new("pkg-config").args(["--cflags-only-I", "mpv"]).output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .map(|flag| flag.trim_start_matches("-I").to_owned())
        .collect()
}
