use crate::Post;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Desk {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desks {
    pub all: Vec<Desk>,
    pub shown: usize,
}

impl Default for Desks {
    fn default() -> Self {
        Self { all: vec![Desk { id: "main".into(), name: String::new() }], shown: 0 }
    }
}

fn linux_desks() -> Option<Desks> {
    let output = crate::soft::common::output("wmctrl", &["-d"])?;
    let mut all = Vec::new();
    let mut shown = 0;
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(index) = parts.next() else {
            continue;
        };
        if index.parse::<usize>().is_err() {
            continue;
        }
        let rest: Vec<&str> = parts.collect();
        let active = rest.contains(&"*");
        let name = rest.iter().rev().find(|part| !part.contains(':') && !["*", "-"].contains(part)).map_or(String::new(), |s| (*s).to_string());
        let at = all.len();
        if active {
            shown = at;
        }
        all.push(Desk { id: index.to_string(), name });
    }
    if all.is_empty() {
        None
    } else {
        Some(Desks { all, shown })
    }
}

fn read_desks() -> Desks {
    if cfg!(target_os = "macos") {
        Desks::default()
    } else {
        linux_desks().unwrap_or_default()
    }
}

pub struct Watch(Arc<AtomicBool>);

impl Drop for Watch {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub fn watch(post: Post<Desks>) -> Option<Watch> {
    if cfg!(target_os = "macos") {
        post(Desks::default());
        return None;
    }
    let initial = read_desks();
    post(initial.clone());
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    crate::util::thread("desks", move || {
        let mut last = initial;
        while !flag.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(800));
            let now = read_desks();
            if now != last {
                last = now.clone();
                post(now);
            }
        }
    });
    Some(Watch(stop))
}

pub fn go(by: isize) -> bool {
    if cfg!(target_os = "macos") {
        return false;
    }
    let desks = read_desks();
    let len = desks.all.len();
    if len == 0 {
        return false;
    }
    let at = (desks.shown as isize + by).rem_euclid(len as isize) as usize;
    crate::soft::common::output("wmctrl", &["-s", &at.to_string()]).is_some()
}

pub fn add() -> bool {
    if cfg!(target_os = "macos") {
        return false;
    }
    let len = read_desks().all.len().max(1);
    crate::soft::common::output("wmctrl", &["-n", &(len + 1).to_string()]).is_some()
}

pub fn close() -> bool {
    if cfg!(target_os = "macos") {
        return false;
    }
    let len = read_desks().all.len();
    if len <= 1 {
        return false;
    }
    crate::soft::common::output("wmctrl", &["-n", &(len - 1).to_string()]).is_some()
}

pub fn task_view() -> bool {
    if cfg!(target_os = "macos") {
        crate::soft::common::launch("osascript", &["-e", "tell application \"Mission Control\" to launch"])
    } else {
        crate::soft::common::launch("xdotool", &["key", "super"])
    }
}
