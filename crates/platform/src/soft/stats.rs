use smooth_core::stats::{top as rank, Sample};
pub use smooth_core::stats::{By, Instance, Process};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use sysinfo::{Disks, Gpus, Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gpu {
    pub id: u64,
    pub name: String,
    pub load: f32,
    pub used: u64,
    pub total: u64,
    pub celsius: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
    pub busy: f32,
}

impl Disk {
    pub fn name(&self) -> String {
        if self.label.is_empty() {
            smooth_core::i18n::tr("Disk").to_string()
        } else {
            self.label.clone()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    pub cpu: f32,
    pub uptime: i64,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disks: Vec<Disk>,
    pub down: f64,
    pub up: f64,
    pub adapter: String,
    pub gpus: Vec<Gpu>,
}

#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub disks: bool,
    pub disk_activity: bool,
    pub adapter: String,
    pub gpu: bool,
    pub card: String,
    pub celsius: bool,
    pub top: Option<(By, HashSet<u32>)>,
}

pub struct Sampler {
    system: Option<System>,
    networks: Option<Networks>,
    disks: Option<Disks>,
    gpus: Option<Gpus>,
    net_at: Option<(Instant, u64, u64)>,
    disk_at: Option<Instant>,
    process_at: Option<Instant>,
    samples: Vec<Sample>,
    gpu_by_pid: HashMap<u32, f32>,
}

impl Default for Sampler {
    fn default() -> Self {
        Self { system: System::new().ok(), networks: None, disks: None, gpus: None, net_at: None, disk_at: None, process_at: None, samples: Vec::new(), gpu_by_pid: HashMap::new() }
    }
}

fn gpu_id(id: &sysinfo::PCI, index: usize) -> u64 {
    if id.domain == u32::MAX {
        return index as u64 + 1;
    }
    (u64::from(id.domain) << 32) | (u64::from(id.bus) << 16) | (u64::from(id.device) << 8) | u64::from(id.function)
}

fn letter_for(label: &str, index: usize) -> char {
    label.chars().find(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase()).unwrap_or_else(|| (b'A' + (index % 26) as u8) as char)
}

fn disk_list(disks: &mut Disks, activity: bool, last: &mut Option<Instant>) -> Vec<Disk> {
    disks.refresh(true);
    let now = Instant::now();
    let elapsed = last.map(|t| now.duration_since(t).as_secs_f64().max(0.001)).unwrap_or(1.0);
    *last = Some(now);
    let mut out = Vec::new();
    for (index, disk) in disks.iter().enumerate() {
        let mount = disk.mount_point().to_string_lossy().into_owned();
        if mount.starts_with("/System/Volumes/") || disk.total_space() == 0 {
            continue;
        }
        let raw_name = disk.name().to_string_lossy().into_owned();
        let mut label = if raw_name.starts_with("/dev/") || raw_name.is_empty() { mount.clone() } else { raw_name };
        if mount == "/" && (label.is_empty() || label == "/") {
            label = "Disk".into();
        }
        let usage = disk.usage();
        let busy = if activity {
            let bytes = usage.read_bytes.saturating_add(usage.written_bytes);
            (bytes as f64 / elapsed / (500.0 * 1024.0 * 1024.0)).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        out.push(Disk { letter: letter_for(&label, index), label, free: disk.available_space(), total: disk.total_space(), busy });
    }
    out
}

fn total_traffic(networks: &Networks, adapter: &str) -> (Option<(u64, u64)>, String) {
    let mut sum = (0u64, 0u64);
    let mut found = false;
    let mut single = (0u64, 0u64);
    let mut single_found = false;
    for (name, data) in networks {
        let name = name.to_string_lossy();
        if name == "lo" || name == "lo0" || name.starts_with("lo") {
            continue;
        }
        let received = data.total_received();
        let transmitted = data.total_transmitted();
        if !adapter.is_empty() && name == adapter {
            single = (received, transmitted);
            single_found = true;
        }
        sum.0 = sum.0.saturating_add(received);
        sum.1 = sum.1.saturating_add(transmitted);
        found = true;
    }
    if !adapter.is_empty() {
        if single_found {
            return (Some(single), adapter.to_string());
        }
    } else if found {
        return (Some(sum), String::new());
    }
    (None, String::new())
}

impl Sampler {
    pub fn sample(&mut self, ask: &Ask) -> Stats {
        if self.system.is_none() {
            self.system = System::new().ok();
        }
        let Some(system) = self.system.as_mut() else {
            return Stats::default();
        };
        system.refresh_cpu_all();
        system.refresh_memory();
        let cores = system.cpus().len().max(1) as f32;
        let cpu = if cores > 0.0 { (system.global_cpu_usage() / 100.0).clamp(0.0, 1.0) } else { 0.0 };
        let uptime = System::uptime().unwrap_or(0) as i64;
        let mut stats = Stats { cpu, uptime, mem_used: system.used_memory(), mem_total: system.total_memory(), disks: Vec::new(), down: 0.0, up: 0.0, adapter: String::new(), gpus: Vec::new() };
        if ask.disks {
            if self.disks.is_none() {
                self.disks = Disks::new_with_refreshed_list().ok();
            }
            if let Some(disks) = self.disks.as_mut() {
                stats.disks = disk_list(disks, ask.disk_activity, &mut self.disk_at);
            }
        }
        if self.networks.is_none() {
            self.networks = Networks::new_with_refreshed_list().ok();
        }
        if let Some(networks) = self.networks.as_mut() {
            networks.refresh(true);
            let (totals, adapter) = total_traffic(networks, &ask.adapter);
            stats.adapter = adapter;
            if let Some((received, transmitted)) = totals {
                let now = Instant::now();
                if let Some((at, old_received, old_transmitted)) = self.net_at {
                    let seconds = now.duration_since(at).as_secs_f64().max(0.001);
                    stats.down = received.saturating_sub(old_received) as f64 / seconds;
                    stats.up = transmitted.saturating_sub(old_transmitted) as f64 / seconds;
                }
                self.net_at = Some((now, received, transmitted));
            }
        }
        if ask.gpu {
            if self.gpus.is_none() {
                self.gpus = Gpus::new_with_refreshed_list().ok();
            }
            if let Some(gpus) = self.gpus.as_mut() {
                gpus.refresh(true);
                let mut list: Vec<Gpu> = gpus
                    .iter()
                    .enumerate()
                    .map(|(index, gpu)| Gpu {
                        id: gpu_id(gpu.pci(), index),
                        name: gpu.model().or_else(|| gpu.vendor()).unwrap_or("GPU").to_string(),
                        load: gpu.usage().map_or(0.0, |u| (u / 100.0).clamp(0.0, 1.0)),
                        used: gpu.used_memory().unwrap_or(0),
                        total: gpu.total_memory().unwrap_or(0),
                        celsius: None,
                    })
                    .collect();
                list.sort_by(|a, b| b.load.total_cmp(&a.load));
                if !ask.card.is_empty() {
                    list.sort_by_key(|g| !g.name.eq_ignore_ascii_case(&ask.card));
                }
                stats.gpus = list;
            }
        }
        stats
    }

    pub fn rest(&mut self) {
        self.net_at = None;
        self.process_at = None;
        self.samples.clear();
        self.gpu_by_pid.clear();
    }

    pub fn clear_top(&mut self) {
        self.process_at = None;
        self.samples.clear();
        self.gpu_by_pid.clear();
    }

    fn refresh_processes(&mut self) {
        if self.process_at.is_some_and(|at| at.elapsed() < Duration::from_millis(300)) && !self.samples.is_empty() {
            return;
        }
        let Some(system) = self.system.as_mut() else {
            return;
        };
        let cores = system.cpus().len().max(1) as f32;
        let kind = ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(UpdateKind::OnlyIfNotSet).with_gpu_usage();
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        let mut samples = Vec::new();
        let mut gpu_by_pid = HashMap::new();
        for (pid, process) in system.processes() {
            let exe = process.exe().map(|p| p.to_string_lossy().into_owned()).filter(|p| !p.is_empty()).unwrap_or_else(|| process.name().to_string_lossy().into_owned());
            let id = Instance { pid: pid.as_u32(), started: process.start_time() };
            samples.push(Sample { id, parent: process.parent().map_or(0, |p| p.as_u32()), exe, cpu: (process.cpu_usage() / (100.0 * cores)).clamp(0.0, 1.0), memory: process.memory() });
            if let Some(gpu) = process.gpu_usage() {
                gpu_by_pid.insert(pid.as_u32(), gpu / 100.0);
            }
        }
        self.samples = samples;
        self.gpu_by_pid = gpu_by_pid;
        self.process_at = Some(Instant::now());
    }

    pub fn top(&mut self, n: usize, by: By, windows: &HashSet<u32>) -> Vec<Process> {
        self.refresh_processes();
        if self.samples.is_empty() {
            return Vec::new();
        }
        let gpu = &self.gpu_by_pid;
        rank(&self.samples, windows, n, by, |ids| ids.iter().filter_map(|id| gpu.get(&id.pid)).sum())
    }
}

pub fn may_end(p: &Process) -> bool {
    if p.exe.is_empty() || !p.exe.starts_with('/') {
        return false;
    }
    let lower = p.exe.to_ascii_lowercase();
    let name = lower.rsplit('/').next().unwrap_or_default();
    let protected = [
        "launchd",
        "kernel_task",
        "windowserver",
        "loginwindow",
        "dock",
        "finder",
        "system",
        "systemd",
        "init",
        "gnome-shell",
        "plasmashell",
        "xfce4-session",
        "kwin_wayland",
        "kwin_x11",
        "cinnamon",
        "mate-panel",
        "lxqt-panel",
        "xfwm4",
        "openbox",
        "wayland",
        "weston",
        "sddm",
        "gdm",
        "gdm3",
        "lightdm",
        "sway",
        "hyprland",
    ];
    if protected.contains(&name) {
        return false;
    }
    if let Ok(own) = std::env::current_exe() {
        if own.to_string_lossy().eq_ignore_ascii_case(&p.exe) {
            return false;
        }
    }
    true
}

pub fn end(p: &Process) -> bool {
    if !may_end(p) {
        return false;
    }
    let Ok(system) = System::new_all() else {
        return false;
    };
    let mut ended = false;
    for id in &p.all {
        let Some(process) = system.process(Pid::from_u32(id.pid)) else {
            continue;
        };
        if id.started != 0 && process.start_time() != id.started {
            continue;
        }
        ended |= process.kill();
    }
    ended
}

#[derive(Clone, Debug, PartialEq)]
pub struct Adapter {
    pub id: String,
    pub name: String,
}

pub fn adapters() -> Vec<Adapter> {
    let Ok(networks) = Networks::new_with_refreshed_list() else {
        return Vec::new();
    };
    networks
        .iter()
        .filter(|(name, _)| *name != "lo" && *name != "lo0")
        .map(|(name, data)| {
            let name = name.to_string_lossy().into_owned();
            let mut encoded = String::new();
            for address in data.ip_networks() {
                if !encoded.is_empty() {
                    encoded.push_str(", ");
                }
                encoded.push_str(&address.addr.to_string());
            }
            Adapter { id: name.clone(), name: if encoded.is_empty() { name.clone() } else { format!("{name} ({encoded})") } }
        })
        .collect()
}

pub fn disks() -> Vec<Disk> {
    let Ok(mut disks) = Disks::new_with_refreshed_list() else {
        return Vec::new();
    };
    let mut last = None;
    disk_list(&mut disks, false, &mut last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_letters_are_derived_from_labels() {
        assert_eq!(letter_for("Holiday", 0), 'H');
        assert_eq!(letter_for("123", 2), 'C');
        let disk = Disk { letter: 'E', label: "Holiday".into(), free: 1, total: 2, busy: 0.0 };
        assert_eq!(disk.name(), "Holiday");
    }

    #[test]
    fn current_process_is_not_protected_from_display_but_never_ends() {
        let process = Process { exe: "/usr/bin/true".into(), ..Default::default() };
        assert!(may_end(&process));
        let protected = Process { exe: "/sbin/launchd".into(), ..Default::default() };
        assert!(!may_end(&protected));
    }
}
