use crate::Post;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub path: String,
    pub bytes: u64,
}

static WATCH: AtomicU32 = AtomicU32::new(0);

pub fn stop() {
    WATCH.fetch_add(1, Ordering::Relaxed);
}

fn unfinished(name: &str) -> bool {
    let lower = name.to_lowercase();
    [".crdownload", ".part", ".partial", ".opdownload", ".download", ".tmp", ".!ut", ".!qb"].iter().any(|end| lower.ends_with(end))
}

fn downloads_dir() -> Option<PathBuf> {
    let home = crate::soft::common::home_dir()?;
    let path = home.join("Downloads");
    path.is_dir().then_some(path)
}

fn snapshot(dir: &std::path::Path) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_file() {
            out.insert(name, meta.len());
        }
    }
    out
}

fn completed(previous: &BTreeMap<String, u64>, current: &BTreeMap<String, u64>) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for (name, size) in current {
        if previous.contains_key(name) || unfinished(name) {
            continue;
        }
        out.push((name.clone(), *size));
    }
    out
}

pub fn watch(post: Post<Download>) {
    let Some(dir) = downloads_dir() else {
        return;
    };
    let generation = WATCH.fetch_add(1, Ordering::Relaxed) + 1;
    crate::util::thread("downloads", move || {
        let mut last = snapshot(&dir);
        while WATCH.load(Ordering::Relaxed) == generation {
            std::thread::sleep(std::time::Duration::from_millis(700));
            if WATCH.load(Ordering::Relaxed) != generation {
                break;
            }
            let now = snapshot(&dir);
            for (name, bytes) in completed(&last, &now) {
                post(Download { path: dir.join(name).to_string_lossy().into_owned(), bytes });
            }
            last = now;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completed_downloads_are_recognized_after_rename() {
        let previous = BTreeMap::from([("report.pdf.crdownload".to_string(), 100), ("old.txt".to_string(), 10)]);
        let current = BTreeMap::from([("report.pdf".to_string(), 120), ("old.txt".to_string(), 10)]);
        assert_eq!(completed(&previous, &current), vec![("report.pdf".to_string(), 120)]);
        let still = BTreeMap::from([("report.pdf.crdownload".to_string(), 120)]);
        assert!(completed(&previous, &still).is_empty());
    }
}
