use libmpv2::Mpv;
use qtbridge::{QApp, qobject};

unsafe extern "C" {
    fn vlc2_video_register();
}

#[derive(Default)]
pub struct Player {
    mpv: Option<Mpv>,
    position: f64,
    duration: f64,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl Player {
    qproperty!("position", Member = position, Notify = time_changed);
    qproperty!("duration", Member = duration, Notify = time_changed);

    #[qsignal]
    fn time_changed(&mut self);

    /// Raw `mpv_handle*` for the C++ video item.
    #[qslot]
    fn handle(&mut self) -> i64 {
        let mpv = self.mpv.get_or_insert_with(|| {
            Mpv::with_initializer(|init| {
                init.set_property("vo", "libmpv")?;
                init.set_property("hwdec", std::env::var("VLC2_HWDEC").unwrap_or("auto-safe".into()).as_str())?;
                init.set_property("terminal", "yes")?;
                if let Ok(f) = std::env::var("VLC2_FBO") { init.set_property("fbo-format", f.as_str())?; }
                init.set_property("msg-level", std::env::var("VLC2_MSG").unwrap_or("all=info".into()).as_str())?;
                if let Ok(ao) = std::env::var("VLC2_AO") { init.set_property("ao", ao.as_str())?; }
                Ok(())
            })
            .expect("failed to create mpv")
        });
        mpv.ctx.as_ptr() as i64
    }

    #[qslot]
    fn start_file(&self) -> String {
        std::env::args().nth(1).unwrap_or_default()
    }

    #[qslot]
    fn open(&mut self, path: String) {
        if let Some(mpv) = &self.mpv {
            let _ = mpv.command("loadfile", &[&path, "replace"]);
        }
    }

    #[qslot]
    fn toggle_pause(&mut self) {
        if let Some(mpv) = &self.mpv {
            let _ = mpv.command("cycle", &["pause"]);
        }
    }

    #[qslot]
    fn poll(&mut self) {
        if let Some(mpv) = &self.mpv {
            self.position = mpv.get_property("time-pos").unwrap_or(0.0);
            self.duration = mpv.get_property("duration").unwrap_or(0.0);
            eprintln!("poll {:?} {:?}", mpv.get_property::<f64>("time-pos"), mpv.get_property::<String>("idle-active"));
            self.time_changed();
        }
    }
}

fn main() {
    unsafe { vlc2_video_register() };
    QApp::new()
        .register::<Player>()
        .load_qml(include_bytes!("../qml/Main.qml"))
        .run();
}
