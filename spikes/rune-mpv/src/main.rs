//! Phase 0 spike of D-072 (docs/project/RUNE_EVALUATION.md). Disposable.
//!
//! libmpv draws with OpenGL (EGL on GBM, no window) into linear ARGB8888 dmabufs, and RUNE
//! imports them through Vulkan into one `NativeSurface`, shown in the player or a mini-player.
//!
//! - `VLC2_SPIKE_MEDIA=<file>` plays a file (nothing plays without it, so `--snap` stays still).
//! - `VLC2_MPV_IPC=<socket>`, `VLC2_HWDEC` (default `auto-safe`), `VLC2_MSG`, `VLC2_AO` as in vlc2.
//! - `VLC2_SPIKE_SWAP=<seconds>` swaps player and mini-player on a timer; `M` swaps by hand.
//! - `--scene toggle-on` draws Figma's Toggle (536:1013) for `tools/visual-diff`.

use std::ffi::{CStr, CString, c_char, c_void};
use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use gbm::{AsRaw, BufferObjectFlags, Device, Format};
use glow::HasContext;
use khronos_egl as egl;
use libmpv2_sys as mpv;
use rune::native_surface::linux::{DRM_FORMAT_ARGB8888, DRM_FORMAT_MOD_LINEAR, Dmabuf, DmabufBuffer, DmabufPlane};
use rune::{AppSpec, Color, Cx, El, Key, KeyEvent, NativeSurface, SurfaceFit, TextStyle, Tx, Waker, el, text};

type Res<T> = Result<T, String>;

// EGL_KHR_platform_gbm and EGL_EXT_image_dma_buf_import(_modifiers).
const PLATFORM_GBM: egl::Enum = 0x31D7;
const LINUX_DMA_BUF: egl::Enum = 0x3270;
const LINUX_DRM_FOURCC: usize = 0x3271;
const PLANE0_FD: usize = 0x3272;
const PLANE0_OFFSET: usize = 0x3273;
const PLANE0_PITCH: usize = 0x3274;
const PLANE0_MODIFIER_LO: usize = 0x3443;
const PLANE0_MODIFIER_HI: usize = 0x3444;
const DRM_FORMAT_MOD_INVALID: u64 = 0x00ff_ffff_ffff_ffff;
const SLOTS: usize = 4;

struct Spike {
    surface: NativeSurface,
    mini: bool,
    swap: Option<f64>,
    toggle: bool,
}

fn init() -> Spike {
    let swap = std::env::var("VLC2_SPIKE_SWAP").ok().and_then(|v| v.parse().ok()).filter(|v: &f64| *v > 0.0);
    Spike { surface: NativeSurface::new(), mini: false, swap, toggle: false }
}

fn setup(s: &mut Spike, wake: Waker) {
    s.surface.set_waker(wake);
    let Ok(media) = std::env::var("VLC2_SPIKE_MEDIA") else { return };
    if rune::is_headless() {
        return;
    }
    let surface = s.surface.clone();
    std::thread::Builder::new()
        .name("mpv-render".into())
        .spawn(move || {
            if let Err(e) = produce(&surface, &media) {
                eprintln!("rune-mpv: {e}");
                std::process::exit(1);
            }
        })
        .expect("spawn the render thread");
}

fn poll(s: &mut Spike, t: f64, tx: &mut Tx) -> bool {
    let Some(period) = s.swap else { return false };
    tx.wake_after(Duration::from_secs_f64(period - t % period));
    let mini = (t / period) as u64 % 2 == 1;
    std::mem::replace(&mut s.mini, mini) != mini
}

fn on_key(s: &mut Spike, ev: &KeyEvent, _: &mut Tx) -> bool {
    let swap = matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("m"));
    s.mini ^= swap;
    swap
}

fn hex(s: &str) -> Color {
    rune::color::hex(s).expect("a #rrggbb colour")
}

fn view(s: &Spike, cx: &mut Cx<Spike>) -> El {
    if s.toggle {
        return el().w_full().h_full().fill(hex("#292929")).child(toggle_on());
    }
    let [w, h] = cx.layout_size("spike/root").unwrap_or([1280.0, 720.0]);
    let video = el().key("spike/video").fill(Color::BLACK).native_surface(&s.surface, SurfaceFit::Fit);
    let video = if s.mini {
        video.absolute(w - 400.0 - 336.0, h - 196.0).w(320.0).h(180.0).radius(8.0)
    } else {
        video.absolute(0.0, 0.0).w(w).h(h)
    };
    // The player's right panel (Figma's Queue panel width), blurring the video under it.
    let panel = el()
        .key("spike/panel")
        .absolute(w - 400.0, 0.0)
        .w(400.0)
        .h(h)
        .fill(hex("#0F0F0F").alpha(0.6))
        .backdrop_blur(30.0)
        .padding(24.0)
        .child(text("Queue").font(TextStyle::new(20.0, 500.0)).color(hex("#D9D9D9")))
        .child(
            el().key("spike/swap")
                .mt(16.0)
                .w(160.0)
                .h(36.0)
                .radius(6.0)
                .fill(hex("#090909"))
                .center()
                .label("Swap player")
                .focusable(true)
                .on_press(|s: &mut Spike| s.mini = !s.mini)
                .child(text("Swap (M)").font(TextStyle::new(14.0, 400.0)).color(hex("#D37918"))),
        );
    el().key("spike/root").w_full().h_full().fill(hex("#1B1B1B")).child(video).child(panel)
}

/// Figma's Toggle, ON (536:1013), dark theme, the default accent: as `controls/Toggle.qml` draws it.
fn toggle_on() -> El {
    el().key("toggle").w(68.0).h(32.0).radius(6.0).fill(hex("#090909")).children([
        el().absolute(3.0, 3.0).w(33.0).h(26.0).radius(3.0).fill(hex("#371F06")),
        el().absolute(39.0, 3.0).w(26.0).h(26.0).radius(3.0).fill(hex("#AB6314")),
        text("ON").absolute(10.0, 9.0).font(TextStyle::new(12.0, 400.0)).color(hex("#D37918")),
    ])
}

fn main() {
    rune::run(AppSpec {
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        scenes: &[("toggle-on", |s| s.toggle = true)],
        fonts: &[
            include_bytes!("../../../crates/vlc2-app/fonts/Inter-Regular.ttf"),
            include_bytes!("../../../crates/vlc2-app/fonts/Inter-Medium.ttf"),
        ],
        ..AppSpec::new("VLC2 RUNE spike", (1280.0, 720.0), init, view)
    });
}

// ---- Producer: mpv -> OpenGL FBO -> dmabuf -> RUNE ----

struct Signal {
    pending: Mutex<bool>,
    cv: Condvar,
}

unsafe extern "C" fn signal(d: *mut c_void) {
    // SAFETY: `d` is the `Signal` that `produce` keeps alive until mpv is destroyed.
    let s = unsafe { &*(d as *const Signal) };
    *s.pending.lock().unwrap() = true;
    s.cv.notify_one();
}

unsafe extern "C" fn proc_address(_: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: mpv passes a NUL-terminated name.
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("");
    egl::API.get_proc_address(name).map_or(null_mut(), |f| f as *mut c_void)
}

type ImageTargetTexture = unsafe extern "system" fn(u32, *const c_void);

struct Gl {
    display: egl::Display,
    gl: glow::Context,
    image_target: ImageTargetTexture,
}

/// One buffer of the pool: the GBM buffer, its GL framebuffer and the copy RUNE imports.
struct Slot {
    _bo: gbm::BufferObject<()>,
    image: egl::Image,
    tex: glow::Texture,
    fbo: glow::Framebuffer,
    buffer: Arc<DmabufBuffer>,
    busy: Arc<AtomicBool>,
}

/// Frees its slot when RUNE has read the frame, or when RUNE drops it unread (a newer frame
/// replaced it), since then the `on_read` callback is dropped without running.
struct Release(Arc<AtomicBool>);

impl Drop for Release {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn gl_context(dev: &Device<File>) -> Res<Gl> {
    let api = &egl::API;
    // SAFETY: the GBM device outlives the display (both live until the process exits).
    let display = unsafe { api.get_platform_display(PLATFORM_GBM, dev.as_raw() as *mut c_void, &[egl::ATTRIB_NONE]) }
        .map_err(|e| format!("EGL GBM display: {e}"))?;
    api.initialize(display).map_err(|e| format!("eglInitialize: {e}"))?;
    api.bind_api(egl::OPENGL_API).map_err(|e| format!("eglBindAPI: {e}"))?;
    let config = api
        .choose_first_config(display, &[egl::RENDERABLE_TYPE, egl::OPENGL_BIT, egl::NONE])
        .map_err(|e| format!("eglChooseConfig: {e}"))?
        .ok_or("no OpenGL EGL config")?;
    let attrs = [
        egl::CONTEXT_MAJOR_VERSION,
        3,
        egl::CONTEXT_MINOR_VERSION,
        3,
        egl::CONTEXT_OPENGL_PROFILE_MASK,
        egl::CONTEXT_OPENGL_CORE_PROFILE_BIT,
        egl::NONE,
    ];
    let ctx = api.create_context(display, config, None, &attrs).map_err(|e| format!("eglCreateContext: {e}"))?;
    api.make_current(display, None, None, Some(ctx)).map_err(|e| format!("surfaceless eglMakeCurrent: {e}"))?;
    let load = |name: &str| api.get_proc_address(name).map_or(std::ptr::null(), |f| f as *const c_void);
    // SAFETY: the context is current on this thread for the thread's life.
    let gl = unsafe { glow::Context::from_loader_function(load) };
    let target = load("glEGLImageTargetTexture2DOES");
    if target.is_null() {
        return Err("no glEGLImageTargetTexture2DOES".into());
    }
    // SAFETY: the GL_OES_EGL_image entry point has this signature.
    let image_target = unsafe { std::mem::transmute::<*const c_void, ImageTargetTexture>(target) };
    Ok(Gl { display, gl, image_target })
}

fn slot(dev: &Device<File>, g: &Gl, w: u32, h: u32) -> Res<Slot> {
    let flags = BufferObjectFlags::RENDERING | BufferObjectFlags::LINEAR;
    let bo = dev.create_buffer_object::<()>(w, h, Format::Argb8888, flags).map_err(|e| format!("gbm bo: {e}"))?;
    let modifier = match u64::from(bo.modifier()) {
        // The buffer is linear because LINEAR asked for it; old drivers just don't say so.
        DRM_FORMAT_MOD_INVALID => DRM_FORMAT_MOD_LINEAR,
        m => m,
    };
    if modifier != DRM_FORMAT_MOD_LINEAR {
        return Err(format!("gbm gave modifier {modifier:#x}, not linear"));
    }
    let (offset, stride) = (bo.offset(0), bo.stride());
    let fd = bo.fd().map_err(|e| format!("gbm fd: {e}"))?;
    let attrs = [
        egl::WIDTH as usize,
        w as usize,
        egl::HEIGHT as usize,
        h as usize,
        LINUX_DRM_FOURCC,
        DRM_FORMAT_ARGB8888 as usize,
        PLANE0_FD,
        fd.as_raw_fd() as usize,
        PLANE0_OFFSET,
        offset as usize,
        PLANE0_PITCH,
        stride as usize,
        PLANE0_MODIFIER_LO,
        (modifier & 0xffff_ffff) as usize,
        PLANE0_MODIFIER_HI,
        (modifier >> 32) as usize,
        egl::ATTRIB_NONE,
    ];
    // SAFETY: dma-buf import takes no context and no client buffer; EGL dups the fd.
    let image = unsafe {
        egl::API.create_image(
            g.display,
            egl::Context::from_ptr(egl::NO_CONTEXT),
            LINUX_DMA_BUF,
            egl::ClientBuffer::from_ptr(null_mut()),
            &attrs,
        )
    }
    .map_err(|e| format!("eglCreateImage: {e}"))?;
    drop(fd);
    // SAFETY: plain GL calls on the current context.
    let (tex, fbo) = unsafe {
        let gl = &g.gl;
        let tex = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        (g.image_target)(glow::TEXTURE_2D, image.as_ptr());
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        if status != glow::FRAMEBUFFER_COMPLETE {
            return Err(format!("dmabuf framebuffer incomplete: {status:#x}"));
        }
        (tex, fbo)
    };
    let plane = DmabufPlane { fd: bo.fd().map_err(|e| format!("gbm fd: {e}"))?, offset, stride, modifier };
    let buffer = Arc::new(DmabufBuffer::new(plane, [w, h], DRM_FORMAT_ARGB8888)?);
    Ok(Slot { _bo: bo, image, tex, fbo, buffer, busy: Arc::new(AtomicBool::new(false)) })
}

fn free_slots(g: &Gl, slots: Vec<Slot>) {
    let until = Instant::now() + Duration::from_secs(1);
    while slots.iter().any(|s| s.busy.load(Ordering::Acquire)) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(1));
    }
    for s in slots {
        // SAFETY: GL objects of the current context; RUNE holds its own dmabuf fd.
        unsafe {
            g.gl.delete_framebuffer(s.fbo);
            g.gl.delete_texture(s.tex);
        }
        egl::API.destroy_image(g.display, s.image).ok();
    }
}

fn cstr(s: &str) -> CString {
    CString::new(s).expect("no NUL")
}

fn option(h: *mut mpv::mpv_handle, name: &str, value: &str) -> Res<()> {
    // SAFETY: valid handle, NUL-terminated strings.
    let r = unsafe { mpv::mpv_set_option_string(h, cstr(name).as_ptr(), cstr(value).as_ptr()) };
    if r < 0 { Err(format!("mpv option {name}={value}: {r}")) } else { Ok(()) }
}

fn int_property(h: *mut mpv::mpv_handle, name: &str) -> i64 {
    let mut v = 0i64;
    // SAFETY: an INT64 property into an i64.
    unsafe {
        mpv::mpv_get_property(
            h,
            cstr(name).as_ptr(),
            mpv::mpv_format_MPV_FORMAT_INT64,
            &mut v as *mut i64 as *mut c_void,
        )
    };
    v
}

fn param(type_: mpv::mpv_render_param_type, data: *mut c_void) -> mpv::mpv_render_param {
    mpv::mpv_render_param { type_, data }
}

fn produce(surface: &NativeSurface, media: &str) -> Res<()> {
    let node_path = std::env::var("VLC2_SPIKE_RENDER_NODE").unwrap_or_else(|_| "/dev/dri/renderD128".into());
    let node = OpenOptions::new().read(true).write(true).open(&node_path).map_err(|e| format!("{node_path}: {e}"))?;
    // mpv's VA-API display gets its own descriptor: libva and Mesa sharing one fd share its GEM
    // handles, and then vaExportSurfaceHandle fails.
    let va_node =
        OpenOptions::new().read(true).write(true).open(&node_path).map_err(|e| format!("{node_path}: {e}"))?;
    let render_fd = va_node.as_raw_fd();
    let dev = Device::new(node).map_err(|e| format!("gbm device: {e}"))?;
    let g = gl_context(&dev)?;

    // SAFETY: the mpv C API, used from this one thread; the handle lives until the function ends.
    let h = unsafe { mpv::mpv_create() };
    if h.is_null() {
        return Err("mpv_create failed".into());
    }
    option(h, "vo", "libmpv")?;
    option(h, "hwdec", &std::env::var("VLC2_HWDEC").unwrap_or_else(|_| "auto-safe".into()))?;
    option(h, "msg-level", &std::env::var("VLC2_MSG").unwrap_or_else(|_| "all=warn".into()))?;
    option(h, "terminal", "yes")?;
    option(h, "keep-open", "yes")?;
    option(h, "hr-seek", "yes")?;
    if let Ok(ao) = std::env::var("VLC2_AO") {
        option(h, "ao", &ao)?;
    }
    if let Ok(ipc) = std::env::var("VLC2_MPV_IPC") {
        option(h, "input-ipc-server", &ipc)?;
    }
    // SAFETY: as above.
    if unsafe { mpv::mpv_initialize(h) } < 0 {
        return Err("mpv_initialize failed".into());
    }

    let sig = Signal { pending: Mutex::new(false), cv: Condvar::new() };
    let sig_ptr = &sig as *const Signal as *mut c_void;
    let mut init =
        mpv::mpv_opengl_init_params { get_proc_address: Some(proc_address), get_proc_address_ctx: null_mut() };
    // No KMS output: only the render node, from which mpv opens its VA-API display.
    let mut drm = mpv::mpv_opengl_drm_params_v2 {
        fd: -1,
        crtc_id: -1,
        connector_id: -1,
        atomic_request_ptr: null_mut(),
        render_fd,
    };
    let mut params = [
        param(
            mpv::mpv_render_param_type_MPV_RENDER_PARAM_API_TYPE,
            mpv::MPV_RENDER_API_TYPE_OPENGL.as_ptr() as *mut c_void,
        ),
        param(mpv::mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_INIT_PARAMS, &mut init as *mut _ as *mut c_void),
        param(mpv::mpv_render_param_type_MPV_RENDER_PARAM_DRM_DISPLAY_V2, &mut drm as *mut _ as *mut c_void),
        param(mpv::mpv_render_param_type_MPV_RENDER_PARAM_INVALID, null_mut()),
    ];
    let mut rc: *mut mpv::mpv_render_context = null_mut();
    // SAFETY: params end with INVALID; the GL context is current.
    let r = unsafe { mpv::mpv_render_context_create(&mut rc, h, params.as_mut_ptr()) };
    if r < 0 {
        return Err(format!("mpv_render_context_create: {r}"));
    }
    // SAFETY: `sig` outlives both callbacks: the loop below only ends by exiting the process.
    unsafe {
        mpv::mpv_render_context_set_update_callback(rc, Some(signal), sig_ptr);
        mpv::mpv_set_wakeup_callback(h, Some(signal), sig_ptr);
        let args = [cstr("loadfile"), cstr(media)];
        let mut argv = [args[0].as_ptr(), args[1].as_ptr(), std::ptr::null()];
        mpv::mpv_command(h, argv.as_mut_ptr());
    }

    let mut slots: Vec<Slot> = Vec::new();
    let mut size = (0, 0);
    let mut frame_id = 0u64;
    let (mut waits, mut report) = (0u64, Instant::now());
    loop {
        {
            let pending = sig.pending.lock().unwrap();
            let (mut pending, _) = sig.cv.wait_timeout_while(pending, Duration::from_millis(100), |p| !*p).unwrap();
            *pending = false;
        }
        let mut reconfig = false;
        loop {
            // SAFETY: a zero timeout only drains the queue.
            let ev = unsafe { &*mpv::mpv_wait_event(h, 0.0) };
            match ev.event_id {
                mpv::mpv_event_id_MPV_EVENT_NONE => break,
                mpv::mpv_event_id_MPV_EVENT_SHUTDOWN => std::process::exit(0),
                mpv::mpv_event_id_MPV_EVENT_VIDEO_RECONFIG => reconfig = true,
                _ => {}
            }
        }
        if reconfig {
            let wanted = (int_property(h, "dwidth") as u32, int_property(h, "dheight") as u32);
            if wanted.0 > 0 && wanted.1 > 0 && wanted != size {
                free_slots(&g, std::mem::take(&mut slots));
                slots = (0..SLOTS).map(|_| slot(&dev, &g, wanted.0, wanted.1)).collect::<Res<_>>()?;
                size = wanted;
                eprintln!("rune-mpv: {}x{} dmabufs, {SLOTS} slots", size.0, size.1);
            }
        }
        // SAFETY: as above.
        let flags = unsafe { mpv::mpv_render_context_update(rc) };
        if flags & mpv::mpv_render_update_flag_MPV_RENDER_UPDATE_FRAME as u64 == 0 || slots.is_empty() {
            continue;
        }
        let mut free = slots.iter().find(|s| !s.busy.load(Ordering::Acquire));
        let until = Instant::now() + Duration::from_millis(500);
        while free.is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_micros(200));
            free = slots.iter().find(|s| !s.busy.load(Ordering::Acquire));
        }
        let Some(s) = free else {
            waits += 1;
            continue;
        };
        let mut fbo =
            mpv::mpv_opengl_fbo { fbo: s.fbo.0.get() as i32, w: size.0 as i32, h: size.1 as i32, internal_format: 0 };
        // Row 0 of an FBO is the top of mpv's image, and Vulkan reads row 0 as the top too.
        let mut flip = 0i32;
        let mut render = [
            param(mpv::mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_FBO, &mut fbo as *mut _ as *mut c_void),
            param(mpv::mpv_render_param_type_MPV_RENDER_PARAM_FLIP_Y, &mut flip as *mut _ as *mut c_void),
            param(mpv::mpv_render_param_type_MPV_RENDER_PARAM_INVALID, null_mut()),
        ];
        // SAFETY: the context is current; render params end with INVALID.
        unsafe {
            mpv::mpv_render_context_render(rc, render.as_mut_ptr());
            // shortcut: glFinish instead of a sync-file fence; a fence would let RUNE wait on the GPU instead.
            g.gl.finish();
        }
        s.busy.store(true, Ordering::Release);
        frame_id += 1;
        let release = Release(s.busy.clone());
        let frame = Dmabuf::new(s.buffer.clone()).on_read(move |r| {
            if let Err(e) = r {
                eprintln!("rune-mpv: frame not read: {e}");
            }
            drop(release);
        });
        if let Err(e) = surface.push_dmabuf(frame, frame_id) {
            eprintln!("rune-mpv: push_dmabuf: {e}");
        }
        // SAFETY: as above.
        unsafe { mpv::mpv_render_context_report_swap(rc) };
        if report.elapsed() >= Duration::from_secs(10) {
            eprintln!("rune-mpv: {frame_id} frames pushed, {waits} frames skipped with no free buffer");
            report = Instant::now();
        }
    }
}
