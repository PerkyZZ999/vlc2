# Draft issue: SIGSEGV in iHD vaSyncSurface from mpv_render_context_render on rapid file switches

Ready to file on mpv's tracker (cross-post to intel/media-driver if mpv points there). Not filed yet: The maintainer files it, or tells the agent to.

## Summary
An application using the libmpv render API (OpenGL, `MPV_RENDER_PARAM_WL_DISPLAY`, `hwdec=auto-safe` → `vaapi`) crashes with SIGSEGV inside `iHD_drv_video.so` when files are replaced with `loadfile <file> replace` every ~1.5 s while the previous file is still decoding. The crash comes in 30–140 switches. It does not happen when each file has ended before the next is loaded (190 switches), nor with `hwdec=vaapi-copy` (380 switches). Plain mpv (`--vo=gpu --gpu-api=opengl`, and `gpu-next`) with the same files and driver survived 300 rapid loads.

## Environment
- mpv / libmpv 0.41.0 (CachyOS 1:0.41.0-6.1), FFmpeg as packaged
- intel-media-driver 26.3.5, libva 2.24.1, mesa 26.2.4
- GPU: Intel Arc B580 (Battlemage G21)
- Qt 6.12 Quick, render thread = QSGRenderThread, rendering into a QOpenGLFramebufferObject; Wayland (KWin)
- Render context created with `MPV_RENDER_PARAM_API_TYPE=opengl`, `MPV_RENDER_PARAM_OPENGL_INIT_PARAMS`, `MPV_RENDER_PARAM_WL_DISPLAY`; no advanced control; `mpv_render_context_render` called after the update callback

## Stack (no debug symbols published for these packages)
```
#0  ?? () from /usr/lib/dri/iHD_drv_video.so
#1  ?? () from /usr/lib/dri/iHD_drv_video.so
#2  ?? () from /usr/lib/dri/iHD_drv_video.so
#3  vaSyncSurface () from /usr/lib/libva.so.2
#4-#7 ?? () from /usr/lib/libmpv.so.2
#8  mpv_render_context_render () from /usr/lib/libmpv.so.2
#9  MpvRenderer::render() (application, QQuickFramebufferObject::Renderer)
```

## Reproduce
Clips: 3 s, 320×240, H.264/AAC, HEVC/Opus, VP9/Vorbis, AV1, MPEG-2, HEVC 10-bit (generated with ffmpeg `testsrc2`). One libmpv client renders through the render API on its own thread; every 1.5 s the next clip is loaded with `loadfile ... replace`. The application's harness is `tests/soak/run.sh` in VLC v2.

## What was ruled out
- Calling `mpv_render_context_render` only when `mpv_render_context_update` returns `MPV_RENDER_UPDATE_FRAME` (or the target FBO is new): still crashes (30 switches).
- Memory, thread and fd growth: none (RSS flat over 380 switches).
