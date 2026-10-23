//! MPRIS2 on the session bus: media keys, the desktop's media controls and `playerctl`
//! drive the player, and see what it plays. No Qt here: the app hands state in with
//! [`Mpris::update`] and gets [`Command`]s back through the callback given to [`Mpris::start`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use crossbeam_channel::{Receiver, Sender, unbounded};
use zbus::object_server::{InterfaceRef, SignalEmitter};
use zbus::{Connection, ObjectPath, OwnedObjectPath, OwnedVariant, Variant, interface};

const PATH: &str = "/org/mpris/MediaPlayer2";
const NAME: &str = "org.mpris.MediaPlayer2.vlc2";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    Playing,
    Paused,
    #[default]
    Stopped,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Status::Playing => "Playing",
            Status::Paused => "Paused",
            Status::Stopped => "Stopped",
        }
    }
}

/// What the player is doing, as the desktop sees it. Times are in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub status: Status,
    /// Counts up with every file, so a new file gets a new track id.
    pub track: u64,
    pub url: String,
    pub title: String,
    pub artist: String,
    pub length: f64,
    pub position: f64,
    /// 1.0 is 100 %.
    pub volume: f64,
    pub rate: f64,
    pub can_go_next: bool,
    pub can_go_previous: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            status: Status::Stopped,
            track: 0,
            url: String::new(),
            title: String::new(),
            artist: String::new(),
            length: 0.0,
            position: 0.0,
            volume: 1.0,
            rate: 1.0,
            can_go_next: false,
            can_go_previous: false,
        }
    }
}

/// What the desktop asks of the player.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Play,
    Pause,
    PlayPause,
    Stop,
    Next,
    Previous,
    /// Relative, in seconds.
    Seek(f64),
    /// Absolute, in seconds.
    SetPosition(f64),
    OpenUri(String),
    Volume(f64),
    Rate(f64),
    Raise,
    Quit,
}

/// Shared by the D-Bus threads; the lock lets the callback hold things that are only `Send`.
type OnCommand = Arc<Mutex<Box<dyn Fn(Command) + Send>>>;

fn run(on_command: &OnCommand, command: Command) {
    (on_command.lock().unwrap_or_else(PoisonError::into_inner))(command);
}

enum Update {
    State(State),
    Seeked(f64),
}

/// The MPRIS service; it runs on its own thread until dropped.
pub struct Mpris {
    updates: Sender<Update>,
}

impl Mpris {
    /// Serves MPRIS on the session bus, or on the bus at `address`. `on_command` runs on a
    /// D-Bus thread. With another instance already on the bus, this one takes a name with its pid.
    pub fn start(address: Option<String>, on_command: impl Fn(Command) + Send + 'static) -> zbus::Result<Self> {
        let state = Arc::new(Mutex::new(State::default()));
        let on_command: OnCommand = Arc::new(Mutex::new(Box::new(on_command)));
        let connection = zbus::block_on(connect(address, Arc::clone(&state), on_command))?;
        let (updates, queue) = unbounded();
        std::thread::Builder::new()
            .name("mpris".into())
            .spawn(move || serve(&connection, &state, &queue))
            .map_err(|err| zbus::Error::Failure(err.to_string()))?;
        Ok(Mpris { updates })
    }

    pub fn update(&self, state: State) {
        let _ = self.updates.send(Update::State(state));
    }

    /// The position jumped (a seek), not just moved on.
    pub fn seeked(&self, position: f64) {
        let _ = self.updates.send(Update::Seeked(position));
    }
}

async fn connect(address: Option<String>, state: Arc<Mutex<State>>, on_command: OnCommand) -> zbus::Result<Connection> {
    let builder = match address {
        Some(address) => zbus::conn::Builder::address(address.as_str()),
        None => zbus::conn::Builder::session(),
    };
    let connection = builder
        .serve_at(PATH, Root { on_command: Arc::clone(&on_command) })
        .serve_at(PATH, Player { state, on_command })
        .build()
        .await?;
    let flags = zbus::fdo::RequestNameFlags::DO_NOT_QUEUE;
    match connection.request_name_with_flags(NAME, flags).await {
        Ok(zbus::fdo::RequestNameReply::PrimaryOwner) => {}
        Ok(_) | Err(zbus::Error::NameTaken) => {
            connection.request_name_with_flags(format!("{NAME}.instance{}", std::process::id()), flags).await?;
        }
        Err(err) => return Err(err),
    }
    Ok(connection)
}

/// Applies updates in order and tells the bus what changed.
fn serve(connection: &Connection, state: &Mutex<State>, queue: &Receiver<Update>) {
    let player = match zbus::block_on(connection.object_server().interface::<_, Player>(PATH)) {
        Ok(player) => player,
        Err(err) => {
            tracing::warn!("MPRIS: {err}");
            return;
        }
    };
    for update in queue {
        let result = match update {
            Update::State(new) => {
                let old = std::mem::replace(&mut *state.lock().unwrap_or_else(PoisonError::into_inner), new.clone());
                zbus::block_on(announce(&player, &old, &new))
            }
            Update::Seeked(position) => zbus::block_on(Player::seeked(player.signal_emitter(), micros(position))),
        };
        if let Err(err) = result {
            tracing::warn!("MPRIS: {err}");
        }
    }
}

/// Emits PropertiesChanged for what differs; the position never does (MPRIS has Seeked for jumps).
async fn announce(player: &InterfaceRef<Player>, old: &State, new: &State) -> zbus::Result<()> {
    let iface = player.get().await;
    let emitter = player.signal_emitter();
    if old.status != new.status {
        iface.playback_status_changed(emitter).await?;
    }
    if (old.track, &old.url, &old.title, &old.artist, old.length)
        != (new.track, &new.url, &new.title, &new.artist, new.length)
    {
        iface.metadata_changed(emitter).await?;
    }
    if old.volume != new.volume {
        iface.volume_changed(emitter).await?;
    }
    if old.rate != new.rate {
        iface.rate_changed(emitter).await?;
    }
    if old.can_go_next != new.can_go_next {
        iface.can_go_next_changed(emitter).await?;
    }
    if old.can_go_previous != new.can_go_previous {
        iface.can_go_previous_changed(emitter).await?;
    }
    Ok(())
}

fn micros(seconds: f64) -> i64 {
    (seconds * 1e6).round() as i64
}

fn seconds(micros: i64) -> f64 {
    micros as f64 / 1e6
}

/// mpv's path as a URL: local paths become `file://` URLs.
fn url(path: &str) -> String {
    if path.contains("://") {
        return path.to_owned();
    }
    let mut url = String::from("file://");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
    url
}

fn track_path(track: u64) -> OwnedObjectPath {
    ObjectPath::try_from(format!("/org/vlc2/track/{track}")).expect("a valid object path").into()
}

struct Root {
    on_command: OnCommand,
}

#[interface(name = "org.mpris.MediaPlayer2")]
impl Root {
    fn raise(&self) {
        run(&self.on_command, Command::Raise);
    }

    fn quit(&self) {
        run(&self.on_command, Command::Quit);
    }

    #[zbus(property)]
    fn can_raise(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn identity(&self) -> &str {
        "VLC"
    }

    #[zbus(property)]
    fn desktop_entry(&self) -> &str {
        "vlc2"
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<&str> {
        vec!["file", "http", "https", "rtsp", "rtmp", "dvd", "bd", "cdda"]
    }

    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<&str> {
        vec!["video/*", "audio/*", "audio/x-mpegurl", "application/x-matroska", "application/xspf+xml"]
    }
}

struct Player {
    state: Arc<Mutex<State>>,
    on_command: OnCommand,
}

impl Player {
    fn state(&self) -> State {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn send(&self, command: Command) {
        run(&self.on_command, command);
    }
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn play(&self) {
        self.send(Command::Play);
    }

    fn pause(&self) {
        self.send(Command::Pause);
    }

    fn play_pause(&self) {
        self.send(Command::PlayPause);
    }

    fn stop(&self) {
        self.send(Command::Stop);
    }

    fn next(&self) {
        self.send(Command::Next);
    }

    fn previous(&self) {
        self.send(Command::Previous);
    }

    fn seek(&self, offset: i64) {
        self.send(Command::Seek(seconds(offset)));
    }

    /// Ignored unless `track` is the one playing, as MPRIS asks.
    fn set_position(&self, track: ObjectPath<'_>, position: i64) {
        let state = self.state();
        if track.as_str() == track_path(state.track).as_str() && (0.0..=state.length).contains(&seconds(position)) {
            self.send(Command::SetPosition(seconds(position)));
        }
    }

    fn open_uri(&self, uri: &str) {
        self.send(Command::OpenUri(uri.to_owned()));
    }

    #[zbus(signal)]
    async fn seeked(emitter: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> &str {
        self.state().status.as_str()
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedVariant> {
        let state = self.state();
        let mut metadata = HashMap::new();
        let mut put = |key: &str, value: Variant<'_>| {
            if let Ok(value) = OwnedVariant::try_from(value) {
                metadata.insert(key.to_owned(), value);
            }
        };
        put("mpris:trackid", Variant::from(track_path(state.track)));
        if state.length > 0.0 {
            put("mpris:length", Variant::from(micros(state.length)));
        }
        if !state.url.is_empty() {
            put("xesam:url", Variant::from(url(&state.url)));
        }
        if !state.title.is_empty() {
            put("xesam:title", Variant::from(state.title.clone()));
        }
        if !state.artist.is_empty() {
            put("xesam:artist", Variant::from(vec![state.artist.clone()]));
        }
        metadata
    }

    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> i64 {
        micros(self.state().position)
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        self.state().volume
    }

    #[zbus(property)]
    fn set_volume(&mut self, volume: f64) {
        self.send(Command::Volume(volume.max(0.0)));
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        self.state().rate
    }

    #[zbus(property)]
    fn set_rate(&mut self, rate: f64) {
        if rate > 0.0 {
            self.send(Command::Rate(rate.clamp(0.25, 2.0)));
        }
    }

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        0.25
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        2.0
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        self.state().can_go_next
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        self.state().can_go_previous
    }

    #[zbus(property)]
    fn can_play(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_pause(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_seek(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command as Process, Stdio};
    use std::time::{Duration, Instant};
    use zbus::export::futures_core::Stream;

    const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

    /// A private session bus for one test.
    struct Bus(Child, String);

    impl Bus {
        fn start() -> Bus {
            let mut daemon = Process::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("dbus-daemon");
            let mut address = String::new();
            BufReader::new(daemon.stdout.take().unwrap()).read_line(&mut address).unwrap();
            Bus(daemon, address.trim().to_owned())
        }

        fn client(&self) -> Connection {
            zbus::block_on(zbus::conn::Builder::address(self.1.as_str()).build()).unwrap()
        }
    }

    impl Drop for Bus {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn served(bus: &Bus) -> (Mpris, crossbeam_channel::Receiver<Command>) {
        let (tx, rx) = unbounded();
        let mpris = Mpris::start(Some(bus.1.clone()), move |command| {
            let _ = tx.send(command);
        })
        .unwrap();
        (mpris, rx)
    }

    fn call<B: serde::Serialize + zbus::wire::Type>(client: &Connection, interface: &str, member: &str, body: &B) {
        zbus::block_on(client.call_method(Some(NAME), PATH, Some(interface), member, body)).unwrap();
    }

    fn property(client: &Connection, name: &str) -> OwnedVariant {
        let reply = zbus::block_on(client.call_method(
            Some(NAME),
            PATH,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(PLAYER, name),
        ))
        .unwrap();
        reply.body().deserialize::<OwnedVariant>().unwrap()
    }

    fn eventually(what: &str, check: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !check() {
            assert!(Instant::now() < deadline, "{what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Signals matching `rule`, received on a thread of their own.
    fn signals(bus: &Bus, rule: &'static str) -> crossbeam_channel::Receiver<zbus::Message> {
        let (tx, rx) = unbounded();
        let client = bus.client();
        let mut stream = zbus::block_on(zbus::MessageStream::for_match_rule(rule, &client, None)).unwrap();
        std::thread::spawn(move || {
            let _keep = client;
            while let Some(Ok(message)) =
                zbus::block_on(std::future::poll_fn(|cx| std::pin::Pin::new(&mut stream).poll_next(cx)))
            {
                if tx.send(message).is_err() {
                    break;
                }
            }
        });
        rx
    }

    #[test]
    fn desktop_requests_reach_the_player() {
        let bus = Bus::start();
        let (mpris, commands) = served(&bus);
        mpris.update(State { track: 7, length: 120.0, ..State::default() });
        let client = bus.client();
        let next = || commands.recv_timeout(Duration::from_secs(3)).unwrap();

        call(&client, PLAYER, "PlayPause", &());
        assert_eq!(next(), Command::PlayPause);
        call(&client, PLAYER, "Seek", &(-5_000_000i64));
        assert_eq!(next(), Command::Seek(-5.0));
        call(&client, PLAYER, "OpenUri", &("file:///media/film.mkv",));
        assert_eq!(next(), Command::OpenUri("file:///media/film.mkv".into()));
        call(&client, "org.mpris.MediaPlayer2", "Raise", &());
        assert_eq!(next(), Command::Raise);

        eventually("the state arrives", || property(&client, "Metadata").to_string().contains("/org/vlc2/track/7"));
        // SetPosition only counts for the track playing, and inside it.
        call(&client, PLAYER, "SetPosition", &(ObjectPath::try_from("/org/vlc2/track/6").unwrap(), 1_000_000i64));
        call(&client, PLAYER, "SetPosition", &(ObjectPath::try_from("/org/vlc2/track/7").unwrap(), 500_000_000i64));
        call(&client, PLAYER, "SetPosition", &(ObjectPath::try_from("/org/vlc2/track/7").unwrap(), 30_000_000i64));
        assert_eq!(next(), Command::SetPosition(30.0));

        call(&client, "org.freedesktop.DBus.Properties", "Set", &(PLAYER, "Volume", Variant::from(0.5)));
        assert_eq!(next(), Command::Volume(0.5));
        call(&client, "org.freedesktop.DBus.Properties", "Set", &(PLAYER, "Rate", Variant::from(4.0)));
        assert_eq!(next(), Command::Rate(2.0));
        assert!(commands.recv_timeout(Duration::from_millis(200)).is_err(), "nothing else was asked");
    }

    #[test]
    fn the_desktop_sees_what_plays() {
        let bus = Bus::start();
        let (mpris, _commands) = served(&bus);
        let changes =
            signals(&bus, "type='signal',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged'");
        let seeks = signals(&bus, "type='signal',interface='org.mpris.MediaPlayer2.Player',member='Seeked'");
        let client = bus.client();
        let playing = State {
            status: Status::Playing,
            track: 1,
            url: "/media/song.flac".into(),
            title: "Song".into(),
            artist: "Band".into(),
            length: 61.5,
            position: 12.25,
            can_go_next: true,
            ..State::default()
        };
        mpris.update(playing.clone());

        // One PropertiesChanged per property that changed.
        let mut names: Vec<String> = std::iter::from_fn(|| changes.recv_timeout(Duration::from_millis(500)).ok())
            .flat_map(|changed| {
                let (_, properties, _) =
                    changed.body().deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>().unwrap();
                properties.into_keys()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["CanGoNext", "Metadata", "PlaybackStatus"]);

        assert_eq!(property(&client, "PlaybackStatus").to_string(), "\"Playing\"");
        assert_eq!(property(&client, "Position").to_string(), "int64 12250000");
        let metadata = property(&client, "Metadata").to_string();
        for part in [
            "\"xesam:title\": <\"Song\">",
            "\"xesam:artist\": <[\"Band\"]>",
            "int64 61500000",
            "file:///media/song.flac",
        ] {
            assert!(metadata.contains(part), "{part} in {metadata}");
        }

        // Moving on does not announce anything; a seek does, with Seeked.
        mpris.update(State { position: 13.0, ..playing.clone() });
        mpris.seeked(40.0);
        let seek = seeks.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(seek.body().deserialize::<i64>().unwrap(), 40_000_000);
        assert!(changes.recv_timeout(Duration::from_millis(300)).is_err(), "the position is not announced");
    }

    #[test]
    fn local_paths_become_file_urls() {
        assert_eq!(url("/media/Été 1.mkv"), "file:///media/%C3%89t%C3%A9%201.mkv");
        assert_eq!(url("https://example.org/a b"), "https://example.org/a b");
    }

    #[test]
    fn a_second_instance_takes_a_name_with_its_pid() {
        let bus = Bus::start();
        let (_first, _) = served(&bus);
        let (_second, _) = served(&bus);
        let client = bus.client();
        let reply = zbus::block_on(client.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "ListNames",
            &(),
        ))
        .unwrap();
        let names = reply.body().deserialize::<Vec<String>>().unwrap();
        assert!(names.contains(&NAME.to_owned()), "{names:?}");
        assert!(names.contains(&format!("{NAME}.instance{}", std::process::id())), "{names:?}");
    }
}
