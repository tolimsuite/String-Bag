use crate::{compat, Error, Result};
use sha2::{Digest, Sha256};
use smooth_core::color::{rgb, Contrast};
use smooth_core::date::Date;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct HWND(pub isize);

#[derive(Clone, Copy, Debug)]
pub struct PWSTR(pub *mut u16);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VIRTUAL_KEY(pub u16);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub type HKEY = isize;
pub const HKEY_CLASSES_ROOT: HKEY = 0;
pub const HKEY_CURRENT_USER: HKEY = 1;
pub const HKEY_LOCAL_MACHINE: HKEY = 2;
pub const HKEY_USERS: HKEY = 3;

pub fn hwnd(h: isize) -> HWND {
    HWND(h)
}

pub fn id(h: HWND) -> isize {
    h.0
}

pub fn text(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())])
}

fn read_up_to(path: &Path, most: u64) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(most).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > most {
        return None;
    }
    String::from_utf8(bytes).ok()
}

pub fn read(path: impl AsRef<Path>) -> Option<String> {
    read_up_to(path.as_ref(), 8 << 20)
}

pub fn take(_p: PWSTR) -> String {
    String::new()
}

pub fn data_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("SMOOTH_HOME").filter(|p| !p.is_empty()) {
        return PathBuf::from(path);
    }
    if cfg!(target_os = "macos") {
        if let Some(home) = crate::soft::common::home_dir() {
            return home.join("Library").join("Application Support").join("String-Bag");
        }
    } else if let Some(config) = crate::soft::common::config_home() {
        return config.join("string-bag");
    }
    std::env::temp_dir().join("String-Bag")
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

#[cfg(unix)]
pub fn to_local(utc: i64) -> i64 {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let at = utc as libc::time_t;
    let converted = unsafe { libc::localtime_r(&at, &mut tm) };
    if converted.is_null() {
        return utc;
    }
    let day = Date::new(tm.tm_year + 1900, (tm.tm_mon + 1) as u8, tm.tm_mday as u8);
    day.at(tm.tm_hour as i64 * 60 + tm.tm_min as i64) + tm.tm_sec as i64
}

#[cfg(not(unix))]
pub fn to_local(utc: i64) -> i64 {
    utc
}

pub fn local_now() -> i64 {
    to_local(now())
}

pub fn reg_u32(_root: HKEY, _path: &str, _name: &str) -> Option<u32> {
    None
}

pub fn reg_bytes(_root: HKEY, _path: &str, _name: &str) -> Option<Vec<u8>> {
    None
}

pub fn reg_keys(_root: HKEY, _path: &str) -> Vec<String> {
    Vec::new()
}

pub fn reg_text(_root: HKEY, _path: &str, _name: &str) -> Option<String> {
    None
}

pub fn utf16(b: &[u8]) -> String {
    text(&b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>())
}

pub fn capabilities() -> compat::Capabilities {
    compat::current()
}

pub fn win11() -> bool {
    capabilities().is_windows_11()
}

pub fn build() -> u32 {
    0
}

pub fn live_glass() -> bool {
    true
}

pub fn see_behind(_h: isize) -> bool {
    true
}

fn registry_unavailable() -> Error {
    Error::new("the Windows registry is not available on this platform")
}

pub fn reg_set_text(_root: HKEY, _path: &str, _name: &str, _value: &str) -> Result<()> {
    Err(registry_unavailable())
}

pub fn reg_set_u32(_root: HKEY, _path: &str, _name: &str, _value: u32) -> Result<()> {
    Err(registry_unavailable())
}

pub fn reg_set_bytes(_root: HKEY, _path: &str, _name: &str, _value: &[u8]) -> Result<()> {
    Err(registry_unavailable())
}

pub fn reg_delete(_root: HKEY, _path: &str, _name: &str) {}

pub fn reg_delete_tree(_root: HKEY, _path: &str) {}

pub fn short_path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn env_bool(name: &str) -> Option<bool> {
    let value = std::env::var(name).ok()?;
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn locale_parts() -> (String, String) {
    let raw = crate::soft::common::locale();
    let clean = raw.split('.').next().unwrap_or_default().split('@').next().unwrap_or_default().replace('-', "_");
    let mut parts = clean.split('_');
    let language = parts.next().unwrap_or("en").to_ascii_lowercase();
    let region = parts.next().unwrap_or("US").to_ascii_uppercase();
    if language == "c" || language == "posix" || language.is_empty() {
        ("en".into(), "US".into())
    } else {
        (language, if region.is_empty() { "US".into() } else { region })
    }
}

fn mac_defaults_read(domain: &str, key: &str) -> Option<String> {
    crate::soft::common::output("defaults", &["read", domain, key])
}

fn mac_language() -> Option<String> {
    let value = mac_defaults_read("-g", "AppleLanguages")?;
    value
        .lines()
        .map(|l| l.trim().trim_matches(|c| c == '"' || c == ',' || c == '(' || c == ')').trim_matches('"'))
        .find(|l| !l.is_empty() && !l.starts_with('(') && !l.starts_with(')'))
        .map(|l| l.replace('_', "-"))
}

fn system_language_tag() -> String {
    if let Some(language) = std::env::var("SMOOTH_LANGUAGE").ok().filter(|l| !l.is_empty()) {
        return language;
    }
    if cfg!(target_os = "macos") {
        if let Some(language) = mac_language() {
            return language;
        }
    }
    let (language, region) = locale_parts();
    format!("{language}-{region}")
}

fn current_language() -> &'static str {
    smooth_core::i18n::detect(&system_language_tag())
}

fn locale_decimal_comma(language: &str) -> bool {
    matches!(
        language,
        "de" | "fr"
            | "es"
            | "it"
            | "pt"
            | "ru"
            | "pl"
            | "nl"
            | "sv"
            | "nb"
            | "da"
            | "fi"
            | "cs"
            | "sk"
            | "hu"
            | "ro"
            | "bg"
            | "hr"
            | "sr"
            | "sl"
            | "et"
            | "lv"
            | "lt"
            | "el"
            | "tr"
            | "vi"
            | "id"
            | "uk"
            | "kk"
    )
}

pub fn decimal_comma() -> bool {
    env_bool("SMOOTH_DECIMAL_COMMA").unwrap_or_else(|| locale_decimal_comma(&locale_parts().0))
}

pub fn thousand_points() -> bool {
    !decimal_comma()
}

fn zero_digit_for(language: &str, current: &str) -> Option<char> {
    if !language.eq_ignore_ascii_case(current) {
        return None;
    }
    match language.to_ascii_lowercase().as_str() {
        "ar" => Some('٠'),
        "fa" => Some('۰'),
        "bn" => Some('০'),
        "hi" => Some('०'),
        "th" => Some('๐'),
        _ => None,
    }
}

pub fn zero_digit(language: &str) -> Option<char> {
    zero_digit_for(language, current_language())
}

fn first_day_for(language: &str, region: &str) -> usize {
    let sunday = ["US", "CA", "AU", "NZ", "JP", "KR", "TW", "HK", "SG", "IN", "IL", "PH", "BR", "MX", "CO", "AR", "ZA"];
    let saturday = ["AE", "SA", "EG", "QA", "KW", "BH", "OM", "JO", "IQ", "SY", "YE", "LY", "SD", "DZ", "TN", "MA"];
    let region = region.to_ascii_uppercase();
    if saturday.contains(&region.as_str()) {
        5
    } else if sunday.contains(&region.as_str()) {
        6
    } else {
        let _ = language;
        0
    }
}

pub fn first_day() -> usize {
    let (language, region) = locale_parts();
    first_day_for(&language, &region)
}

fn short_date_for(language: &str, region: &str, d: Date) -> String {
    let language = language.to_ascii_lowercase();
    let region = region.to_ascii_uppercase();
    if matches!(language.as_str(), "zh" | "ja" | "ko") {
        return format!("{}/{}/{}", d.y, d.m, d.d);
    }
    if language == "en" {
        return match region.as_str() {
            "US" | "PH" => format!("{}/{}/{}", d.m, d.d, d.y),
            "CA" => format!("{:04}-{:02}-{:02}", d.y, d.m, d.d),
            _ => format!("{}/{}/{}", d.d, d.m, d.y),
        };
    }
    if matches!(language.as_str(), "de" | "da" | "fi" | "sv" | "nb" | "nl" | "cs" | "sk" | "hu" | "ro" | "bg" | "hr" | "sr" | "sl" | "et" | "lv" | "lt" | "pl" | "ru" | "uk" | "kk" | "el" | "tr") {
        return format!("{}.{}.{}.", d.d, d.m, d.y);
    }
    format!("{}/{}/{}", d.d, d.m, d.y)
}

pub fn short_date(d: Date) -> String {
    let (language, region) = locale_parts();
    short_date_for(&language, &region, d)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemLook {
    pub dark: bool,
    pub transparency: bool,
    pub animations: bool,
    pub h24: bool,
    pub language: &'static str,
    pub accent: Option<u32>,
}

impl Default for SystemLook {
    fn default() -> Self {
        Self { dark: false, transparency: true, animations: true, h24: true, language: "en", accent: None }
    }
}

fn accent_hex(hex: &str) -> Option<u32> {
    let value = hex.trim().trim_start_matches('#').trim_start_matches("0x");
    u32::from_str_radix(value, 16).ok().map(|v| v & 0x00ff_ffff)
}

fn mac_accent() -> Option<u32> {
    let value = mac_defaults_read("-g", "AppleAccentColor")?;
    let id = value.trim().parse::<i32>().ok()?;
    let colour = match id {
        -1 => 0x8e8e93,
        0 => 0xff3b30,
        1 => 0xff9500,
        2 => 0xffcc00,
        3 => 0x34c759,
        4 => 0x007aff,
        5 => 0xaf52de,
        6 => 0xff2d55,
        _ => return None,
    };
    Some(colour)
}

fn linux_gsettings_bool(schema: &str, key: &str) -> Option<bool> {
    let value = crate::soft::common::output("gsettings", &["get", schema, key])?;
    match value.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn mac_bool_default(schema: &str, key: &str) -> Option<bool> {
    let value = mac_defaults_read(schema, key)?;
    match value.trim().trim_matches('"').to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn all_dark_detected() -> bool {
    if cfg!(target_os = "macos") {
        mac_defaults_read("-g", "AppleInterfaceStyle").is_some_and(|v| v.eq_ignore_ascii_case("dark"))
    } else {
        let color_scheme = crate::soft::common::output("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"]);
        if color_scheme.as_deref().is_some_and(|v| v.contains("dark")) {
            return true;
        }
        crate::soft::common::output("gsettings", &["get", "org.gnome.desktop.interface", "gtk-theme"]).is_some_and(|v| v.to_ascii_lowercase().contains("dark"))
    }
}

fn system_look_detected() -> SystemLook {
    let (_, region) = locale_parts();
    let mac = cfg!(target_os = "macos");
    let dark = env_bool("SMOOTH_DARK").unwrap_or_else(all_dark_detected);
    let transparency = env_bool("SMOOTH_TRANSPARENCY").unwrap_or_else(|| {
        if mac {
            !mac_bool_default("com.apple.universalaccess", "reduceTransparency").unwrap_or(false)
        } else {
            !linux_gsettings_bool("org.gnome.desktop.a11y.interface", "high-contrast").unwrap_or(false)
        }
    });
    let animations = env_bool("SMOOTH_ANIMATIONS").unwrap_or_else(|| {
        if mac {
            !mac_bool_default("com.apple.universalaccess", "reduceMotion").unwrap_or(false)
        } else {
            linux_gsettings_bool("org.gnome.desktop.interface", "enable-animations").unwrap_or(true)
        }
    });
    let h24 = env_bool("SMOOTH_H24").unwrap_or_else(|| {
        if mac {
            if let Some(value) = mac_bool_default("-g", "AppleICUForce24HourTime") {
                value
            } else {
                region != "US"
            }
        } else {
            let value = crate::soft::common::output("gsettings", &["get", "org.gnome.desktop.interface", "clock-format"]);
            match value.as_deref() {
                Some(v) if v.contains("12h") => false,
                Some(v) if v.contains("24h") => true,
                _ => region != "US",
            }
        }
    });
    let accent = std::env::var("SMOOTH_ACCENT").ok().as_deref().and_then(accent_hex).or_else(|| if mac { mac_accent() } else { None });
    SystemLook { dark, transparency, animations, h24, language: smooth_core::i18n::detect(&system_language_tag()), accent }
}

pub fn typed_languages() -> Vec<String> {
    if let Ok(list) = std::env::var("SMOOTH_TYPED_LANGUAGES") {
        let parsed: Vec<String> = list.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        if !parsed.is_empty() {
            return parsed;
        }
    }
    vec![system_language_tag()]
}

pub fn all_dark() -> bool {
    system_look_detected().dark
}

pub fn set_all_dark(dark: bool) {
    if cfg!(target_os = "macos") {
        let script = format!("tell application \"System Events\" to tell appearance preferences to set dark mode to {}", if dark { "true" } else { "false" });
        if crate::soft::common::output("osascript", &["-e", &script]).is_some() {
            return;
        }
        if dark {
            let _ = crate::soft::common::output("defaults", &["write", "-g", "AppleInterfaceStyle", "Dark"]);
        } else {
            let _ = crate::soft::common::output("defaults", &["delete", "-g", "AppleInterfaceStyle"]);
        }
    } else {
        let scheme = if dark { "prefer-dark" } else { "default" };
        let _ = crate::soft::common::output("gsettings", &["set", "org.gnome.desktop.interface", "color-scheme", scheme]);
    }
}

pub fn contrast() -> Option<Contrast> {
    let high = if cfg!(target_os = "macos") {
        mac_bool_default("com.apple.universalaccess", "increaseContrast").unwrap_or(false)
    } else {
        linux_gsettings_bool("org.gnome.desktop.a11y.interface", "high-contrast").unwrap_or(false)
    };
    high.then(|| Contrast { window: rgb(0), text: rgb(0xffffff), highlight: rgb(0x1a73e8), highlight_text: rgb(0xffffff), link: rgb(0x8ab4f8) })
}

pub fn system_look() -> SystemLook {
    system_look_detected()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub id: isize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f32,
    pub primary: bool,
}

#[cfg(not(target_os = "macos"))]
fn parse_geometry(token: &str) -> Option<(i32, i32, i32, i32)> {
    let split = token.find(['+', '-'])?;
    let (wh, rest) = token.split_at(split);
    let (w, h) = wh.split_once('x')?;
    let (width, height) = (w.parse().ok()?, h.parse().ok()?);
    let sign_at = rest.char_indices().skip(1).find(|(_, c)| *c == '+' || *c == '-').map(|(i, _)| i)?;
    let (x, y) = rest.split_at(sign_at);
    Some((width, height, x.parse().ok()?, y.parse().ok()?))
}

#[cfg(not(target_os = "macos"))]
fn xrandr_monitors(output: &str) -> Vec<Monitor> {
    let mut out = Vec::new();
    for line in output.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 3 || tokens.get(1).copied() != Some("connected") {
            continue;
        }
        let Some(geometry) = tokens.iter().find_map(|t| parse_geometry(t)) else {
            continue;
        };
        let name = tokens[0].to_string();
        let primary = tokens.contains(&"primary");
        let id = out.len() as isize + 1;
        let _ = name;
        out.push(Monitor { id, name: tokens[0].to_string(), x: geometry.2, y: geometry.3, w: geometry.0, h: geometry.1, scale: 1.0, primary });
    }
    out.sort_by_key(|m| (!m.primary, m.x, m.y));
    out
}

fn fallback_monitors() -> Vec<Monitor> {
    vec![Monitor { id: 1, name: "display".into(), x: 0, y: 0, w: 1920, h: 1080, scale: 1.0, primary: true }]
}

#[cfg(target_os = "macos")]
fn monitors_detected() -> Vec<Monitor> {
    let mut out: Vec<Monitor> = crate::soft::mac::displays()
        .into_iter()
        .map(|d| Monitor { id: d.id as isize, name: format!("cg:{}", d.id), x: d.x, y: d.y, w: d.width, h: d.height, scale: d.scale, primary: d.primary })
        .collect();
    out.sort_by_key(|m| (!m.primary, m.x, m.y));
    out
}

#[cfg(not(target_os = "macos"))]
fn monitors_detected() -> Vec<Monitor> {
    if let Some(output) = crate::soft::common::output("xrandr", &["--query"]) {
        let list = xrandr_monitors(&output);
        if !list.is_empty() {
            return list;
        }
    }
    fallback_monitors()
}

pub fn monitors() -> Vec<Monitor> {
    let list = monitors_detected();
    if list.is_empty() {
        fallback_monitors()
    } else {
        list
    }
}

pub fn fullscreen_covering(monitor: &Monitor) -> bool {
    #[cfg(target_os = "macos")]
    {
        crate::soft::mac::fullscreen_covering((monitor.x, monitor.y, monitor.w, monitor.h))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = monitor;
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MonitorName {
    pub path: String,
    pub label: String,
}

pub fn monitor_names() -> HashMap<String, MonitorName> {
    let mut out = HashMap::new();
    if cfg!(target_os = "macos") {
        for monitor in monitors() {
            out.insert(monitor.name, MonitorName { path: format!("cg:{}", monitor.id), label: String::new() });
        }
    }
    out
}

pub fn cursor() -> (i32, i32) {
    #[cfg(target_os = "macos")]
    if let Some((x, y)) = crate::soft::mac::cursor() {
        return (x, y);
    }
    if let Some(output) = crate::soft::common::output("xdotool", &["getmouselocation", "--shell"]) {
        let mut x = 0;
        let mut y = 0;
        for line in output.lines() {
            if let Some(value) = line.strip_prefix("X=") {
                x = value.trim().parse().unwrap_or(0);
            } else if let Some(value) = line.strip_prefix("Y=") {
                y = value.trim().parse().unwrap_or(0);
            }
        }
        if x != 0 || y != 0 {
            return (x, y);
        }
    }
    (0, 0)
}

pub fn pressed(_k: VIRTUAL_KEY) -> bool {
    false
}

pub fn monitor_at(x: i32, y: i32) -> isize {
    let all = monitors();
    if let Some(m) = all.iter().find(|m| x >= m.x && x < m.x + m.w && y >= m.y && y < m.y + m.h) {
        return m.id;
    }
    all.iter()
        .min_by_key(|m| {
            let dx = if x < m.x {
                m.x - x
            } else if x >= m.x + m.w {
                x - (m.x + m.w - 1)
            } else {
                0
            };
            let dy = if y < m.y {
                m.y - y
            } else if y >= m.y + m.h {
                y - (m.y + m.h - 1)
            } else {
                0
            };
            i64::from(dx) * i64::from(dx) + i64::from(dy) * i64::from(dy)
        })
        .map_or(0, |m| m.id)
}

pub(crate) fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for c in args.chars() {
        if escaped {
            current.push(c);
            escaped = false;
        } else if c == '\\' && quote != Some('\'') {
            escaped = true;
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            } else {
                current.push(c);
            }
        } else if c == '"' || c == '\'' {
            quote = Some(c);
        } else if c.is_whitespace() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        if !name.contains('.') {
            let with_exe = dir.join(format!("{name}.exe"));
            if with_exe.is_file() {
                return Some(with_exe);
            }
        }
    }
    None
}

pub fn open(target: &str) -> bool {
    if target.is_empty() {
        return false;
    }
    if cfg!(target_os = "macos") {
        return crate::soft::common::launch("open", &[target]);
    }
    if target.contains("://") || Path::new(target).exists() || target.starts_with('-') {
        if target.starts_with('-') {
            return false;
        }
        return crate::soft::common::launch("xdg-open", &[target]);
    }
    if let Some(program) = find_in_path(target) {
        return crate::soft::common::launch(program.to_string_lossy().as_ref(), &[]);
    }
    crate::soft::common::launch("xdg-open", &[target])
}

pub fn run(target: &str, args: &str, admin: bool) -> bool {
    if admin || target.is_empty() {
        return false;
    }
    let args = split_args(args);
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    if cfg!(target_os = "macos") {
        if target.ends_with(".app") {
            let mut all = vec!["-a", target, "--args"];
            all.extend(arg_refs);
            return crate::soft::common::launch("open", &all);
        }
        if target.contains("://") || Path::new(target).is_dir() {
            return crate::soft::common::launch("open", &[target]);
        }
    } else if target.contains("://") || Path::new(target).is_dir() {
        return crate::soft::common::launch("xdg-open", &[target]);
    }
    Command::new(target).args(&args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok()
}

pub fn edit(path: &str) -> bool {
    if cfg!(target_os = "macos") {
        crate::soft::common::launch("open", &["-e", path])
    } else {
        crate::soft::common::launch("xdg-open", &[path])
    }
}

fn system_program(name: &str) -> Option<String> {
    let mac = cfg!(target_os = "macos");
    match name.to_ascii_lowercase().as_str() {
        "taskmgr.exe" => Some(if mac {
            "/System/Applications/Utilities/Activity Monitor.app".into()
        } else {
            ["gnome-system-monitor", "ksysguard", "xterm"].iter().find_map(|n| find_in_path(n)).map_or_else(|| "gnome-system-monitor".into(), |p| p.to_string_lossy().into_owned())
        }),
        "explorer.exe" => Some(if mac { "/System/Library/CoreServices/Finder.app".into() } else { "xdg-open".into() }),
        "cmd.exe" | "windowspowershell\\v1.0\\powershell.exe" => Some(if mac { "/bin/zsh".into() } else { "/bin/sh".into() }),
        "notepad.exe" | "notepad" => Some(if mac { "/System/Applications/TextEdit.app".into() } else { "gedit".into() }),
        _ => {
            let plain = name.strip_suffix(".exe").unwrap_or(name);
            find_in_path(name).or_else(|| find_in_path(plain)).map(|p| p.to_string_lossy().into_owned()).or_else(|| {
                let path = format!("/usr/bin/{plain}");
                Path::new(&path).exists().then_some(path)
            })
        }
    }
}

pub fn system(name: &str) -> String {
    system_program(name).unwrap_or_else(|| name.to_string())
}

pub fn explorer() -> String {
    if cfg!(target_os = "macos") {
        "/System/Library/CoreServices/Finder.app".into()
    } else {
        find_in_path("nautilus").or_else(|| find_in_path("dolphin")).or_else(|| find_in_path("thunar")).map_or_else(|| "xdg-open".into(), |p| p.to_string_lossy().into_owned())
    }
}

pub fn files() -> String {
    crate::soft::common::home_dir().map_or_else(|| "/".into(), |p| p.to_string_lossy().into_owned())
}

pub fn reveal(path: &str) {
    if cfg!(target_os = "macos") {
        let _ = crate::soft::common::output("open", &["-R", path]);
    } else if let Some(parent) = Path::new(path).parent() {
        let _ = crate::soft::common::output("xdg-open", &[parent.to_string_lossy().as_ref()]);
    }
}

pub fn empty_recycle_bin() {
    if cfg!(target_os = "macos") {
        let _ = crate::soft::common::output("osascript", &["-e", "tell application \"Finder\" to empty trash"]);
    } else {
        let _ = crate::soft::common::output("gio", &["trash", "--empty"]);
    }
}

fn can_recycle(file: &str) -> bool {
    let path = Path::new(file);
    !file.is_empty() && path.exists() && path.parent().is_some() && path.file_name().is_some()
}

pub fn recycle(files: &[String]) -> bool {
    if files.is_empty() || !files.iter().all(|f| can_recycle(f)) {
        return false;
    }
    if cfg!(target_os = "macos") {
        let script = "on run argv\n tell application \"Finder\" to delete (POSIX file (item 1 of argv) as alias)\nend run";
        files.iter().all(|f| crate::soft::common::output("osascript", &["-e", script, f]).is_some())
    } else {
        let mut args = vec!["trash"];
        args.extend(files.iter().map(String::as_str));
        crate::soft::common::output("gio", &args).is_some()
    }
}

pub fn foreground(_w: HWND) {}

pub fn thread(name: &str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(name.into()).stack_size(512 * 1024).spawn(f);
}

pub fn end_thread() -> ! {
    loop {
        std::thread::park();
    }
}

pub fn end_process(code: u32) -> ! {
    std::process::exit(code as i32)
}

pub fn process_path(pid: u32) -> Option<String> {
    if cfg!(target_os = "macos") {
        let output = crate::soft::common::output("ps", &["-p", &pid.to_string(), "-o", "comm="])?;
        let path = output.trim();
        return (!path.is_empty()).then(|| path.to_string());
    }
    std::fs::read_link(format!("/proc/{pid}/exe")).ok().map(|p| p.to_string_lossy().into_owned())
}

fn one_process(pid: u32) -> Option<System> {
    let mut system = System::new_with_specifics(RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet))).ok()?;
    let id = Pid::from_u32(pid);
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[id]), true, ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet));
    system.process(id)?;
    Some(system)
}

pub fn started(pid: u32) -> Option<SystemTime> {
    let system = one_process(pid)?;
    let process = system.process(Pid::from_u32(pid))?;
    UNIX_EPOCH.checked_add(Duration::from_secs(process.start_time()))
}

pub fn ancestry(pid: u32) -> Vec<u32> {
    let Some(system) = one_process(pid) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut at = Some(Pid::from_u32(pid));
    for _ in 0..1024 {
        let Some(id) = at else { break };
        let Some(process) = system.process(id) else { break };
        let Some(parent) = process.parent() else { break };
        if parent.as_u32() == 0 || parent.as_u32() == id.as_u32() || out.contains(&parent.as_u32()) {
            break;
        }
        out.push(parent.as_u32());
        at = Some(parent);
    }
    out
}

pub fn sha256(b: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b);
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn file_stem(path: &str) -> String {
    Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn idle_seconds() -> u32 {
    #[cfg(target_os = "macos")]
    {
        crate::soft::mac::idle_seconds()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let idle = crate::soft::common::output("xprintidle", &[]).and_then(|output| output.trim().parse::<u64>().ok());
        idle.map_or(0, |ms| (ms / 1000) as u32)
    }
}

pub fn user_name() -> String {
    std::env::var("USER").or_else(|_| std::env::var("USERNAME")).ok().filter(|u| !u.is_empty()).or_else(|| crate::soft::common::output("id", &["-un"])).unwrap_or_default()
}

pub fn account_picture() -> Option<String> {
    None
}

pub mod session {
    fn run(program: &str, args: &[&str]) -> bool {
        crate::soft::common::output(program, args).is_some()
    }

    pub fn lock() {
        if cfg!(target_os = "macos") {
            run("/System/Library/CoreServices/Menu Extras/User.menu/Contents/Resources/CGSession", &["-suspend"]);
        } else {
            let _ = run("loginctl", &["lock-session"]);
        }
    }

    pub fn sign_out() {
        if cfg!(target_os = "macos") {
            let _ = run("osascript", &["-e", "tell application \"System Events\" to log out"]);
        } else {
            let _ = run("gnome-session-quit", &["--logout", "--no-prompt"]);
        }
    }

    pub fn sleep() {
        if cfg!(target_os = "macos") {
            let _ = run("pmset", &["sleepnow"]);
        } else {
            let _ = run("systemctl", &["suspend"]);
        }
    }

    pub fn hibernate() {
        if !cfg!(target_os = "macos") {
            let _ = run("systemctl", &["hibernate"]);
        }
    }

    pub fn can_hibernate() -> bool {
        if cfg!(target_os = "macos") {
            false
        } else {
            std::fs::read_to_string("/sys/power/state").is_ok_and(|state| state.split_whitespace().any(|s| s == "disk"))
        }
    }

    pub fn restart(recovery: bool) {
        if recovery {
            return;
        }
        if cfg!(target_os = "macos") {
            let _ = run("osascript", &["-e", "tell application \"System Events\" to restart"]);
        } else {
            let _ = run("systemctl", &["reboot"]);
        }
    }

    pub fn shut_down() {
        if cfg!(target_os = "macos") {
            let _ = run("osascript", &["-e", "tell application \"System Events\" to shut down"]);
        } else {
            let _ = run("systemctl", &["poweroff"]);
        }
    }
}

pub fn give_back() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_dates_follow_common_regions() {
        let d = Date::new(2026, 12, 31);
        assert_eq!(short_date_for("en", "US", d), "12/31/2026");
        assert_eq!(short_date_for("en", "GB", d), "31/12/2026");
        assert_eq!(short_date_for("zh", "CN", d), "2026/12/31");
        assert_eq!(short_date_for("de", "DE", d), "31.12.2026.");
    }

    #[test]
    fn zero_digits_follow_the_system_language() {
        assert_eq!(zero_digit_for("ar", "ar"), Some('٠'));
        assert_eq!(zero_digit_for("fa", "fa"), Some('۰'));
        assert_eq!(zero_digit_for("ar", "en"), None);
        assert_eq!(zero_digit_for("en", "en"), None);
    }

    #[test]
    fn week_start_and_numbering_match_documented_examples() {
        assert_eq!(first_day_for("en", "US"), 6);
        assert_eq!(first_day_for("en", "GB"), 0);
        assert_eq!(first_day_for("ar", "SA"), 5);
        assert_eq!(split_args("one \"two three\" 'four five'"), ["one", "two three", "four five"]);
    }

    #[test]
    fn data_dir_ends_with_the_product_name() {
        if std::env::var_os("SMOOTH_HOME").is_none() {
            assert_eq!(data_dir().file_name().and_then(|s| s.to_str()), Some("String-Bag").or(Some("string-bag")));
        }
    }

    #[test]
    fn hashes_match_sha256() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
