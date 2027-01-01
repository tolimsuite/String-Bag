use crate::image::Pixels;
use crate::Post;
#[cfg(not(target_os = "macos"))]
use std::sync::mpsc::channel;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct Track {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<Pixels>>,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub at: Instant,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
    pub source: Option<usize>,
    pub sources: usize,
}

impl Track {
    pub fn now(&self) -> f64 {
        self.position + self.at.elapsed().as_secs_f64() * f64::from(self.playing)
    }
}

impl PartialEq for Track {
    fn eq(&self, o: &Self) -> bool {
        let same_cover = match (&self.cover, &o.cover) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        same_cover
            && (&self.app, &self.title, &self.artist, self.playing, self.duration, self.can_next, self.can_prev, self.can_seek)
                == (&o.app, &o.title, &o.artist, o.playing, o.duration, o.can_next, o.can_prev, o.can_seek)
            && (self.source, self.sources) == (o.source, o.sources)
            && (self.now() - o.now()).abs() < 1.5
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Sessions,
    Changed,
    Song,
    Toggle,
    Next,
    Prev,
    Seek(f64),
    Source(usize),
    Players,
    Preview(u64, Button),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Previous,
    Play,
    Pause,
    Next,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub key: u64,
    pub app: String,
    pub playing: bool,
    pub can_play_pause: bool,
    pub can_prev: bool,
    pub can_next: bool,
}

static QUIET: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn quiet(players: &[String]) {
    if let Ok(mut quiet) = QUIET.lock() {
        *quiet = players.to_vec();
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{Button, Cmd, Player, Post, Track, QUIET};
    use crate::soft::common::{home_dir, output};
    use serde_json::Value;
    use std::path::PathBuf;
    use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
    use std::time::{Duration, Instant};

    const POLL: Duration = Duration::from_secs(1);
    const SETTLE: Duration = Duration::from_millis(350);

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum AppKind {
        Music,
        Spotify,
    }

    impl AppKind {
        const ALL: [AppKind; 2] = [AppKind::Music, AppKind::Spotify];

        fn label(self) -> &'static str {
            match self {
                AppKind::Music => "Music",
                AppKind::Spotify => "Spotify",
            }
        }

        fn key(self) -> u64 {
            match self {
                AppKind::Music => 1,
                AppKind::Spotify => 2,
            }
        }

        fn from_key(key: u64) -> Option<AppKind> {
            match key {
                1 => Some(AppKind::Music),
                2 => Some(AppKind::Spotify),
                _ => None,
            }
        }

        fn from_label(label: &str) -> Option<AppKind> {
            match label {
                "Music" => Some(AppKind::Music),
                "Spotify" => Some(AppKind::Spotify),
                _ => None,
            }
        }

        fn app_id(self) -> String {
            let mut candidates: Vec<PathBuf> = Vec::new();
            match self {
                AppKind::Music => {
                    candidates.push(PathBuf::from("/System/Applications/Music.app"));
                    candidates.push(PathBuf::from("/Applications/Music.app"));
                }
                AppKind::Spotify => {
                    candidates.push(PathBuf::from("/Applications/Spotify.app"));
                    if let Some(home) = home_dir() {
                        candidates.push(home.join("Applications/Spotify.app"));
                    }
                }
            }
            candidates.into_iter().find(|path| path.is_dir()).map_or_else(|| self.label().to_string(), |path| path.to_string_lossy().into_owned())
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    struct Playing {
        app: AppKind,
        title: String,
        artist: String,
        playing: bool,
        position: f64,
        duration: f64,
    }

    const SCRIPT_BODY: &str = r#"
function info(name) {
  try {
    var app = Application(name);
    if (!app.running()) return null;
    var state = '';
    try { state = String(app.playerState()); } catch (e) {}
    var out = { app: name, playing: state === 'playing', hasTrack: false };
    if (state !== 'stopped') {
      var track = null;
      try { track = app.currentTrack(); } catch (e) {}
      var title = '';
      if (track) { try { title = String(track.name()); } catch (e) {} }
      if (title.length > 0) {
        out.hasTrack = true;
        out.title = title;
        try { out.artist = String(track.artist()); } catch (e) { out.artist = ''; }
        var duration = 0;
        try { duration = Number(track.duration()); } catch (e) {}
        if (name === 'Spotify') duration = duration / 1000;
        out.duration = duration;
        try { out.position = Number(app.playerPosition()); } catch (e) { out.position = 0; }
      }
    }
    return out;
  } catch (e) { return null; }
}
var names = __NAMES__;
JSON.stringify(names.map(info).filter(function (x) { return x !== null; }));
"#;

    fn query_script(apps: &[AppKind]) -> String {
        let names = apps.iter().map(|app| format!("'{}'", app.label())).collect::<Vec<_>>().join(",");
        SCRIPT_BODY.replace("__NAMES__", &format!("[{names}]"))
    }

    fn running_apps() -> Vec<AppKind> {
        AppKind::ALL.into_iter().filter(|app| output("pgrep", &["-x", app.label()]).is_some()).collect()
    }

    fn finite_non_negative(value: Option<&Value>) -> Option<f64> {
        let number = value?.as_f64()?;
        number.is_finite().then(|| number.max(0.0))
    }

    fn parse_report(text: &str) -> Option<Vec<Playing>> {
        let root: Value = serde_json::from_str(text).ok()?;
        let items = root.as_array()?;
        let mut out = Vec::new();
        for item in items {
            let object = item.as_object()?;
            let app = match object.get("app").and_then(Value::as_str).and_then(AppKind::from_label) {
                Some(app) => app,
                None => continue,
            };
            if !object.get("hasTrack").and_then(Value::as_bool).unwrap_or(false) {
                continue;
            }
            let title = object.get("title").and_then(Value::as_str).map(str::trim).unwrap_or("");
            if title.is_empty() {
                continue;
            }
            let artist = object.get("artist").and_then(Value::as_str).map(str::trim).unwrap_or("").to_string();
            let playing = object.get("playing").and_then(Value::as_bool).unwrap_or(false);
            let position = finite_non_negative(object.get("position")).unwrap_or(0.0);
            let duration = finite_non_negative(object.get("duration")).unwrap_or(0.0);
            out.push(Playing { app, title: title.to_string(), artist, playing, position, duration });
        }
        Some(out)
    }

    fn poll_playing() -> Option<Vec<Playing>> {
        let running = running_apps();
        if running.is_empty() {
            return Some(Vec::new());
        }
        let script = query_script(&running);
        let text = output("osascript", &["-l", "JavaScript", "-e", &script])?;
        parse_report(&text)
    }

    fn pick(all: &[Playing], selected: Option<AppKind>, quiet: &[String]) -> Option<usize> {
        if all.is_empty() {
            return None;
        }
        let is_quiet = |app: AppKind| quiet.iter().any(|name| name == app.label());
        if let Some(index) = selected.and_then(|app| all.iter().position(|p| p.app == app)) {
            if !is_quiet(all[index].app) || !all.iter().any(|p| p.playing && !is_quiet(p.app)) {
                return Some(index);
            }
        }
        all.iter().position(|p| p.playing && !is_quiet(p.app)).or_else(|| all.iter().position(|p| p.playing)).or_else(|| all.iter().position(|p| !is_quiet(p.app))).or(Some(0))
    }

    fn to_players(all: &[Playing]) -> Vec<Player> {
        all.iter().map(|p| Player { key: p.app.key(), app: p.app.app_id(), playing: p.playing, can_play_pause: true, can_prev: true, can_next: true }).collect()
    }

    fn to_track(playing: &Playing, index: usize, sources: usize) -> Track {
        Track {
            app: playing.app.app_id(),
            title: playing.title.clone(),
            artist: playing.artist.clone(),
            cover: None,
            playing: playing.playing,
            position: playing.position,
            duration: playing.duration,
            at: Instant::now(),
            can_next: true,
            can_prev: true,
            can_seek: playing.duration > 0.0,
            source: Some(index),
            sources,
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Control {
        Toggle,
        Play,
        Pause,
        Next,
        Prev,
        Seek(f64),
    }

    fn applescript(app: AppKind, control: Control) -> Option<String> {
        let action = match control {
            Control::Toggle => "playpause".to_string(),
            Control::Play => "play".to_string(),
            Control::Pause => "pause".to_string(),
            Control::Next => "next track".to_string(),
            Control::Prev => "previous track".to_string(),
            Control::Seek(position) => {
                if !position.is_finite() {
                    return None;
                }
                format!("set player position to {:.3}", position.max(0.0))
            }
        };
        Some(format!("tell application \"{}\" to {action}", app.label()))
    }

    fn send_control(app: AppKind, control: Control) {
        if let Some(script) = applescript(app, control) {
            let _ = output("osascript", &["-e", &script]);
        }
    }

    fn control_for(command: Cmd) -> Option<Control> {
        match command {
            Cmd::Toggle => Some(Control::Toggle),
            Cmd::Next => Some(Control::Next),
            Cmd::Prev => Some(Control::Prev),
            Cmd::Seek(position) => Some(Control::Seek(position)),
            Cmd::Preview(_, Button::Previous) => Some(Control::Prev),
            Cmd::Preview(_, Button::Play) => Some(Control::Play),
            Cmd::Preview(_, Button::Pause) => Some(Control::Pause),
            Cmd::Preview(_, Button::Next) => Some(Control::Next),
            _ => None,
        }
    }

    pub(super) fn start(post: Post<Option<Track>>, post_players: Post<Vec<Player>>) -> Sender<Cmd> {
        let (tx, rx) = channel();
        post(None);
        post_players(Vec::new());
        crate::util::thread("media", move || {
            let mut selected: Option<AppKind> = None;
            let mut current: Vec<Playing> = Vec::new();
            let mut current_index: Option<usize> = None;
            let mut last_track: Option<Track> = None;
            let mut last_players: Vec<Player> = Vec::new();
            let mut next_poll = Instant::now();
            loop {
                if Instant::now() >= next_poll {
                    current = poll_playing().unwrap_or_default();
                    let quiet = QUIET.lock().map(|slot| slot.clone()).unwrap_or_default();
                    current_index = pick(&current, selected, &quiet);
                    if let Some(index) = current_index {
                        selected = Some(current[index].app);
                    }
                    let players = to_players(&current);
                    if players != last_players {
                        last_players = players.clone();
                        post_players(players);
                    }
                    let track = current_index.map(|index| to_track(&current[index], index, current.len()));
                    if track != last_track {
                        last_track = track.clone();
                        post(track);
                    }
                    next_poll = Instant::now() + POLL;
                }
                let wait = next_poll.saturating_duration_since(Instant::now());
                let command = match rx.recv_timeout(wait) {
                    Ok(command) => command,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                match command {
                    Cmd::Source(index) => {
                        if let Some(playing) = current.get(index) {
                            selected = Some(playing.app);
                        }
                        next_poll = Instant::now() + SETTLE;
                    }
                    Cmd::Sessions | Cmd::Changed | Cmd::Song | Cmd::Players => {
                        next_poll = Instant::now();
                    }
                    Cmd::Toggle | Cmd::Next | Cmd::Prev | Cmd::Seek(_) => {
                        if let Some(index) = current_index {
                            if let Some(control) = control_for(command) {
                                send_control(current[index].app, control);
                                next_poll = Instant::now() + SETTLE;
                            }
                        }
                    }
                    Cmd::Preview(key, _) => {
                        if let (Some(app), Some(control)) = (AppKind::from_key(key), control_for(command)) {
                            if current.iter().any(|playing| playing.app == app) {
                                send_control(app, control);
                                next_poll = Instant::now() + SETTLE;
                            }
                        }
                    }
                }
            }
        });
        tx
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reports_are_parsed_from_jxa_output() {
            let text = r#"[
                {"app":"Music","playing":true,"hasTrack":true,"title":"Northern Lights","artist":"The Quiet Hours","position":12.5,"duration":214.0},
                {"app":"Spotify","playing":false,"hasTrack":true,"title":"  Slow Song  ","artist":"Someone","position":-3,"duration":180.2},
                {"app":"Music","playing":false,"hasTrack":false},
                {"app":"Unknown","playing":true,"hasTrack":true,"title":"Ignored","artist":"","position":0,"duration":1}
            ]"#;
            assert_eq!(
                parse_report(text),
                Some(vec![
                    Playing { app: AppKind::Music, title: "Northern Lights".into(), artist: "The Quiet Hours".into(), playing: true, position: 12.5, duration: 214.0 },
                    Playing { app: AppKind::Spotify, title: "Slow Song".into(), artist: "Someone".into(), playing: false, position: 0.0, duration: 180.2 },
                ])
            );
        }

        #[test]
        fn malformed_reports_are_rejected() {
            assert_eq!(parse_report("not json"), None);
            assert_eq!(parse_report("{\"app\":\"Music\"}"), None);
            assert_eq!(parse_report("[42]"), None);
            assert_eq!(parse_report("[]"), Some(Vec::new()));
            assert_eq!(parse_report(r#"[{"app":"Music","hasTrack":true,"title":"  "}]"#), Some(Vec::new()));
        }

        #[test]
        fn quiet_players_yield_to_playing_ones() {
            let music = |playing| Playing { app: AppKind::Music, title: "A".into(), artist: String::new(), playing, position: 0.0, duration: 1.0 };
            let spotify = |playing| Playing { app: AppKind::Spotify, title: "B".into(), artist: String::new(), playing, position: 0.0, duration: 1.0 };
            let quiet = ["Music".to_string()];
            let both = [music(true), spotify(true)];
            assert_eq!(pick(&both, None, &[]), Some(0));
            assert_eq!(pick(&both, None, &quiet), Some(1));
            assert_eq!(pick(&both, Some(AppKind::Music), &quiet), Some(1));
            assert_eq!(pick(&[music(false), spotify(false)], Some(AppKind::Music), &quiet), Some(0));
            assert_eq!(pick(&[music(true), spotify(false)], Some(AppKind::Spotify), &[]), Some(1));
            assert_eq!(pick(&[], None, &[]), None);
        }

        #[test]
        fn controls_are_sent_to_the_named_app() {
            assert_eq!(applescript(AppKind::Music, Control::Toggle).as_deref(), Some("tell application \"Music\" to playpause"));
            assert_eq!(applescript(AppKind::Spotify, Control::Next).as_deref(), Some("tell application \"Spotify\" to next track"));
            assert_eq!(applescript(AppKind::Spotify, Control::Prev).as_deref(), Some("tell application \"Spotify\" to previous track"));
            assert_eq!(applescript(AppKind::Music, Control::Seek(12.3456)).as_deref(), Some("tell application \"Music\" to set player position to 12.346"));
            assert_eq!(applescript(AppKind::Music, Control::Seek(-1.0)).as_deref(), Some("tell application \"Music\" to set player position to 0.000"));
            assert_eq!(applescript(AppKind::Music, Control::Seek(f64::NAN)), None);
            assert_eq!(applescript(AppKind::Music, Control::Pause).as_deref(), Some("tell application \"Music\" to pause"));
        }

        #[test]
        fn query_script_only_names_running_apps() {
            let script = query_script(&[AppKind::Spotify]);
            assert!(script.contains("var names = ['Spotify'];"));
            assert!(!script.contains("__NAMES__"));
        }

        #[test]
        fn tracks_carry_source_and_capabilities() {
            let playing = Playing { app: AppKind::Music, title: "Song".into(), artist: "Artist".into(), playing: true, position: 5.0, duration: 0.0 };
            let track = to_track(&playing, 0, 2);
            assert_eq!((track.title.as_str(), track.source, track.sources), ("Song", Some(0), 2));
            assert!(track.can_next && track.can_prev && !track.can_seek && track.cover.is_none());
        }
    }
}

pub fn start(post: Post<Option<Track>>, post_players: Post<Vec<Player>>) -> Sender<Cmd> {
    #[cfg(target_os = "macos")]
    {
        mac::start(post, post_players)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let (tx, rx) = channel();
        post(None);
        post_players(Vec::new());
        crate::util::thread("media", move || {
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    Cmd::Sessions | Cmd::Changed | Cmd::Song => post(None),
                    Cmd::Players => post_players(Vec::new()),
                    _ => {}
                }
            }
        });
        tx
    }
}
