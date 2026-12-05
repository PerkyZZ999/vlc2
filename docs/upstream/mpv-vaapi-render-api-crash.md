# Draft issue: SIGSEGV in iHD vaSyncSurface from mpv_render_context_render on rapid file switches

Status: ready to file on the mpv issue tracker, but not filed. The maintainer files the issue, or tells the agent to file it. If the mpv developers point to intel/media-driver, cross-post the issue there.

## Summary
An application that uses the libmpv render API crashes with SIGSEGV inside `iHD_drv_video.so`. The application uses OpenGL, `MPV_RENDER_PARAM_WL_DISPLAY` and `hwdec=auto-safe`, which selects `vaapi`. The crash occurs when the application replaces files with `loadfile <file> replace` every ~1.5 s while the previous file is still decoding. The crash comes in 30 to 140 switches.

The crash does not occur in these cases:

- Each file ends before the next file loads (190 switches).
- `hwdec=vaapi-copy` (380 switches).
- Plain mpv (`--vo=gpu --gpu-api=opengl`, and `gpu-next`) with the same files and driver (300 rapid loads).

## Environment
- mpv / libmpv 0.41.0 (CachyOS 1:0.41.0-6.1), FFmpeg as packaged
- intel-media-driver 26.3.5, libva 2.24.1, mesa 26.2.4
- GPU: Intel Arc B580 (Battlemage G21)
- Qt 6.12 Quick, render thread = QSGRenderThread, rendering into a QOpenGLFramebufferObject; Wayland (KWin)
- Render context: created with `MPV_RENDER_PARAM_API_TYPE=opengl`, `MPV_RENDER_PARAM_OPENGL_INIT_PARAMS`, `MPV_RENDER_PARAM_WL_DISPLAY`, without advanced control
- Render call: the application calls `mpv_render_context_render` after the update callback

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
Clips: 3 s, 320×240, H.264/AAC, HEVC/Opus, VP9/Vorbis, AV1, MPEG-2, HEVC 10-bit, generated with ffmpeg `testsrc2`.

1. Start 1 libmpv client that renders through the render API on its own thread.
2. Every 1.5 s, load the next clip with `loadfile ... replace`.

Result: SIGSEGV within 30 to 140 switches. The harness of the application is `tests/soak/run.sh` in VLC v2.

## What was ruled out
- Render only on new frames: the application calls `mpv_render_context_render` only when `mpv_render_context_update` returns `MPV_RENDER_UPDATE_FRAME`, or when the target FBO is new. Result: still crashes (30 switches).
- Memory, thread and fd growth: none (RSS flat over 380 switches).
