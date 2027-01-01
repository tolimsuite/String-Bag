use crate::icons;
use crate::layout;
use crate::search;
use crate::state::{Act, Display, Field, Slide, State, What};
use crate::ui::Ctx;
use smooth_compose::Gfx;
use smooth_core::color::Color;
use smooth_core::config::{AppsAs, Config, Theme};
use smooth_core::edit::{Move, TextBox};
use smooth_platform as os;
use smooth_platform::clipboard::{self, Clip};
use smooth_platform::util::Monitor;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

fn layout_islands(st: &State, gfx: &Gfx, monitor: isize, screen: (f32, f32)) -> Vec<(smooth_core::config::Island, smooth_core::Rect)> {
    let mut ctx = Ctx { apps: 10, monitor, w: screen.0, h: screen.1 };
    layout::islands(st, &gfx.shared, &mut ctx, None)
}

fn data(name: &str) -> PathBuf {
    os::util::data_dir().join(name)
}

pub fn load_state(gfx: &Gfx) -> State {
    let _ = std::fs::create_dir_all(os::util::data_dir());
    let cfg = Config::load(&data("config.toml"));
    let look = os::util::system_look();
    let mut st = State::new(cfg, look);
    st.user = os::util::user_name();
    st.todos = smooth_core::store::load(&data("todos.json"));
    st.own = smooth_core::store::load(&data("events.json"));
    st.stash = smooth_core::store::load_with(&data("stash.json"), os::vault::unseal);
    st.stash.most = Some(st.cfg.feeds.remember);
    st.screen = smooth_core::store::load(&data("screen.json"));
    st.habits = smooth_core::store::load(&data("habits.json"));
    st.contrast = os::util::contrast();
    st.battery = os::power::battery();
    apply_look(&mut st, gfx);
    refresh_apps(&mut st);
    st
}

pub fn apply_look(st: &mut State, gfx: &Gfx) {
    let sys = st.look;
    smooth_core::i18n::set_language(smooth_core::i18n::resolve(&st.cfg.general.language, sys.language));
    smooth_core::i18n::set_typed(&os::util::typed_languages());
    let zero = os::util::zero_digit(smooth_core::i18n::language_code()).unwrap_or(smooth_core::i18n::zero());
    gfx.shared.set_locale(smooth_core::i18n::tag(), zero);
    st.week = os::util::first_day();
    st.rtl = smooth_core::i18n::rtl();
    let dark = match st.cfg.look.theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::Auto => sys.dark,
    };
    let accent = match st.cfg.look.accent.as_str() {
        "windows" => sys.accent.map(|c| smooth_core::color::readable(smooth_core::color::rgb(c))),
        c => Color::parse(c).map(|c| if dark { smooth_core::color::readable(c) } else { c }),
    };
    let accent = accent.unwrap_or(st.accent);
    st.colour(dark, accent);
    icons::LIGHT.store(!st.pal.dark, Relaxed);
    icons::ROUND.store(st.cfg.bar.round_icons, Relaxed);
    gfx.shared.set_family(&st.cfg.look.font);
}

fn shared_names(st: &State) -> Vec<&str> {
    st.apps.iter().map(|a| if a.shared { a.name.as_str() } else { "" }).collect()
}

pub fn refresh_apps(st: &mut State) {
    let mut list = os::apps::installed();
    let search = &st.cfg.search;
    if search.folders && search.apps_as == AppsAs::List {
        os::apps::sort_into_folders(&mut list);
    }
    list.sort_by_cached_key(|a| smooth_core::search::plain(&a.name));
    let pins = os::apps::taskbar_pins();
    st.taskbar_pins = pins.iter().map(|p| p.id.clone()).collect();
    st.shortcuts = pins;
    let first = st.apps.is_empty();
    st.apps = list;
    if first {
        smooth_core::tasks::pins_first(&mut st.order, &st.taskbar_pins);
    }
}

pub fn refresh_windows(st: &mut State, lister: &os::wins::Lister) -> bool {
    let all = lister.list(false);
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let shared = shared_names(st);
    let pins = st.pins().to_vec();
    let mut owner = HashMap::new();
    for (w, _) in &all {
        let was = st.owner.get(&w.hwnd).map_or("", |o| o);
        let own = smooth_core::tasks::own_shortcut(&w.aumid, &st.shortcuts, &apps).map(str::to_string);
        let id = own.unwrap_or_else(|| {
            let app = match smooth_core::tasks::match_window(&w.aumid, &w.exe, &w.title, was, &apps, &shared) {
                Some(i) => apps[i].0,
                None if !w.exe.is_empty() => &w.exe,
                None => &w.aumid,
            };
            smooth_core::tasks::pinned_as(app, &pins, &st.shortcuts).to_string()
        });
        owner.insert(w.hwnd, id);
    }
    let left_out = smooth_core::tasks::left_out(all.iter().map(|(w, aside)| (owner.get(&w.hwnd).map_or("", String::as_str), *aside)));
    let list: Vec<os::wins::Win> = all.into_iter().filter(|(w, aside)| smooth_core::tasks::shown(&owner[&w.hwnd], *aside, &st.cfg.bar.always_show)).map(|w| w.0).collect();
    owner.retain(|h, _| list.iter().any(|w| w.hwnd == *h));
    let pairs: Vec<(isize, String)> = list.iter().map(|w| (w.hwnd, owner[&w.hwnd].clone())).collect();
    let tasks = smooth_core::tasks::arrange(&mut st.order, &pins, &pairs, &st.cfg.bar.hidden_apps);
    let changed = list != st.wins || owner != st.owner || tasks != st.tasks;
    let active = list.first().map_or(st.active, |w| w.hwnd);
    st.away.clear();
    st.left_out = left_out;
    st.owner = owner;
    st.tasks = tasks;
    st.wins = list;
    st.active = active;
    st.opened.retain(|h| st.owner.contains_key(h));
    for w in st.wins.iter().rev() {
        if !st.opened.contains(&w.hwnd) {
            st.opened.push(w.hwnd);
        }
    }
    changed
}

pub fn hit(spots: &[crate::ui::Spot], x: f32, y: f32) -> Option<&crate::ui::Spot> {
    spots.iter().rev().find(|s| s.r.contains(x, y))
}

#[derive(Clone, Copy, Debug)]
pub struct At {
    pub slot: crate::arrange::Slot,
    pub from: smooth_core::Rect,
    pub x: f32,
    pub y: f32,
    pub island_rect: Option<smooth_core::Rect>,
}

#[derive(Clone, Debug)]
pub struct MenuOpen {
    pub what: What,
    pub from: smooth_core::Rect,
}

pub struct Desk {
    pub gfx: Rc<Gfx>,
    pub st: State,
    pub open: Option<What>,
    pub panel_from: Option<smooth_core::Rect>,
    pub menu: Option<MenuOpen>,
    pub tip: Option<(String, smooth_core::Rect)>,
    pub tip_due: Option<Instant>,
    pub soft: bool,
    pub opened: Option<((f32, f32), Instant)>,
    pub scroll: f32,
    pub work_size: (f32, f32),
    pub scrolls: HashMap<crate::arrange::Slot, f32>,
    pub quit: bool,
    pub persist: bool,
    pub media_tx: Option<std::sync::mpsc::Sender<os::media::Cmd>>,
    pub audio_tx: Option<std::sync::mpsc::Sender<os::audio::Cmd>>,
    pub light_tx: Option<std::sync::mpsc::Sender<os::power::Cmd>>,
}

impl Desk {
    pub fn new(gfx: Rc<Gfx>, monitor: &Monitor) -> Self {
        let mut st = load_state(&gfx);
        st.monitor = monitor.id;
        st.main = monitor.id;
        st.bars = vec![monitor.id];
        st.displays = Display::list(&os::util::monitors(), &os::util::monitor_names());
        Desk {
            gfx,
            st,
            open: None,
            panel_from: None,
            menu: None,
            tip: None,
            tip_due: None,
            soft: false,
            opened: None,
            scroll: 0.0,
            work_size: (monitor.w as f32, monitor.h as f32),
            scrolls: HashMap::new(),
            quit: false,
            persist: true,
            media_tx: None,
            audio_tx: None,
            light_tx: None,
        }
    }

    pub fn slot_for(&self, what: &What) -> crate::arrange::Slot {
        if matches!(what, What::StartFolder(_)) {
            return crate::arrange::Slot::Sheet;
        }
        match crate::arrange::grows_from(&self.st, what) {
            Some(i) => crate::arrange::Slot::Bar(i),
            None if crate::arrange::in_the_middle(what) => crate::arrange::Slot::Sheet,
            None => crate::arrange::Slot::Pop,
        }
    }

    pub fn main_slot(&self) -> Option<crate::arrange::Slot> {
        self.open.as_ref().map(|w| self.slot_for(w))
    }

    pub fn is_open(&self, w: &What) -> bool {
        self.open.as_ref().is_some_and(|open| open == w || matches!((open, w), (What::Quick(_), What::Quick(_))))
    }

    fn close_folder_only(&mut self) {
        self.st.start_folder = None;
        self.st.field = if self.open.as_ref().is_some_and(|w| *w == What::Start) { Some(Field::Search) } else { None };
        self.st.drafts.remove(&Field::FolderName);
    }

    pub fn close_menu(&mut self) {
        self.menu = None;
    }

    pub fn close(&mut self) {
        self.open = None;
        self.panel_from = None;
        self.menu = None;
        self.tip = None;
        self.tip_due = None;
        self.scroll = 0.0;
        self.scrolls.clear();
        self.st.field = None;
        self.st.start_folder = None;
        self.st.wifi_ask = None;
        self.st.wifi_open = None;
        self.soft = false;
        self.opened = None;
    }

    fn prepare(&mut self, w: &What) {
        self.st.mixer = false;
        match w {
            What::Start => {
                self.st.start_folder = None;
                self.st.drafts.insert(Field::Search, TextBox::default());
                self.st.results.clear();
                self.st.selected = 0;
                self.st.open_folders.clear();
                self.st.field = Some(Field::Search);
            }
            What::Home | What::Calendar => {
                if !self.st.cfg.home.media && self.st.tab == crate::state::Tab::Lyrics {
                    self.st.tab = crate::state::Tab::Stash;
                }
                self.st.day = self.st.today();
                self.st.unfolded = None;
                self.st.now = os::util::local_now();
            }
            What::Weather => self.st.forecast = 0,
            What::Settings(_) => {
                self.st.drafts.remove(&Field::Find);
                let c = &self.st.cfg;
                for (f, t) in [(Field::Name, &c.general.name), (Field::Words, &c.pill.words), (Field::Engine, &c.search.own), (Field::Github, &c.feeds.github)] {
                    self.st.drafts.insert(f, TextBox::new(t));
                }
            }
            What::Quick(crate::state::Quick::Main) => {
                self.st.all_dark = os::util::all_dark();
                self.st.night = os::night::get();
                if let Some(tx) = &self.audio_tx {
                    let _ = tx.send(os::audio::Cmd::Refresh);
                }
            }
            _ => {}
        }
    }

    pub fn show_at(&mut self, what: What, from: Option<smooth_core::Rect>, soft: bool, monitor: isize) {
        let fresh = self.open.as_ref() != Some(&what);
        self.open = Some(what.clone());
        self.panel_from = from;
        self.soft = soft;
        self.tip = None;
        self.tip_due = None;
        self.st.monitor = monitor;
        self.st.field = None;
        if fresh || matches!(what, What::Settings(_)) {
            self.prepare(&what);
        }
        let slot = self.slot_for(&what);
        self.scrolls.insert(slot, 0.0);
        self.scroll = 0.0;
        if let Some(What::Windows(id)) = &self.open {
            let id = id.clone();
            self.st.results = search::results(&self.st, "").into_iter().filter(|_| id.is_empty()).collect();
        }
        if matches!(what, What::Settings(_)) {
            self.st.drafts.entry(Field::Find).or_default();
        }
        if what == What::Start {
            self.st.field = Some(Field::Search);
        }
    }

    pub fn open_menu(&mut self, what: What, x: f32, y: f32) {
        if let What::Menu(crate::state::Menu::App(id) | crate::state::Menu::One(id, _)) = &what {
            self.st.jumps = if self.st.cfg.bar.jumps { os::jumps::read(id) } else { Vec::new() };
        }
        self.tip = None;
        self.tip_due = None;
        self.menu = Some(MenuOpen { what, from: smooth_core::rect(x, y, 0.0, 0.0) });
    }

    pub fn show_folder(&mut self, id: Option<u32>) {
        self.st.start_folder = id;
        self.st.field = if id.is_none() { Some(Field::Search) } else { None };
        self.tip = None;
        self.tip_due = None;
        self.scrolls.insert(crate::arrange::Slot::Sheet, 0.0);
    }

    fn arrange_pins(&mut self, f: impl FnOnce(&mut smooth_core::start::StartPins)) {
        let mut pins = self.st.start_pins();
        f(&mut pins);
        let close_missing = self.st.start_folder.is_some() && {
            let folder = self.st.start_folder;
            !pins.0.iter().any(|p| matches!(p, smooth_core::start::Pin::Folder(fd) if Some(fd.id) == folder))
        };
        self.cfg_set(|c| c.bar.start_pins = Some(pins));
        if close_missing {
            self.close_folder_only();
        }
    }

    fn cfg_set(&mut self, f: impl FnOnce(&mut smooth_core::config::Config)) {
        f(&mut self.st.cfg);
        self.after_config();
    }

    fn after_config(&mut self) {
        apply_look(&mut self.st, &self.gfx);
        if self.persist {
            if let Err(e) = self.st.cfg.save(&data("config.toml")) {
                eprintln!("could not save settings: {e}");
            }
        }
        self.st.all_dark = os::util::all_dark();
    }

    pub fn apply(&mut self, act: Act) {
        let at = At { slot: self.main_slot().unwrap_or(crate::arrange::Slot::Pop), from: smooth_core::rect(0.0, 0.0, 0.0, 0.0), x: 0.0, y: 0.0, island_rect: None };
        self.apply_at(act, at);
    }

    pub fn apply_at(&mut self, act: Act, at: At) {
        let chosen = at.slot == crate::arrange::Slot::Menu;
        if chosen {
            self.close_menu();
        }
        match act {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                let mut point = (at.x, at.y);
                if let crate::arrange::Slot::Bar(i) = at.slot {
                    let close_other = self.open.as_ref().is_some_and(|p| crate::arrange::grows_from(&self.st, p) != Some(i));
                    if close_other {
                        self.close();
                        let places = layout_islands(&self.st, &self.gfx, self.st.monitor, self.work_size);
                        if let Some((was, now)) = at.island_rect.zip(places.iter().find(|p| p.0 == i).map(|p| p.1)) {
                            point = layout::follow_island(self.st.cfg.bar.edge, point, was, now);
                        }
                    }
                }
                self.open_menu(What::Menu(m), point.0, point.1);
            }
            Act::Open(What::Shot) => self.show_at(What::Shot, Some(at.from), true, self.st.monitor),
            Act::Open(w) => {
                let from = if matches!(w, What::Windows(_)) { Some(at.from) } else { None };
                self.show_at(w, from, false, self.st.monitor);
            }
            Act::Toggle(w) => {
                if self.is_open(&w) && !self.soft {
                    self.close();
                } else {
                    let from = if crate::arrange::floats(&self.st, &w) || matches!(w, What::Widget(smooth_core::config::Island::Apps)) { Some(at.from) } else { None };
                    self.show_at(w, from, false, self.st.monitor);
                }
            }
            Act::Close => self.close(),
            Act::Quit => self.quit = true,
            Act::Set(change) => {
                self.cfg_set(|c| change(c));
            }
            Act::Tab(tab) => {
                self.st.tab = tab;
                if !matches!(self.open, Some(What::Home | What::Player)) {
                    self.show_at(What::Home, None, false, self.st.monitor);
                }
            }
            Act::Field(f) => {
                self.st.field = Some(f);
                self.st.drafts.entry(f).or_default();
            }
            Act::Month => self.st.month = !self.st.month,
            Act::Day(day) => self.st.day = day,
            Act::Forecast(i) => self.st.forecast = i,
            Act::AppFolder(name) => {
                if !self.st.open_folders.remove(&name) {
                    self.st.open_folders.insert(name);
                }
            }
            Act::StartTile(smooth_core::start::Tile::App(id)) => {
                self.close();
                let _ = os::apps::launch(&id, false);
            }
            Act::StartTile(smooth_core::start::Tile::Folder(id)) => self.show_folder(Some(id)),
            Act::EditFolder(id) => {
                self.show_folder(Some(id));
                if let Some(f) = self.st.start_folder() {
                    let mut name = TextBox::new(&f.name);
                    name.select_all();
                    self.st.drafts.insert(Field::FolderName, name);
                    self.st.field = Some(Field::FolderName);
                }
            }
            Act::StartPin(id, on) => self.arrange_pins(|p| p.set_pin(&id, on)),
            Act::Ungroup(id) => self.arrange_pins(|p| p.ungroup(id)),
            Act::Group(app, with) => self.arrange_pins(|p| {
                p.group(&smooth_core::start::Tile::App(app), &with, smooth_core::i18n::tr("New folder"));
            }),
            Act::MoveOut(id, app) => self.arrange_pins(|p| {
                p.move_out(id, &app);
            }),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id.clone());
                }
                let profile = self.st.profile(&id).cloned();
                self.cfg_set(|c| {
                    c.bar.pins = Some(v);
                    c.bar.hidden_apps.retain(|h| *h != id);
                    if let Some(p) = profile {
                        c.bar.profiles.insert(id, p);
                    }
                });
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.cfg_set(|c| c.bar.pins = Some(v));
            }
            Act::HideApp(id) => {
                let profile = self.st.profile(&id).cloned();
                self.cfg_set(|c| {
                    if !c.bar.hidden_apps.contains(&id) {
                        c.bar.hidden_apps.push(id.clone());
                    }
                    if let Some(p) = profile {
                        c.bar.profiles.insert(id, p);
                    }
                });
            }
            Act::ResetIcon(id) => self.cfg_set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                let hwnds: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.hwnd).collect();
                for h in hwnds {
                    os::wins::close(h);
                }
            }
            Act::Letter(c) => {
                let letter = c.to_ascii_uppercase();
                self.st.draft(Field::Search);
                if let Some(letter) = letter.to_lowercase().next() {
                    self.type_text(&letter.to_string());
                }
            }
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    let typed = self.st.draft(Field::Search).to_string();
                    if let Some(what) = crate::search::habit(&h) {
                        self.st.habits.learn(&typed, what, os::util::now());
                    }
                    self.st.drafts.insert(Field::Search, TextBox::new(""));
                    self.st.results.clear();
                    let keeps = matches!(h.act, Act::Open(_) | Act::Toggle(_));
                    self.apply_at(h.act, at);
                    if !keeps {
                        self.close();
                    }
                }
            }
            Act::Launch(id) => {
                self.close();
                let _ = os::apps::launch(&id, false);
            }
            Act::App(id) => {
                let _ = os::apps::launch(&id, false);
                self.close();
            }
            Act::Admin(id) => {
                self.close();
                let _ = os::apps::launch(&id, true);
            }
            Act::Windows(id) => self.show_at(What::Windows(id), Some(at.from), false, self.st.monitor),
            Act::One(_, hwnd) | Act::Window(hwnd) => {
                os::wins::activate(hwnd);
                self.close();
            }
            Act::CloseWindow(hwnd) => {
                os::wins::close(hwnd);
            }
            Act::NewWindow(id) => {
                self.close();
                let _ = os::apps::launch(&id, false);
            }
            Act::Url(target) => {
                if target.starts_with("http://") || target.starts_with("https://") || std::path::Path::new(&target).exists() {
                    let _ = os::util::open(&target);
                }
            }
            Act::Reveal(path) => os::util::reveal(&path),
            Act::Copy(text) => {
                let _ = clipboard::write(clipboard::owner(), &Clip::Text(text));
            }
            Act::CopyCode => {
                if let Some(code) = &self.st.code {
                    let _ = clipboard::write(clipboard::owner(), &Clip::Text(code.digits.clone()));
                }
            }
            Act::Media(c) => {
                if c == os::media::Cmd::Toggle {
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                    }
                }
                if let Some(tx) = &self.media_tx {
                    let _ = tx.send(c);
                }
            }
            Act::Seek(to) => {
                if let Some(t) = self.st.track.as_mut().filter(|t| t.can_seek) {
                    (t.position, t.at) = (to, Instant::now());
                }
                if let Some(tx) = &self.media_tx {
                    let _ = tx.send(os::media::Cmd::Seek(to));
                }
            }
            Act::Timer(s) => self.st.timer = Some(crate::state::Timer::new(s, false)),
            Act::Focus => self.st.timer = Some(crate::state::Timer::new(self.st.cfg.home.focus_minutes * 60, true)),
            Act::Stopwatch => self.st.timer = Some(crate::state::Timer::up(Duration::ZERO)),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    if t.paused.is_some() {
                        t.go_on();
                    } else {
                        t.paused = Some(t.left());
                    }
                }
            }
            Act::TimerStop => self.st.timer = None,
            Act::Night(on) => {
                self.st.night = Some(on);
                os::night::switch(on);
            }
            Act::AllDark(on) => {
                self.st.all_dark = on;
            }
            Act::Mute => {
                self.st.sound.muted = !self.st.sound.muted;
                if let Some(tx) = &self.audio_tx {
                    let _ = tx.send(os::audio::Cmd::ToggleMute);
                }
            }
            Act::Sort(sort) => self.st.sort = sort,
            Act::NoteDismiss(id) => self.dismiss_note(id),
            _ => {}
        }
    }

    fn dismiss_note(&mut self, id: u32) {
        self.st.notes.retain(|n| n.id != id);
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
    }

    pub fn slide(&mut self, s: &Slide, r: smooth_core::Rect, x: f32) {
        let leftward = self.st.rtl && !matches!(s, Slide::Seek);
        let x = if leftward { r.x + r.right() - x } else { x };
        let thick = r.h > 26.0;
        let v = if thick { (x - r.x - r.h / 2.0) / (r.w - r.h).max(1.0) } else { (x - r.x) / r.w.max(1.0) };
        self.slide_to(s, v.clamp(0.0, 1.0));
    }

    pub fn slide_to(&mut self, s: &Slide, v: f32) {
        use smooth_core::config::Bar;
        match s {
            Slide::Volume => {
                self.st.sound.volume = v;
                self.st.sound.muted = false;
                if let Some(tx) = &self.audio_tx {
                    let _ = tx.send(os::audio::Cmd::Volume(v));
                }
            }
            Slide::Seek => {
                if let Some(t) = &mut self.st.track {
                    (t.position, t.at) = (t.duration * v as f64, Instant::now());
                }
            }
            Slide::Brightness(m) => {
                let all = self.st.cfg.quick.all_screens;
                let ids: Vec<isize> = self.st.screens.iter().filter(|x| all || x.monitor == *m).map(|x| x.monitor).collect();
                for x in self.st.screens.iter_mut().filter(|x| all || x.monitor == *m) {
                    x.level = v;
                }
                if let Some(tx) = &self.light_tx {
                    for id in ids {
                        let _ = tx.send(os::power::Cmd::Set(id, v));
                    }
                }
            }
            Slide::Distance => self.cfg_set(|c| c.bar.distance = (Bar::DISTANCE_MAX * v).round()),
            Slide::Size => {
                let size = smooth_core::config::General::size_at(v);
                self.st.size = Some(size);
                self.cfg_set(|c| c.general.size = size);
            }
            Slide::Tint => self.cfg_set(|c| c.look.tint = 0.3 + 0.65 * v),
            Slide::Growth => self.cfg_set(|c| c.bar.growth = ((Bar::GROWTH_MIN + (Bar::GROWTH_MAX - Bar::GROWTH_MIN) * v) * 20.0).round() / 20.0),
            Slide::Recent => self.cfg_set(|c| c.bar.recent = (Bar::RECENT_MAX as f32 * v).round() as u8),
            Slide::Shadows => self.cfg_set(|c| c.look.shadows = (v * 20.0).round() * 5.0),
            Slide::Corners => self.cfg_set(|c| c.look.corners = (v * 20.0).round() * 5.0),
            Slide::IconSize => self.cfg_set(|c| c.bar.icon_size = (Bar::ICON_SIZE_MIN + (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN) * v).round()),
            Slide::App(_) => {}
        }
    }

    pub fn escape(&mut self) -> bool {
        if let Some(f) = self.st.field {
            if matches!(f, Field::Search | Field::Filter | Field::Clips | Field::Find) && !self.st.draft(f).is_empty() {
                self.st.drafts.insert(f, TextBox::default());
                self.edited(f);
                return true;
            }
            if f == Field::WifiPassword {
                self.st.field = None;
                self.st.wifi_open = None;
                self.st.drafts.remove(&Field::WifiPassword);
                return true;
            }
        }
        let any = self.open.is_some() || self.menu.is_some() || self.st.start_folder.is_some() || self.tip.is_some();
        if any {
            self.close();
        }
        any
    }

    pub fn type_text(&mut self, text: &str) {
        let Some(field) = self.st.field else { return };
        self.st.drafts.entry(field).or_default().insert(text);
        self.edited(field);
    }

    pub fn backspace(&mut self) {
        let Some(field) = self.st.field else { return };
        self.st.drafts.entry(field).or_default().delete(Move::Left);
        self.edited(field);
    }

    fn edited(&mut self, field: Field) {
        if field == Field::Search {
            let query = self.st.draft(Field::Search).to_string();
            self.st.results = search::results(&self.st, &query);
            self.st.selected = 0;
        }
    }

    fn submit(&mut self, field: Field) {
        if field != Field::Search {
            return;
        }
        let query = self.st.draft(Field::Search).trim().to_string();
        if query.is_empty() {
            return;
        }
        let Some(hit) = self.st.results.get(self.st.selected).cloned() else {
            return;
        };
        let act = hit.act;
        self.st.drafts.insert(Field::Search, TextBox::new(""));
        self.st.results.clear();
        let keeps = matches!(act, Act::Open(_) | Act::Toggle(_));
        self.apply(act);
        if !keeps {
            self.close();
        }
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        smooth_core::store::finish_writing();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::{Edge, Island};

    fn desk() -> Desk {
        let gfx = Gfx::new().unwrap();
        let monitor = Monitor { id: 1, name: "test".into(), x: 0, y: 0, w: 1440, h: 900, scale: 1.0, primary: true };
        let mut d = Desk::new(gfx, &monitor);
        d.st.field = None;
        d.persist = false;
        d
    }

    #[test]
    fn opening_and_toggling_panels_switches_and_closes() {
        let mut d = desk();
        d.apply(Act::Open(What::Settings(crate::state::Page::General)));
        assert_eq!(d.open, Some(What::Settings(crate::state::Page::General)));
        d.apply(Act::Open(What::Home));
        assert_eq!(d.open, Some(What::Home));
        d.apply(Act::Close);
        assert_eq!(d.open, None);
        d.apply(Act::Toggle(What::Home));
        assert_eq!(d.open, Some(What::Home));
        d.apply(Act::Toggle(What::Home));
        assert_eq!(d.open, None);
    }

    #[test]
    fn quit_and_settings_changes_are_applied() {
        let mut d = desk();
        d.apply(Act::Set(Rc::new(|c: &mut Config| c.bar.edge = Edge::Top)));
        assert_eq!(d.st.cfg.bar.edge, Edge::Top);
        d.apply(Act::Quit);
        assert!(d.quit);
    }

    #[test]
    fn typing_filters_search_results_and_backspace_removes_a_character() {
        let mut d = desk();
        d.apply(Act::Toggle(What::Start));
        assert_eq!(d.st.field, Some(Field::Search));
        d.type_text("abc");
        assert_eq!(d.st.draft(Field::Search), "abc");
        d.backspace();
        assert_eq!(d.st.draft(Field::Search), "ab");
        d.apply(Act::Close);
        assert_eq!(d.open, None);
        assert_eq!(d.st.field, None);
    }

    #[test]
    fn painting_the_bar_yields_pixels_and_hit_spots() {
        let d = desk();
        let frame = crate::render::Frame { list: &[], open: None, screen: (1440.0, 900.0), scale: 1.0, scroll: 0.0, hover: None, background: true, pointer: None };
        let scene = crate::render::paint(&d.gfx, &d.st, frame).unwrap();
        assert_eq!(scene.w, 1440);
        assert!(scene.h > 60 && scene.h < 400, "{}", scene.h);
        assert_eq!(scene.pixels.len(), (scene.w * scene.h * 4) as usize);
        assert!(scene.spots.iter().any(|s| matches!(s.act, Act::Toggle(What::Home))));
        let spot = &scene.spots[0];
        let found = hit(&scene.spots, spot.r.x + 1.0, spot.r.y + 1.0);
        assert_eq!(found.map(|s| s.label.as_str()), Some(spot.label.as_str()));
    }

    #[allow(dead_code)]
    fn layered_pixels(layers: &crate::render::Layers) -> Vec<u8> {
        let mut out = vec![0u8; (layers.w * layers.h * 4) as usize];
        if let Some(back) = &layers.bar_backing {
            crate::portable::compose::blit_over(&mut out, layers.w, layers.h, &back.pixels, back.w, back.h, back.px, back.py);
        }
        for s in &layers.surfaces {
            crate::portable::compose::blit_over(&mut out, layers.w, layers.h, &s.full.pixels, s.full.w, s.full.h, s.full.px, s.full.py);
        }
        out
    }

    fn scene_frame<'a>(open: Option<&'a crate::arrange::Panel>, scrolls: &'a std::collections::HashMap<crate::arrange::Slot, f32>, scale: f32) -> crate::render::SceneFrame<'a> {
        crate::render::SceneFrame { open, menu: None, tip: None, screen: (1440.0, 900.0), scale, scrolls, folder_icon: None, prev_islands: Vec::new(), status_quick_x: None }
    }

    #[test]
    fn layered_painting_keeps_every_panel_surface_and_full_bitmap_consistent() {
        use crate::arrange::Slot;
        for scale in [1.0, 2.0] {
            let mut d = desk();
            d.st.cfg.bar.floating_panels = false;
            for (open, slot, owner) in [
                (None, None, None),
                (Some(What::Settings(crate::state::Page::General)), Some(Slot::Sheet), None),
                (Some(What::Start), Some(Slot::Bar(smooth_core::config::Island::Pill)), Some(smooth_core::config::Island::Pill)),
                (Some(What::Home), Some(Slot::Bar(smooth_core::config::Island::Pill)), Some(smooth_core::config::Island::Pill)),
                (Some(What::Widget(smooth_core::config::Island::Boost)), Some(Slot::Bar(smooth_core::config::Island::Boost)), Some(smooth_core::config::Island::Boost)),
            ] {
                d.open = open.clone();
                d.st.start_folder = None;
                let panel = open.as_ref().map(|w| crate::arrange::Panel { what: w.clone(), monitor: d.st.monitor, from: smooth_core::rect(600.0, 830.0, 120.0, 46.0) });
                let scrolls = std::collections::HashMap::new();
                let layers = crate::render::paint_layers(&d.gfx, &d.st, scene_frame(panel.as_ref(), &scrolls, scale)).unwrap();
                assert_eq!((layers.w, layers.h), ((1440.0 * scale) as u32, (900.0 * scale) as u32));
                if let Some(slot) = slot {
                    let found = layers.surfaces.iter().find(|l| l.slot == slot).expect("panel surface exists");
                    assert_eq!(found.what, open.unwrap(), "grown owner or panel slot carries the panel");
                    if let Some(o) = owner {
                        assert!(layers.surfaces.iter().all(|l| l.slot != Slot::Pop), "no separate popover for grown panel");
                        assert!(d.st.cfg.bar.zone(o).is_some());
                    }
                }
                let mut pixels = vec![0u8; (layers.w * layers.h * 4) as usize];
                if let Some(back) = &layers.bar_backing {
                    crate::portable::compose::blit_over(&mut pixels, layers.w, layers.h, &back.pixels, back.w, back.h, back.px, back.py);
                }
                for s in &layers.surfaces {
                    let mut composed = s.glass.pixels.clone();
                    assert_eq!(s.glass.w, s.chrome.w);
                    crate::portable::compose::blit_over(&mut composed, s.glass.w, s.glass.h, &s.chrome.pixels, s.chrome.w, s.chrome.h, 0, 0);
                    if let Some(b) = &s.body {
                        crate::portable::compose::blit_over(&mut composed, s.glass.w, s.glass.h, &b.pixels, b.w, b.h, 0, 0);
                    }
                    assert_eq!(composed, s.full.pixels, "full layer equals glass + chrome + body");
                    crate::portable::compose::blit_over(&mut pixels, layers.w, layers.h, &s.full.pixels, s.full.w, s.full.h, s.full.px, s.full.py);
                }
            }
        }
    }

    #[test]
    fn scrolled_start_spots_stay_inside_the_panel() {
        use crate::arrange::Slot;
        let mut d = desk();
        d.apply(Act::Open(What::Start));
        let slot = d.main_slot().unwrap_or(Slot::Bar(smooth_core::config::Island::Pill));
        let mut scrolls = std::collections::HashMap::new();
        let open_panel = crate::arrange::Panel { what: What::Start, monitor: d.st.monitor, from: smooth_core::rect(600.0, 830.0, 120.0, 46.0) };
        let first = crate::render::paint_layers(&d.gfx, &d.st, scene_frame(Some(&open_panel), &scrolls, 1.0)).unwrap();
        let target_surface = first.surfaces.iter().find(|s| s.slot == slot).unwrap();
        let (visible, total) = target_surface.scroll_extent.unwrap_or((0.0, 0.0));
        assert!(total > visible, "the test needs a scrollable Start list");
        scrolls.insert(slot, total - visible);
        let layers = crate::render::paint_layers(&d.gfx, &d.st, scene_frame(Some(&open_panel), &scrolls, 1.0)).unwrap();
        let panel = layers.surfaces.iter().find(|s| s.slot == slot).unwrap();
        let rect = panel.rect;
        assert!(!panel.spots.is_empty());
        for spot in &panel.spots {
            assert!(spot.r.x >= rect.x - 1.0 && spot.r.y >= rect.y - 1.0 && spot.r.right() <= rect.right() + 1.0 && spot.r.bottom() <= rect.bottom() + 1.0, "{:?} escapes {rect:?}", spot.r);
        }
    }

    #[test]
    fn settled_engine_composition_is_deterministic_and_draws_surfaces() {
        let mut d = desk();
        let open_panel = crate::arrange::Panel { what: What::Home, monitor: d.st.monitor, from: smooth_core::rect(600.0, 830.0, 120.0, 46.0) };
        d.open = Some(What::Home);
        let scrolls = std::collections::HashMap::new();
        let layers = crate::render::paint_layers(&d.gfx, &d.st, scene_frame(Some(&open_panel), &scrolls, 1.0)).unwrap();
        let now = Instant::now();
        let m = smooth_motion::Motion { style: smooth_motion::Style::Springy, speed: smooth_motion::Speed::Normal, reduced: false };
        let mut engine = crate::portable::surfaces::Engine::new(now);
        engine.initial_build(&d.st, &layers, m, 1.0, now, false);
        let mut full = Vec::new();
        engine.compose_full(&d.gfx, &d.st, m, &layers, &mut full, now, true);
        let mut again = Vec::new();
        engine.compose_full(&d.gfx, &d.st, m, &layers, &mut again, now, true);
        assert_eq!(full, again);
        let found = layers.surfaces.iter().find(|s| s.slot == crate::arrange::Slot::Bar(smooth_core::config::Island::Pill)).unwrap();
        assert_eq!(found.what, What::Home);
        assert_eq!(full.len(), (layers.w * layers.h * 4) as usize);
        assert!(full.as_chunks::<4>().0.iter().any(|px| px[3] > 200), "panel paints visible glass");
    }

    #[test]
    fn opening_settings_paints_a_taller_scene_with_its_controls() {
        let mut d = desk();
        d.apply(Act::Open(What::Settings(crate::state::Page::General)));
        let frame = crate::render::Frame { list: &[], open: d.open.as_ref(), screen: (1440.0, 900.0), scale: 1.0, scroll: 0.0, hover: None, background: true, pointer: None };
        let scene = crate::render::paint(&d.gfx, &d.st, frame).unwrap();
        assert_eq!(scene.w, 1440);
        assert!(scene.h > 500, "{}", scene.h);
        assert!(scene.spots.iter().any(|s| matches!(s.act, Act::Close)));
    }

    #[test]
    fn escape_clears_search_text_first_then_closes_without_quitting() {
        let mut d = desk();
        d.apply(Act::Open(What::Start));
        assert!(d.st.field == Some(Field::Search));
        assert!(d.escape(), "Escape on empty search closes Start");
        assert!(d.open.is_none() && !d.quit);
        d.apply(Act::Open(What::Start));
        d.type_text("docker");
        assert!(d.escape(), "Escape clears non-empty search first");
        assert_eq!(d.open, Some(What::Start));
        assert!(d.st.draft(Field::Search).is_empty());
        assert!(d.escape(), "second Escape closes Start");
        assert!(!d.quit);
        assert!(!d.escape(), "Escape with nothing open does nothing and never quits");
        assert!(!d.quit);
    }

    #[test]
    fn menu_opens_separately_and_item_choice_closes_menu_first() {
        use crate::arrange::Slot;
        use crate::state::Menu;
        let mut d = desk();
        d.apply(Act::Open(What::Home));
        let at_bar = At { slot: Slot::Bar(Island::Pill), from: smooth_core::rect(700.0, 1030.0, 100.0, 46.0), x: 730.0, y: 1050.0, island_rect: None };
        d.apply_at(Act::Open(What::Menu(Menu::Bar)), at_bar);
        assert!(d.menu.is_some(), "bar menu opens on menu slot");
        assert_eq!(d.open, Some(What::Home), "open Home panel is not replaced by bar menu");
        assert_eq!(d.menu.as_ref().map(|m| m.from.x), Some(730.0), "menu anchors at click x");
        assert_eq!(d.menu.as_ref().map(|m| m.from.y), Some(1050.0), "menu anchors at click y");

        let cfg_change = Act::Set(Rc::new(|c: &mut Config| c.bar.icon_size = 27.0));
        d.apply_at(cfg_change, At { slot: Slot::Menu, from: smooth_core::rect(730.0, 1050.0, 100.0, 30.0), x: 740.0, y: 1060.0, island_rect: None });
        assert!(d.menu.is_none(), "choosing a menu item closes the menu first");
        assert_eq!(d.open, Some(What::Home), "brings_nothing setting keeps parent panel open");
        assert_eq!(d.st.cfg.bar.icon_size, 27.0);
    }

    #[test]
    fn start_folder_uses_sheet_slot_and_closes_independently() {
        use crate::arrange::Slot;
        let mut d = desk();
        let mut pins = d.st.start_pins();
        let id = pins
            .0
            .iter()
            .find_map(|p| match p {
                smooth_core::start::Pin::Folder(f) => Some(f.id),
                _ => None,
            })
            .unwrap_or(901);
        pins.0.push(smooth_core::start::Pin::Folder(smooth_core::start::Folder { id, name: "Tools".into(), apps: Vec::new() }));
        d.st.cfg.bar.start_pins = Some(pins);
        d.apply(Act::Open(What::Start));
        d.apply(Act::StartTile(smooth_core::start::Tile::Folder(id)));
        assert_eq!(d.st.start_folder, Some(id));
        assert_eq!(d.open, Some(What::Start), "folder sheet stays above Start");
        assert_eq!(d.slot_for(&What::StartFolder(id)), Slot::Sheet, "StartFolder belongs to sheet slot when Start is grown");
        assert!(d.escape(), "Escape closes Start and its folder");
        assert!(!d.quit);
        assert!(d.open.is_none() && d.st.start_folder.is_none());
    }
}
