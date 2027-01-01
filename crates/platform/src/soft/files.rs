use crate::{Error, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct Watch {
    stop: Arc<AtomicBool>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn snapshot(dir: &Path, depth: usize, out: &mut BTreeMap<PathBuf, (u64, i64)>) {
    if depth > 8 || out.len() > 4096 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(meta) = entry.metadata() {
            let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
            out.insert(path.clone(), (meta.len(), modified));
            if meta.is_dir() {
                snapshot(&path, depth + 1, out);
            }
        }
    }
}

pub fn watch(dir: &Path, mut post: impl FnMut() + Send + 'static) -> Option<Watch> {
    if !dir.is_dir() {
        return None;
    }
    let mut before = BTreeMap::new();
    snapshot(dir, 0, &mut before);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let root = dir.to_path_buf();
    crate::util::thread("files watch", move || {
        let mut last = before;
        while !flag.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let mut now = BTreeMap::new();
            snapshot(&root, 0, &mut now);
            if now != last {
                last = now;
                post();
            }
        }
    });
    Some(Watch { stop })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

pub fn everything(_query: &str, _max: usize) -> Option<Vec<Hit>> {
    None
}

fn words(query: &str) -> Vec<String> {
    query.split_whitespace().map(|w| w.to_lowercase()).filter(|w| !w.is_empty()).collect()
}

fn useful_dir(name: &str) -> bool {
    if name.starts_with('.') {
        return false;
    }
    !matches!(name.to_lowercase().as_str(), "library" | "node_modules" | "__pycache__" | "appdata" | "applications")
}

fn search_dir(root: &Path, terms: &[String], max: usize, out: &mut Vec<Hit>) {
    let mut queue = vec![(root.to_path_buf(), 0usize)];
    let mut seen = 0usize;
    while let Some((dir, depth)) = queue.pop() {
        if out.len() >= max || seen >= 250_000 || depth > 10 {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen >= 250_000 || out.len() >= max {
                break;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_lowercase();
            if terms.iter().all(|term| lower.contains(term)) {
                out.push(Hit { name: name.clone(), path: entry.path().to_string_lossy().into_owned(), folder: file_type.is_dir() });
                if out.len() >= max {
                    break;
                }
            }
            if file_type.is_dir() && useful_dir(&name) {
                queue.push((entry.path(), depth + 1));
            }
        }
    }
}

pub fn search(query: &str, max: usize) -> Result<Vec<Hit>> {
    let terms = words(query);
    if terms.is_empty() || max == 0 {
        return Ok(Vec::new());
    }
    let Some(home) = crate::soft::common::home_dir() else {
        return Err(Error::new("home directory is not known"));
    };
    let mut out = Vec::new();
    search_dir(&home, &terms, max, &mut out);
    Ok(out)
}

pub fn elsewhere(_query: &str, _max: usize) -> Vec<Hit> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_are_split_into_lowercase_words() {
        assert_eq!(words("  Photo  Summer "), ["photo", "summer"]);
        assert!(words("   ").is_empty());
    }

    #[test]
    fn hidden_and_generated_folders_are_skipped() {
        assert!(!useful_dir(".git"));
        assert!(!useful_dir("Library"));
        assert!(!useful_dir("node_modules"));
        assert!(useful_dir("Documents"));
    }
}
