use crate::Post;
use std::sync::mpsc::{channel, Sender};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
    pub plugged: bool,
    pub saver: bool,
    pub minutes: Option<u32>,
}

fn parse_hhmm(value: &str) -> Option<u32> {
    let (hours, minutes) = value.split_once(':')?;
    Some(hours.trim().parse::<u32>().ok()? * 60 + minutes.trim().parse::<u32>().ok()?)
}

fn parse_pmset(output: &str) -> Option<Battery> {
    let line = output.lines().find(|line| line.contains('%') && !line.trim_start().starts_with("Now drawing"))?;
    let percent_at = line.find('%')?;
    let digits: String = line[..percent_at].chars().rev().take_while(|c| c.is_ascii_digit()).collect::<String>().chars().rev().collect();
    let percent = digits.parse::<u8>().ok()?.min(100);
    let lower = line.to_ascii_lowercase();
    let charging = lower.contains("; charging") || lower.contains(";charged") || lower.contains("ac attached");
    let plugged = charging || output.to_ascii_lowercase().contains("ac power") || lower.contains("charged");
    let minutes = line.split_once("remaining").and_then(|(before, _)| before.split_whitespace().last()).and_then(parse_hhmm);
    Some(Battery { percent, charging, plugged, saver: false, minutes })
}

fn mac_battery() -> Option<Battery> {
    let output = crate::soft::common::output("pmset", &["-g", "batt"])?;
    parse_pmset(&output)
}

fn read_sys(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn linux_battery() -> Option<Battery> {
    let root = std::path::Path::new("/sys/class/power_supply");
    let entry = std::fs::read_dir(root).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("BAT")))?;
    let percent = read_sys(&entry.join("capacity").to_string_lossy())?.parse::<u8>().ok()?.min(100);
    let status = read_sys(&entry.join("status").to_string_lossy()).unwrap_or_default();
    let charging = status.eq_ignore_ascii_case("Charging");
    let plugged = charging || status.eq_ignore_ascii_case("Full") || status.eq_ignore_ascii_case("Not charging");
    let minutes = read_sys(&entry.join("energy_now").to_string_lossy())
        .and_then(|v| v.parse::<f64>().ok())
        .zip(read_sys(&entry.join("power_now").to_string_lossy()).and_then(|v| v.parse::<f64>().ok()))
        .filter(|(_, power)| *power > 0.0)
        .map(|(energy, power)| (energy / power * 60.0) as u32)
        .or_else(|| read_sys(&entry.join("time_to_empty_now").to_string_lossy()).and_then(|v| v.parse::<u32>().ok()));
    Some(Battery { percent, charging, plugged, saver: false, minutes })
}

pub fn battery() -> Option<Battery> {
    if cfg!(target_os = "macos") {
        mac_battery()
    } else {
        linux_battery()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Efficiency,
    Balanced,
    Performance,
}

fn mode_from_name(name: &str) -> Option<Mode> {
    match name.trim().trim_matches('\'') {
        "power-saver" => Some(Mode::Efficiency),
        "balanced" => Some(Mode::Balanced),
        "performance" => Some(Mode::Performance),
        _ => None,
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Efficiency => "power-saver",
        Mode::Balanced => "balanced",
        Mode::Performance => "performance",
    }
}

pub fn mode() -> Option<Mode> {
    if cfg!(target_os = "macos") {
        return None;
    }
    mode_from_name(&crate::soft::common::output("powerprofilesctl", &["get"])?)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub id: u128,
    pub name: String,
    pub active: bool,
}

pub fn plans() -> Vec<Plan> {
    Vec::new()
}

#[derive(Clone, Copy, Debug)]
pub enum Pick {
    Refresh,
    Mode(Mode),
    Plan(u128),
}

pub fn schemes(post: Post<(Option<Mode>, Vec<Plan>)>) -> Sender<Pick> {
    let (tx, rx) = channel();
    crate::util::thread("power schemes", move || {
        post((mode(), plans()));
        while let Ok(pick) = rx.recv() {
            match pick {
                Pick::Refresh => {}
                Pick::Mode(mode) => {
                    if !cfg!(target_os = "macos") {
                        let _ = crate::soft::common::output("powerprofilesctl", &["set", mode_name(mode)]);
                    }
                }
                Pick::Plan(_) => {}
            }
            post((mode(), plans()));
        }
    });
    tx
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub monitor: isize,
    pub level: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Refresh,
    Set(isize, f32),
}

pub fn duplicated() -> bool {
    false
}

fn linux_brightness() -> Vec<Screen> {
    let root = std::path::Path::new("/sys/class/backlight");
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (index, entry) in entries.flatten().enumerate() {
        let path = entry.path();
        let current = read_sys(&path.join("brightness").to_string_lossy()).and_then(|v| v.parse::<f32>().ok());
        let max = read_sys(&path.join("max_brightness").to_string_lossy()).and_then(|v| v.parse::<f32>().ok());
        if let (Some(current), Some(max)) = (current, max) {
            if max > 0.0 {
                out.push(Screen { monitor: index as isize + 1, level: (current / max).clamp(0.0, 1.0) });
            }
        }
    }
    out
}

fn brightness_now() -> Vec<Screen> {
    if cfg!(target_os = "macos") {
        return Vec::new();
    }
    linux_brightness()
}

fn set_brightness(monitor: isize, level: f32) {
    if cfg!(target_os = "macos") {
        return;
    }
    let root = std::path::Path::new("/sys/class/backlight");
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    if let Some(entry) = entries.flatten().nth((monitor - 1).max(0) as usize) {
        let path = entry.path();
        let max = read_sys(&path.join("max_brightness").to_string_lossy()).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        if max > 0.0 {
            let value = (level.clamp(0.0, 1.0) * max).round() as u32;
            let _ = std::fs::write(path.join("brightness"), value.to_string());
        }
    }
}

pub fn brightness(post: Post<Vec<Screen>>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    crate::util::thread("brightness", move || {
        let mut screens = brightness_now();
        post(screens.clone());
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Refresh => screens = brightness_now(),
                Cmd::Set(monitor, level) => {
                    let level = level.clamp(0.0, 1.0);
                    set_brightness(monitor, level);
                    if let Some(screen) = screens.iter_mut().find(|s| s.monitor == monitor) {
                        screen.level = level;
                    } else {
                        screens.push(Screen { monitor, level });
                    }
                }
            }
            post(screens.clone());
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pmset_output_is_parsed() {
        let text = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1234)\t78%; discharging; 5:12 remaining present: true\n";
        assert_eq!(parse_pmset(text), Some(Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) }));
        let text = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1234)\t100%; charged; (no estimate) present: true\n";
        assert_eq!(parse_pmset(text), Some(Battery { percent: 100, charging: false, plugged: true, saver: false, minutes: None }));
    }

    #[test]
    fn pmset_charging_and_absent_battery_are_understood() {
        let charging = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t42%; charging; 1:30 remaining present: true\n";
        assert_eq!(parse_pmset(charging), Some(Battery { percent: 42, charging: true, plugged: true, saver: false, minutes: Some(90) }));
        let missing = "Now drawing from 'AC Power'\n";
        assert_eq!(parse_pmset(missing), None);
    }

    #[test]
    fn power_profile_names_are_understood() {
        assert_eq!(mode_from_name("'power-saver'"), Some(Mode::Efficiency));
        assert_eq!(mode_from_name("balanced"), Some(Mode::Balanced));
        assert_eq!(mode_from_name("performance"), Some(Mode::Performance));
        assert_eq!(mode_from_name("unknown"), None);
        assert_eq!(mode_name(Mode::Performance), "performance");
    }
}
