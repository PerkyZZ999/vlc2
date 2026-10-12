# Spike: Qt Bridge + MpvVideoItem + libmpv (disposable)

This is throwaway feasibility code (see docs/project/VALIDATION.md, 2026-10-12). Don't evolve it into production.

Build and run on CachyOS (needs Qt ≥ 6.10, mpv, a Rust toolchain and a C++ compiler):

```bash
sudo pacman -S --needed qt6-base qt6-declarative mpv
cd spikes/qtbridge-mpv
cargo run -- /path/to/video.mkv
```

Debug env vars: `VLC2_AO`, `VLC2_HWDEC`, `VLC2_MSG`, `VLC2_FBO`, `VLC2_PROBE`.
