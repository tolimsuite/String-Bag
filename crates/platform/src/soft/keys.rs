use crate::util::VIRTUAL_KEY;
use crate::Post;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Win,
    App(usize, bool),
    Quick,
    System,
    Notifications,
    Tray,
    Search,
    Clips,
    Sound,
    Switch(bool),
    SwitchApp(bool),
    SwitchDone,
    SwitchKey(u16),
    VolumeUp,
    VolumeDown,
    Mute,
    Language,
    Lock(bool, bool),
    Native(u16, bool),
}

pub static WIN_ONLY: AtomicBool = AtomicBool::new(false);
pub static WIN: AtomicBool = AtomicBool::new(false);
pub static THEIR_START: AtomicBool = AtomicBool::new(false);
pub static ALT_TAB: AtomicBool = AtomicBool::new(false);
pub static SAME_APP: AtomicBool = AtomicBool::new(false);
pub static VOLUME: AtomicBool = AtomicBool::new(false);
pub static CLIPS: AtomicBool = AtomicBool::new(false);
pub static SEARCH: AtomicBool = AtomicBool::new(false);
pub static NOTES: AtomicBool = AtomicBool::new(false);
pub static LANGUAGE: AtomicU8 = AtomicU8::new(0);
pub static LOCKS: AtomicBool = AtomicBool::new(false);
pub static SWITCHING: AtomicBool = AtomicBool::new(false);
static SNIP: AtomicU64 = AtomicU64::new(0);

pub fn since_snip() -> Option<u64> {
    let at = SNIP.load(Ordering::Relaxed);
    (at != 0).then(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()).saturating_sub(at))
}

#[cfg(target_os = "macos")]
const MODIFIER_MASK: u64 = FLAG_SHIFT | FLAG_CONTROL | FLAG_ALTERNATE | FLAG_COMMAND;
#[cfg(target_os = "macos")]
const FLAG_SHIFT: u64 = 0x0002_0000;
#[cfg(target_os = "macos")]
const FLAG_CONTROL: u64 = 0x0004_0000;
#[cfg(target_os = "macos")]
const FLAG_ALTERNATE: u64 = 0x0008_0000;
#[cfg(target_os = "macos")]
const FLAG_COMMAND: u64 = 0x0010_0000;
#[cfg(target_os = "macos")]
const KEY_V: u16 = 9;
#[cfg(target_os = "macos")]
const KEY_RETURN: u16 = 36;

#[cfg(target_os = "macos")]
fn modifier_flags(with: &[VIRTUAL_KEY]) -> Option<u64> {
    let mut flags = 0u64;
    for key in with {
        flags |= match key.0 {
            0x5B | 0x5C => FLAG_COMMAND,
            0x10 | 0xA0 | 0xA1 => FLAG_SHIFT,
            0x11 | 0xA2 | 0xA3 => FLAG_CONTROL,
            0x12 | 0xA4 | 0xA5 => FLAG_ALTERNATE,
            _ => return None,
        };
    }
    Some(flags)
}

#[cfg(target_os = "macos")]
fn mac_keycode(key: u16) -> Option<u16> {
    let code = match key {
        0x08 => 51,
        0x09 => 48,
        0x0D => 36,
        0x1B => 53,
        0x20 => 49,
        0x25 => 123,
        0x26 => 126,
        0x27 => 124,
        0x28 => 125,
        0x2E => 117,
        0x30..=0x39 => [29, 18, 19, 20, 21, 23, 22, 26, 28, 25][(key - 0x30) as usize],
        0x41..=0x5A => [0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7, 16, 6][(key - 0x41) as usize],
        0x70..=0x7B => [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111][(key - 0x70) as usize],
        _ => return None,
    };
    Some(code)
}

#[cfg(target_os = "macos")]
fn modifiers_held(flags: u64) -> bool {
    flags & MODIFIER_MASK != 0
}

#[cfg(target_os = "macos")]
fn pasting_flags(flags: u64, v_down: bool) -> bool {
    flags & FLAG_COMMAND != 0 && v_down
}

pub fn shortcut(with: &[VIRTUAL_KEY], key: VIRTUAL_KEY) -> bool {
    #[cfg(target_os = "macos")]
    {
        if modifiers_held(crate::soft::mac::flags_state()) {
            return false;
        }
        let Some(flags) = modifier_flags(with) else {
            return false;
        };
        let Some(code) = mac_keycode(key.0) else {
            return false;
        };
        crate::soft::mac::post_shortcut(code, flags)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (with, key);
        false
    }
}

pub fn paste() {
    if cfg!(target_os = "macos") {
        let _ = crate::soft::common::output("osascript", &["-e", "tell application \"System Events\" to keystroke \"v\" using command down"]);
    } else {
        let _ = crate::soft::common::output("xdotool", &["key", "ctrl+v"]);
    }
}

pub struct Right;

impl Right {
    pub fn earn() -> Right {
        Right
    }
}

pub fn busy() -> bool {
    #[cfg(target_os = "macos")]
    {
        modifiers_held(crate::soft::mac::flags_state()) || crate::soft::mac::key_state(KEY_V) || crate::soft::mac::key_state(KEY_RETURN)
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub fn pasting_by_hand() -> bool {
    #[cfg(target_os = "macos")]
    {
        pasting_flags(crate::soft::mac::flags_state(), crate::soft::mac::key_state(KEY_V))
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub fn start(_post: Post<Key>) {}

pub fn stop() {}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn windows_virtual_keys_map_to_mac_modifiers() {
        assert_eq!(modifier_flags(&[VIRTUAL_KEY(0x5B), VIRTUAL_KEY(0xA2)]), Some(FLAG_COMMAND | FLAG_CONTROL));
        assert_eq!(modifier_flags(&[VIRTUAL_KEY(0x10)]), Some(FLAG_SHIFT));
        assert_eq!(modifier_flags(&[VIRTUAL_KEY(0x12)]), Some(FLAG_ALTERNATE));
        assert_eq!(modifier_flags(&[]), Some(0));
        assert_eq!(modifier_flags(&[VIRTUAL_KEY(0x41)]), None);
    }

    #[test]
    fn virtual_keys_map_to_ansi_keycodes() {
        assert_eq!(
            [0x41, 0x5A, 0x30, 0x39, 0x70, 0x7B, 0x25, 0x27, 0x08, 0x1B].map(mac_keycode),
            [Some(0), Some(6), Some(29), Some(25), Some(122), Some(111), Some(123), Some(124), Some(51), Some(53)]
        );
        assert_eq!(mac_keycode(0xFF), None);
    }

    #[test]
    fn modifier_and_paste_flags_are_read() {
        assert!(modifiers_held(FLAG_SHIFT));
        assert!(modifiers_held(FLAG_CONTROL | 0x1));
        assert!(!modifiers_held(0x0001_0000));
        assert!(pasting_flags(FLAG_COMMAND, true));
        assert!(!pasting_flags(FLAG_COMMAND, false));
        assert!(!pasting_flags(FLAG_CONTROL, true));
    }
}
