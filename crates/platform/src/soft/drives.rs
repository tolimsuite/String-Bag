use crate::stats::Disk;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use sysinfo::Disks;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Drive {
    pub number: u32,
    pub disks: Vec<Disk>,
}

impl Drive {
    pub fn name(&self) -> String {
        self.disks.iter().map(Disk::name).collect::<Vec<_>>().join(", ")
    }

    pub fn free(&self) -> Option<u64> {
        self.disks.iter().any(|d| d.total > 0).then(|| self.disks.iter().map(|d| d.free).sum())
    }
}

fn mounts() -> &'static Mutex<HashMap<u32, String>> {
    static MOUNTS: OnceLock<Mutex<HashMap<u32, String>>> = OnceLock::new();
    MOUNTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn letter_for(label: &str, index: usize) -> char {
    label.chars().find(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase()).unwrap_or_else(|| (b'A' + (index % 26) as u8) as char)
}

pub fn list() -> Vec<Drive> {
    let Ok(disks) = Disks::new_with_refreshed_list() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut map = HashMap::new();
    for disk in disks.iter().filter(|d| d.is_removable()).take(64) {
        let mount = disk.mount_point().to_string_lossy().into_owned();
        if mount.is_empty() {
            continue;
        }
        let raw = disk.name().to_string_lossy().into_owned();
        let label = if raw.starts_with("/dev/") || raw.is_empty() { mount.clone() } else { raw };
        let number = out.len() as u32 + 1;
        let letter = letter_for(&label, out.len());
        let entry = Disk { letter, label, free: disk.available_space(), total: disk.total_space(), busy: 0.0 };
        map.insert(number, mount);
        out.push(Drive { number, disks: vec![entry] });
    }
    if let Ok(mut shared) = mounts().lock() {
        *shared = map;
    }
    out
}

pub fn eject(d: &Drive) -> bool {
    let mount = mounts().lock().ok().and_then(|m| m.get(&d.number).cloned());
    let Some(mount) = mount else {
        return false;
    };
    if cfg!(target_os = "macos") {
        crate::soft::common::output("diskutil", &["eject", &mount]).is_some()
    } else if crate::soft::common::output("umount", &[&mount]).is_some() {
        true
    } else {
        crate::soft::common::output("gio", &["mount", "-u", &mount]).is_some()
    }
}
