use crate::Post;
use std::sync::mpsc::{channel, Sender};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub headphones: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub exe: String,
    pub volume: f32,
    pub muted: bool,
    pub playing: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sound {
    pub volume: f32,
    pub muted: bool,
    pub quiet: Option<bool>,
    pub device: String,
    pub devices: Vec<Device>,
    pub sessions: Vec<Session>,
    pub stepped: Option<(String, f32)>,
}

#[derive(Clone, Debug)]
pub enum Cmd {
    Refresh,
    Volume(f32),
    Step(i32),
    Chime,
    ToggleMute,
    Device(String),
    Session(String, f32),
    SessionStep(String, i32),
    SessionMute(String, bool),
    Watch(bool),
    WatchMicrophones(bool),
    MuteMicrophones(bool),
}

pub struct Ears {
    _changed: Box<dyn Fn()>,
}

impl Ears {
    pub fn new(changed: impl Fn() + 'static) -> crate::Result<Ears> {
        Ok(Ears { _changed: Box::new(changed) })
    }

    pub fn recording(&mut self) -> Vec<String> {
        Vec::new()
    }
}

pub const BANDS: usize = 5;

fn current_volume() -> Option<u8> {
    if cfg!(target_os = "macos") {
        let value = crate::soft::common::output("osascript", &["-e", "output volume of (get volume settings)"])?;
        value.trim().parse::<u8>().ok().map(|v| v.min(100))
    } else {
        let value = crate::soft::common::output("pactl", &["get-sink-volume", "@DEFAULT_SINK@"])?;
        let at = value.find('%')?;
        let start = value[..at].rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| i + 1);
        value[start..at].parse::<u8>().ok().map(|v| v.min(100))
    }
}

fn current_muted() -> Option<bool> {
    if cfg!(target_os = "macos") {
        let value = crate::soft::common::output("osascript", &["-e", "output muted of (get volume settings)"])?;
        Some(value.trim().eq_ignore_ascii_case("true"))
    } else {
        let value = crate::soft::common::output("pactl", &["get-sink-mute", "@DEFAULT_SINK@"])?;
        Some(value.to_ascii_lowercase().contains("yes"))
    }
}

fn set_volume(percent: u8) {
    let percent = percent.min(100);
    if cfg!(target_os = "macos") {
        let script = format!("set volume output volume {percent}");
        let _ = crate::soft::common::output("osascript", &["-e", &script]);
    } else {
        let argument = format!("{percent}%");
        let _ = crate::soft::common::output("pactl", &["set-sink-volume", "@DEFAULT_SINK@", &argument]);
    }
}

fn set_muted(muted: bool) {
    if cfg!(target_os = "macos") {
        let script = format!("set volume output muted {}", if muted { "true" } else { "false" });
        let _ = crate::soft::common::output("osascript", &["-e", &script]);
    } else {
        let _ = crate::soft::common::output("pactl", &["set-sink-mute", "@DEFAULT_SINK@", if muted { "1" } else { "0" }]);
    }
}

fn current() -> Sound {
    Sound { volume: current_volume().map_or(0.5, |v| f32::from(v) / 100.0), muted: current_muted().unwrap_or(false), ..Sound::default() }
}

pub fn ring(_on: bool) {}

pub fn start(post: Post<Sound>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    crate::util::thread("audio", move || {
        let mut sound = current();
        post(sound.clone());
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Refresh => sound = current(),
                Cmd::Volume(volume) => {
                    sound.volume = volume.clamp(0.0, 1.0);
                    set_volume((sound.volume * 100.0).round() as u8);
                }
                Cmd::Step(delta) => {
                    let next = ((sound.volume * 100.0).round() as i32 + delta).clamp(0, 100) as u8;
                    sound.volume = f32::from(next) / 100.0;
                    set_volume(next);
                }
                Cmd::ToggleMute => {
                    sound.muted = !sound.muted;
                    set_muted(sound.muted);
                }
                Cmd::Device(id) => sound.device = id,
                Cmd::Chime => {}
                Cmd::Session(_, _) | Cmd::SessionStep(_, _) | Cmd::SessionMute(_, _) => {}
                Cmd::Watch(_) | Cmd::WatchMicrophones(_) | Cmd::MuteMicrophones(_) => {}
            }
            post(sound.clone());
        }
    });
    tx
}

pub fn listen(_app: String, post: Post<[f32; BANDS]>) {
    post([0.0; BANDS]);
}

pub fn stop_listening() {}
