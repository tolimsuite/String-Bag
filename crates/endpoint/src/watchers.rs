use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

#[derive(Default)]
pub(crate) struct MonitorWatcher {
    watcher: Option<RecommendedWatcher>,
    receiver: Option<Receiver<notify::Result<Event>>>,
    requested: Vec<PathBuf>,
    watched: Vec<PathBuf>,
}

impl MonitorWatcher {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn ensure(&mut self, roots: &[PathBuf]) -> Result<(), String> {
        if roots == self.requested.as_slice() && (self.watcher.is_some() || roots.is_empty()) {
            return Ok(());
        }
        self.rebuild(roots)
    }

    fn rebuild(&mut self, roots: &[PathBuf]) -> Result<(), String> {
        self.watcher = None;
        self.receiver = None;
        self.watched.clear();
        self.requested = roots.to_vec();
        if roots.is_empty() {
            return Ok(());
        }
        let (sender, receiver) = channel();
        let mut watcher = notify::recommended_watcher(move |result| {
            let _ = sender.send(result);
        })
        .map_err(|error| format!("create file watcher: {error}"))?;
        let mut watched = Vec::new();
        let mut errors = Vec::new();
        for root in roots {
            match watcher.watch(root, RecursiveMode::Recursive) {
                Ok(()) => watched.push(root.clone()),
                Err(error) => errors.push(format!("{}: {error}", root.display())),
            }
        }
        if watched.is_empty() {
            return Err(errors.join("; "));
        }
        self.watched = watched;
        self.watcher = Some(watcher);
        self.receiver = Some(receiver);
        Ok(())
    }

    pub(crate) fn requested_roots(&self) -> &[PathBuf] {
        &self.requested
    }

    pub(crate) fn is_active(&self) -> bool {
        self.watcher.is_some()
    }

    pub(crate) fn clear(&mut self) {
        self.watcher = None;
        self.receiver = None;
        self.requested.clear();
        self.watched.clear();
    }

    pub(crate) fn drain(&mut self) -> Vec<notify::Result<Event>> {
        let mut events = Vec::new();
        let Some(receiver) = &self.receiver else {
            return events;
        };
        while events.len() < 512 {
            match receiver.try_recv() {
                Ok(result) => events.push(result),
                Err(_) => break,
            }
        }
        events
    }
}

pub(crate) struct Debouncer {
    window: Duration,
    recent: HashMap<PathBuf, Instant>,
}

impl Debouncer {
    pub(crate) fn new(window: Duration) -> Self {
        Self {
            window,
            recent: HashMap::new(),
        }
    }

    pub(crate) fn should_emit(&mut self, path: &Path, now: Instant) -> bool {
        if self.recent.len() > 512 {
            let window = self.window;
            self.recent
                .retain(|_, timestamp| now.saturating_duration_since(*timestamp) < window);
        }
        if let Some(last) = self.recent.get(path)
            && now.saturating_duration_since(*last) < self.window
        {
            return false;
        }
        self.recent.insert(path.to_path_buf(), now);
        true
    }
}

pub(crate) fn classify_change(kind: &EventKind) -> Option<&'static str> {
    match kind {
        EventKind::Create(_) => Some("create"),
        EventKind::Modify(ModifyKind::Name(_)) => Some("rename"),
        EventKind::Modify(_) => Some("modify"),
        EventKind::Remove(_) => Some("remove"),
        EventKind::Access(_) | EventKind::Any | EventKind::Other => None,
    }
}

pub(crate) fn event_paths<'a>(event: &'a Event, change: &str) -> Vec<&'a Path> {
    if change == "rename" {
        return event
            .paths
            .last()
            .map(|path| vec![path.as_path()])
            .unwrap_or_default();
    }
    event.paths.iter().map(PathBuf::as_path).collect()
}

pub(crate) fn sensitive_extension_for_path(path: &Path, extensions: &[String]) -> Option<String> {
    if path.is_dir() {
        return None;
    }
    let extension = file_extension_lower(path)?;
    extensions
        .iter()
        .find(|candidate| candidate.eq_ignore_ascii_case(&extension))
        .map(|_| extension)
}

pub(crate) fn file_extension_lower(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if let Some(extension) = path.extension().and_then(|value| value.to_str())
        && !extension.is_empty()
    {
        return Some(extension.to_ascii_lowercase());
    }
    let hidden = name.strip_prefix('.')?;
    if hidden.is_empty() || hidden.contains('.') {
        return None;
    }
    Some(hidden.to_ascii_lowercase())
}

pub(crate) fn default_watched_directories() -> Vec<PathBuf> {
    let Some(user_dirs) = directories::UserDirs::new() else {
        return Vec::new();
    };
    [
        user_dirs.desktop_dir(),
        user_dirs.document_dir(),
        user_dirs.download_dir(),
    ]
    .into_iter()
    .flatten()
    .filter(|path| path.is_dir())
    .map(Path::to_path_buf)
    .collect()
}

pub(crate) fn watched_roots(configured: &[String]) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = if configured.is_empty() {
        default_watched_directories()
    } else {
        configured
            .iter()
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .collect()
    };
    roots.sort();
    roots.dedup();
    roots
}

pub(crate) fn removable_mount_roots() -> Vec<PathBuf> {
    let mut roots = platform_removable_roots();
    roots.sort();
    roots.dedup();
    roots
}

#[cfg(target_os = "macos")]
fn platform_removable_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let Ok(entries) = std::fs::read_dir("/Volumes") else {
        return roots;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() || !path.is_dir() {
            continue;
        }
        if std::fs::canonicalize(&path)
            .map(|real| real == Path::new("/"))
            .unwrap_or(false)
        {
            continue;
        }
        roots.push(path);
    }
    roots
}

#[cfg(target_os = "linux")]
fn platform_removable_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    collect_child_directories(Path::new("/media"), 2, &mut roots);
    collect_child_directories(Path::new("/run/media"), 2, &mut roots);
    collect_child_directories(Path::new("/mnt"), 1, &mut roots);
    roots
}

#[cfg(target_os = "linux")]
fn collect_child_directories(directory: &Path, depth: usize, roots: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            roots.push(path.clone());
            collect_child_directories(&path, depth - 1, roots);
        }
    }
}

#[cfg(target_os = "windows")]
fn platform_removable_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() else {
        return roots;
    };
    for disk in &disks {
        if disk.is_removable() {
            let mount_point = disk.mount_point();
            if mount_point.is_dir() {
                roots.push(mount_point.to_path_buf());
            }
        }
    }
    roots
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn platform_removable_roots() -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use notify::event::{
        AccessKind, AccessMode, CreateKind, DataChange, ModifyKind, RemoveKind, RenameMode,
    };
    use uuid::Uuid;

    use super::*;

    #[test]
    fn classifies_notify_events_into_changes() {
        assert_eq!(
            classify_change(&EventKind::Create(CreateKind::File)),
            Some("create")
        );
        assert_eq!(
            classify_change(&EventKind::Modify(ModifyKind::Data(DataChange::Content))),
            Some("modify")
        );
        assert_eq!(
            classify_change(&EventKind::Modify(ModifyKind::Name(RenameMode::Both))),
            Some("rename")
        );
        assert_eq!(
            classify_change(&EventKind::Remove(RemoveKind::File)),
            Some("remove")
        );
        assert_eq!(
            classify_change(&EventKind::Access(AccessKind::Open(AccessMode::Read))),
            None
        );
    }

    #[test]
    fn debouncer_suppresses_repeat_events_within_window() {
        let mut debouncer = Debouncer::new(Duration::from_secs(30));
        let path = Path::new("/tmp/secret.pdf");
        let start = Instant::now();
        assert!(debouncer.should_emit(path, start));
        assert!(!debouncer.should_emit(path, start + Duration::from_secs(10)));
        assert!(debouncer.should_emit(path, start + Duration::from_secs(31)));
    }

    #[test]
    fn matches_sensitive_extensions_case_insensitively() {
        let extensions = vec!["pdf".to_string(), "env".to_string()];
        assert_eq!(
            sensitive_extension_for_path(Path::new("/tmp/Report.PDF"), &extensions).as_deref(),
            Some("pdf")
        );
        assert_eq!(
            sensitive_extension_for_path(Path::new("/tmp/.env"), &extensions).as_deref(),
            Some("env")
        );
        assert!(sensitive_extension_for_path(Path::new("/tmp/notes.md"), &extensions).is_none());
        let directory = std::env::temp_dir().join(format!("endpoint-dir-{}.pdf", Uuid::new_v4()));
        std::fs::create_dir_all(&directory).unwrap();
        assert!(sensitive_extension_for_path(&directory, &extensions).is_none());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn watched_roots_skip_missing_directories() {
        let existing = std::env::temp_dir().join(format!("endpoint-watch-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&existing).unwrap();
        let missing = existing.join("missing");
        let roots = watched_roots(&[
            existing.to_string_lossy().into_owned(),
            missing.to_string_lossy().into_owned(),
        ]);
        assert_eq!(roots, vec![existing.clone()]);
        let _ = std::fs::remove_dir_all(existing);
    }
}
