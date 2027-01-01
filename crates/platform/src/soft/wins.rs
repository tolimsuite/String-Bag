use crate::image::Pixels;
use crate::util::{self, HWND};
use crate::Post;
use smooth_core::config::Profile;
use smooth_core::layout::{land, Sides};
use smooth_core::tasks::Aside;
use smooth_core::{rect, Rect};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct Win {
    pub hwnd: isize,
    pub title: String,
    pub aumid: String,
    pub exe: String,
    pub pid: u32,
    pub minimized: bool,
    pub monitor: isize,
}

#[derive(Clone)]
struct Info {
    win: Win,
    bounds: Rect,
    onscreen: bool,
    class: String,
}

fn exe_cache() -> &'static Mutex<HashMap<u32, String>> {
    static CACHE: OnceLock<Mutex<HashMap<u32, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cached_exe(pid: u32) -> String {
    if let Ok(cache) = exe_cache().lock() {
        if let Some(path) = cache.get(&pid) {
            return path.clone();
        }
    }
    let path = util::process_path(pid).unwrap_or_default();
    if let Ok(mut cache) = exe_cache().lock() {
        cache.insert(pid, path.clone());
    }
    path
}

#[cfg(target_os = "macos")]
fn mac_windows() -> Vec<Info> {
    const SCRIPT: &str = r#"ObjC.import('CoreGraphics');
const list = ObjC.castRefToObject($.CGWindowListCopyWindowInfo(16, 0));
const raw = list ? ObjC.deepUnwrap(list) : [];
const out = raw.map(w => ({
  id: w.kCGWindowNumber,
  title: w.kCGWindowName || '',
  owner: w.kCGWindowOwnerName || '',
  pid: w.kCGWindowOwnerPID,
  onscreen: w.kCGWindowIsOnscreen ? true : false,
  layer: w.kCGWindowLayer,
  bounds: w.kCGWindowBounds
}));
JSON.stringify(out);"#;
    let Some(output) = crate::soft::common::output("osascript", &["-l", "JavaScript", "-e", SCRIPT]) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&output) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let own = std::process::id();
    let mut out = Vec::new();
    for item in items {
        let layer = item.get("layer").and_then(serde_json::Value::as_i64).unwrap_or(1);
        if layer != 0 {
            continue;
        }
        let title = item.get("title").and_then(serde_json::Value::as_str).unwrap_or_default().trim().to_string();
        if title.is_empty() {
            continue;
        }
        let id = item.get("id").and_then(serde_json::Value::as_i64).unwrap_or(0);
        let pid = item.get("pid").and_then(serde_json::Value::as_u64).unwrap_or(0) as u32;
        if id == 0 || pid == own {
            continue;
        }
        let owner = item.get("owner").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
        let bounds = item.get("bounds");
        let x = bounds.and_then(|b| b.get("X")).and_then(serde_json::Value::as_f64).unwrap_or(0.0) as f32;
        let y = bounds.and_then(|b| b.get("Y")).and_then(serde_json::Value::as_f64).unwrap_or(0.0) as f32;
        let w = bounds.and_then(|b| b.get("Width")).and_then(serde_json::Value::as_f64).unwrap_or(0.0) as f32;
        let h = bounds.and_then(|b| b.get("Height")).and_then(serde_json::Value::as_f64).unwrap_or(0.0) as f32;
        if w <= 0.0 || h <= 0.0 {
            continue;
        }
        let onscreen = item.get("onscreen").and_then(serde_json::Value::as_bool).unwrap_or(false);
        let exe = cached_exe(pid);
        let monitor = util::monitor_at((x + w / 2.0) as i32, (y + h / 2.0) as i32);
        out.push(Info { win: Win { hwnd: id as isize, title, aumid: owner.clone(), exe, pid, minimized: !onscreen, monitor }, bounds: rect(x, y, w, h), onscreen, class: owner });
    }
    out
}

#[cfg(target_os = "macos")]
fn mac_front_pid() -> Option<u32> {
    let script = "ObjC.import('AppKit'); const app = $.NSWorkspace.sharedWorkspace.frontmostApplication; app ? ObjC.unwrap(app.processIdentifier) : 0;";
    let output = crate::soft::common::output("osascript", &["-l", "JavaScript", "-e", script])?;
    output.trim().parse::<u32>().ok().filter(|pid| *pid != 0)
}

#[cfg(not(target_os = "macos"))]
fn linux_windows() -> Vec<Info> {
    let Some(output) = crate::soft::common::output("wmctrl", &["-lpGx"]) else {
        return Vec::new();
    };
    let own = std::process::id();
    let mut out = Vec::new();
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        let Some(id) = parts.next() else {
            continue;
        };
        let Some(_desktop) = parts.next() else {
            continue;
        };
        let Some(pid) = parts.next() else {
            continue;
        };
        let Some(x) = parts.next() else {
            continue;
        };
        let Some(y) = parts.next() else {
            continue;
        };
        let Some(w) = parts.next() else {
            continue;
        };
        let Some(h) = parts.next() else {
            continue;
        };
        let Some(class) = parts.next() else {
            continue;
        };
        let title: Vec<&str> = parts.collect();
        let title = title.join(" ");
        let Ok(id) = i64::from_str_radix(id.trim_start_matches("0x"), 16) else {
            continue;
        };
        let Ok(pid) = pid.parse::<u32>() else {
            continue;
        };
        if pid == own || title.trim().is_empty() {
            continue;
        }
        let (Ok(x), Ok(y), Ok(w), Ok(h)) = (x.parse::<f32>(), y.parse::<f32>(), w.parse::<f32>(), h.parse::<f32>()) else {
            continue;
        };
        if w <= 0.0 || h <= 0.0 {
            continue;
        }
        let monitor = util::monitor_at((x + w / 2.0) as i32, (y + h / 2.0) as i32);
        let exe = cached_exe(pid);
        out.push(Info { win: Win { hwnd: id as isize, title, aumid: class.to_string(), exe, pid, minimized: false, monitor }, bounds: rect(x, y, w, h), onscreen: true, class: class.to_string() });
    }
    out
}

fn infos() -> Vec<Info> {
    #[cfg(target_os = "macos")]
    {
        mac_windows()
    }
    #[cfg(not(target_os = "macos"))]
    {
        linux_windows()
    }
}

fn find(h: isize) -> Option<Info> {
    infos().into_iter().find(|info| info.win.hwnd == h)
}

pub fn class(h: HWND) -> String {
    find(h.0).map_or_else(String::new, |i| i.class)
}

pub fn elsewhere(_h: isize) -> bool {
    false
}

pub fn all_desktops() -> (bool, bool) {
    (false, false)
}

pub fn title(h: isize) -> String {
    find(h).map_or_else(String::new, |i| i.win.title)
}

pub fn front_is_locked() -> bool {
    false
}

pub fn stays(h: isize) -> bool {
    find(h).is_some()
}

pub fn profile(_h: isize, _app: &str) -> Option<Profile> {
    None
}

#[derive(Default)]
pub struct Lister {
    _private: (),
}

impl Lister {
    pub fn list(&self, _all_desktops: bool) -> Vec<(Win, Option<Aside>)> {
        infos().into_iter().filter(|info| info.onscreen).map(|info| (info.win, None)).collect()
    }
}

pub fn icon(_h: isize) -> Option<Pixels> {
    None
}

pub fn monitor_of(h: isize) -> isize {
    find(h).map_or(0, |i| i.win.monitor)
}

fn foreground_from(infos: &[Info]) -> isize {
    #[cfg(target_os = "macos")]
    {
        if let Some(pid) = mac_front_pid() {
            if let Some(info) = infos.iter().find(|info| info.win.pid == pid && info.onscreen) {
                return info.win.hwnd;
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = infos;
        if let Some(output) = crate::soft::common::output("xdotool", &["getactivewindow"]) {
            if let Ok(id) = output.trim().parse::<i64>() {
                return id as isize;
            }
        }
        if let Some(output) = crate::soft::common::output("xprop", &["-root", "_NET_ACTIVE_WINDOW"]) {
            if let Some(pos) = output.rfind("0x") {
                let hex: String = output[pos + 2..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                if let Ok(id) = i64::from_str_radix(&hex, 16) {
                    return id as isize;
                }
            }
        }
    }
    0
}

pub fn foreground() -> isize {
    let current = infos();
    foreground_from(&current)
}

pub fn menu_of(_process: u32, _known: impl Fn(isize) -> bool) -> bool {
    false
}

pub fn root_owner(h: isize) -> isize {
    h
}

pub fn all() -> Vec<HWND> {
    infos().into_iter().map(|info| HWND(info.win.hwnd)).collect()
}

pub fn pid(h: HWND) -> u32 {
    find(h.0).map_or(0, |i| i.win.pid)
}

pub fn exists(h: isize) -> bool {
    find(h).is_some()
}

pub fn minimized(h: isize) -> bool {
    find(h).is_some_and(|info| !info.onscreen)
}

pub fn is_consent(_h: isize) -> bool {
    false
}

#[cfg(target_os = "macos")]
fn activate_mac(pid: u32) -> bool {
    let js = format!("ObjC.import('AppKit'); const app = $.NSRunningApplication.runningApplicationWithProcessIdentifier({pid}); app ? app.activateWithOptions(3) : false;");
    crate::soft::common::output("osascript", &["-l", "JavaScript", "-e", &js]).is_some()
}

pub fn activate(h: isize) {
    #[cfg(target_os = "macos")]
    if let Some(info) = find(h) {
        let _ = activate_mac(info.win.pid);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = crate::soft::common::output("wmctrl", &["-ia", &format!("0x{:x}", h)]);
    }
}

pub fn front(h: isize) {
    activate(h);
}

pub fn follow(_rooms: &[(isize, Sides, Sides)]) {}

pub fn let_forward() {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    pub monitor: isize,
    pub seen: Rect,
    place: Rect,
    maximized: bool,
}

pub fn landing(h: isize, x: i32, y: i32) -> Option<Landing> {
    let info = find(h)?;
    if info.bounds.w <= 0.0 || info.bounds.h <= 0.0 {
        return None;
    }
    let target = util::monitors().into_iter().find(|m| m.id == util::monitor_at(x, y))?;
    let work = rect(target.x as f32, target.y as f32, target.w as f32, target.h as f32);
    let seen = land((info.bounds.w, info.bounds.h), (x as f32, y as f32), work);
    Some(Landing { monitor: target.id, seen, place: seen, maximized: false })
}

#[cfg(target_os = "macos")]
fn mac_set_bounds(pid: u32, r: Rect) -> bool {
    let script = "on run argv\n tell application \"System Events\"\n  set target to first process whose unix id is ((item 1 of argv) as integer)\n  set position of window 1 of target to {((item 2 of argv) as integer), ((item 3 of argv) as integer)}\n  set size of window 1 of target to {((item 4 of argv) as integer), ((item 5 of argv) as integer)}\n end tell\nend run";
    crate::soft::common::output(
        "osascript",
        &["-e", script, &pid.to_string(), &(r.x.round() as i32).to_string(), &(r.y.round() as i32).to_string(), &(r.w.round() as i32).to_string(), &(r.h.round() as i32).to_string()],
    )
    .is_some()
}

#[cfg(not(target_os = "macos"))]
fn move_window(h: isize, r: Rect) -> bool {
    crate::soft::common::output("wmctrl", &["-ir", &format!("0x{:x}", h), "-e", &format!("0,{},{},{},{}", r.x.round() as i32, r.y.round() as i32, r.w.round() as i32, r.h.round() as i32)]).is_some()
}

pub fn move_to(h: isize, l: &Landing) -> bool {
    #[cfg(target_os = "macos")]
    {
        let Some(info) = find(h) else {
            return false;
        };
        mac_set_bounds(info.win.pid, l.place)
    }
    #[cfg(not(target_os = "macos"))]
    {
        move_window(h, l.place)
    }
}

pub fn peek(_target: Option<(isize, isize)>) -> bool {
    false
}

#[cfg(target_os = "macos")]
fn mac_window_action(pid: u32, action: &str) -> bool {
    let script = format!("tell application \"System Events\" to tell (first process whose unix id is {pid}) to {action}");
    crate::soft::common::output("osascript", &["-e", &script]).is_some()
}

pub fn minimize(h: isize) {
    #[cfg(target_os = "macos")]
    if let Some(info) = find(h) {
        let _ = mac_window_action(info.win.pid, "set value of attribute \"AXMinimized\" of window 1 to true");
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = crate::soft::common::output("xdotool", &["windowminimize", &h.to_string()]);
    }
}

pub fn resize(h: isize, up: bool) {
    #[cfg(target_os = "macos")]
    {
        let Some(info) = find(h) else {
            return;
        };
        if up {
            if let Some(m) = util::monitors().into_iter().find(|m| m.id == info.win.monitor) {
                let _ = mac_set_bounds(info.win.pid, rect(m.x as f32, m.y as f32, m.w as f32, m.h as f32));
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let action = if up { "add" } else { "remove" };
        let _ = crate::soft::common::output("wmctrl", &["-ir", &format!("0x{:x}", h), "-b", &format!("{action},maximized_vert,maximized_horz")]);
    }
}

pub fn halve(h: isize, right: bool) {
    let Some(info) = find(h) else {
        return;
    };
    let Some(m) = util::monitors().into_iter().find(|m| m.id == info.win.monitor) else {
        return;
    };
    let (x, w) = if right { (m.x + m.w / 2, m.w - m.w / 2) } else { (m.x, m.w / 2) };
    let r = rect(x as f32, m.y as f32, w as f32, m.h as f32);
    #[cfg(target_os = "macos")]
    {
        let _ = mac_set_bounds(info.win.pid, r);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = move_window(h, r);
    }
}

pub fn next_screen(h: isize, right: bool) {
    let Some(info) = find(h) else {
        return;
    };
    let mut all = util::monitors();
    if all.is_empty() {
        return;
    }
    all.sort_by_key(|m| m.x);
    let at = all.iter().position(|m| m.id == info.win.monitor).unwrap_or(0);
    let next = if right { (at + 1) % all.len() } else { (at + all.len() - 1) % all.len() };
    let target = all[next].clone();
    if let Some(l) = landing(h, target.x + target.w / 2, target.y + target.h / 2) {
        let _ = move_to(h, &l);
    }
}

pub fn close(h: isize) {
    #[cfg(target_os = "macos")]
    if let Some(info) = find(h) {
        if activate_mac(info.win.pid) {
            let _ = crate::soft::common::output("osascript", &["-e", "tell application \"System Events\" to keystroke \"w\" using command down"]);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = crate::soft::common::output("wmctrl", &["-ic", &format!("0x{:x}", h)]);
    }
}

pub fn hung(_h: isize) -> bool {
    false
}

fn protected_process(pid: u32) -> bool {
    if pid <= 1 || pid == std::process::id() {
        return true;
    }
    let path = util::process_path(pid).unwrap_or_default().to_lowercase();
    let name = path.rsplit('/').next().unwrap_or_default();
    [
        "windowserver",
        "dock",
        "finder",
        "loginwindow",
        "systemuiserver",
        "controlcenter",
        "systemd",
        "gnome-shell",
        "plasmashell",
        "kwin_wayland",
        "kwin_x11",
        "xfce4-session",
        "cinnamon",
        "mate-panel",
        "lxqt-panel",
        "sddm",
        "gdm",
        "gdm3",
        "lightdm",
        "sway",
        "hyprland",
    ]
    .contains(&name)
}

pub fn is_shell(pid: u32) -> bool {
    protected_process(pid)
}

pub fn end_task(pid: u32) -> bool {
    !is_shell(pid) && end(pid)
}

pub fn end(pid: u32) -> bool {
    if pid <= 1 || pid == std::process::id() {
        return false;
    }
    #[cfg(unix)]
    {
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) == 0 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub fn elevated(_pid: u32) -> bool {
    false
}

pub fn behind_desktop() -> Vec<isize> {
    Vec::new()
}

pub fn fullscreen(h: isize) -> Option<isize> {
    let info = find(h)?;
    let monitor = util::monitors().into_iter().find(|m| m.id == info.win.monitor)?;
    let same = (info.bounds.x - monitor.x as f32).abs() <= 2.0
        && (info.bounds.y - monitor.y as f32).abs() <= 2.0
        && (info.bounds.w - monitor.w as f32).abs() <= 2.0
        && (info.bounds.h - monitor.h as f32).abs() <= 2.0;
    same.then_some(monitor.id)
}

pub fn lies_over(_h: isize, _ours: isize) -> bool {
    false
}

pub fn scaled() -> Vec<isize> {
    Vec::new()
}

pub fn reaches(h: isize, monitor: isize, (l, t, r, b): (i32, i32, i32, i32)) -> bool {
    let Some(info) = find(h) else {
        return false;
    };
    if info.win.monitor != monitor {
        return false;
    }
    let (wl, wt, wr, wb) = (info.bounds.x, info.bounds.y, info.bounds.x + info.bounds.w, info.bounds.y + info.bounds.h);
    wl < r as f32 && wr > l as f32 && wt < b as f32 && wb > t as f32
}

pub fn fills(h: isize, monitor: isize) -> bool {
    let Some(info) = find(h) else {
        return false;
    };
    if info.win.monitor != monitor {
        return false;
    }
    let Some(m) = util::monitors().into_iter().find(|m| m.id == monitor) else {
        return false;
    };
    (info.bounds.x - m.x as f32).abs() <= 2.0 && (info.bounds.y - m.y as f32).abs() <= 2.0 && (info.bounds.w - m.w as f32).abs() <= 2.0 && (info.bounds.h - m.h as f32).abs() <= 2.0
}

pub fn start_host(_h: isize) -> bool {
    false
}

pub fn start_open() -> bool {
    false
}

pub fn shell_overlay(_h: isize) -> bool {
    false
}

pub fn game_running() -> bool {
    false
}

pub fn presenting() -> bool {
    false
}

pub fn watch_xbox(post: Post<bool>) {
    post(false);
}

pub fn listed_game(_exe: &str) -> bool {
    false
}

pub fn hide_bubble(_h: isize) {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    List,
    Foreground,
    Moved,
    Taskbar,
    Banner,
    Bubble(isize),
}

pub static NO_BANNERS: AtomicBool = AtomicBool::new(false);

pub fn let_banner() -> bool {
    false
}

pub static FOLLOW: AtomicBool = AtomicBool::new(false);

pub fn watch(post: Post<Change>) {
    crate::util::thread("windows watch", move || {
        let mut last_list: Vec<(isize, String, u32, bool)> = Vec::new();
        let mut last_front = foreground();
        loop {
            std::thread::sleep(Duration::from_millis(1100));
            let current = infos();
            let list: Vec<(isize, String, u32, bool)> = current.iter().map(|i| (i.win.hwnd, i.win.title.clone(), i.win.pid, i.onscreen)).collect();
            if list != last_list {
                last_list = list;
                post(Change::List);
            }
            let front = foreground_from(&current);
            if front != last_front {
                last_front = front;
                post(Change::Foreground);
            }
        }
    });
}

pub fn describe(exe: &str) -> String {
    util::file_stem(exe)
}

pub fn says(_exe: &str, _what: &str) -> Option<String> {
    None
}
