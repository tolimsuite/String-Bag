use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use url::Url;
use uuid::Uuid;

use crate::error::EndpointError;
use crate::model::{EndpointEvent, EventKind, Severity};
use crate::storage::{atomic_write, truncate_text};

const CURSOR_FILE_NAME: &str = "browser-history-cursor.json";
const CURSOR_SCHEMA_VERSION: u32 = 1;
const MAX_CURSOR_ENTRIES: usize = 256;
const CURSOR_OVERLAP_MS: i64 = 1_000;
const MAX_URL_CHARS: usize = 1024;
const MAX_TITLE_CHARS: usize = 1024;
const MAX_SUMMARY_CHARS: usize = 512;
const MAX_DOMAIN_CHARS: usize = 255;
const MAX_PROFILE_CHARS: usize = 256;
const MAX_DETAILS_BYTES: usize = 16_384;
const CHROMIUM_EPOCH_OFFSET_US: i64 = 11_644_473_600_000_000;
const SAFARI_EPOCH_OFFSET_SECS: f64 = 978_307_200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum BrowserDatabaseKind {
    Chromium,
    Firefox,
    Safari,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BrowserDatabase {
    pub(crate) browser: String,
    pub(crate) profile: String,
    pub(crate) path: PathBuf,
    pub(crate) kind: BrowserDatabaseKind,
}

#[derive(Debug, Clone)]
pub(crate) struct BrowserRoot {
    pub(crate) path: PathBuf,
    pub(crate) browser: String,
    pub(crate) kind: BrowserDatabaseKind,
}

impl BrowserRoot {
    pub(crate) fn new(path: PathBuf, browser: &str, kind: BrowserDatabaseKind) -> Self {
        Self {
            path,
            browser: browser.to_string(),
            kind,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct VisitCursor {
    pub(crate) last_visited_at_ms: i64,
    pub(crate) last_visit_id: i64,
}

impl VisitCursor {
    fn accepts(&self, visited_at_ms: i64, visit_id: i64) -> bool {
        (visited_at_ms, visit_id) > (self.last_visited_at_ms, self.last_visit_id)
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CursorFile {
    #[serde(default = "cursor_schema_version")]
    schema_version: u32,
    #[serde(default)]
    cursors: BTreeMap<String, VisitCursor>,
}

fn cursor_schema_version() -> u32 {
    CURSOR_SCHEMA_VERSION
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: std::time::SystemTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DatabaseSignature {
    main: FileStamp,
    wal: Option<FileStamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HistoryReadError {
    PermissionDenied(String),
    Missing(String),
    Invalid(String),
}

impl HistoryReadError {
    fn is_permission_denied(&self) -> bool {
        matches!(self, Self::PermissionDenied(_))
    }

    fn is_missing(&self) -> bool {
        matches!(self, Self::Missing(_))
    }
}

impl std::fmt::Display for HistoryReadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PermissionDenied(detail) => write!(formatter, "permission denied: {detail}"),
            Self::Missing(detail) => write!(formatter, "history database missing: {detail}"),
            Self::Invalid(detail) => write!(formatter, "invalid history database: {detail}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PermissionDeniedDatabase {
    pub(crate) browser: String,
    pub(crate) profile: String,
    pub(crate) path: PathBuf,
}

impl PermissionDeniedDatabase {
    pub(crate) fn warning_event(&self, occurred_at: String) -> EndpointEvent {
        let browser = truncate_text(&self.browser, 256);
        let profile = truncate_text(&self.profile, MAX_PROFILE_CHARS);
        EndpointEvent {
            event_id: Uuid::new_v4().to_string(),
            kind: EventKind::System,
            occurred_at,
            app_name: None,
            window_title: None,
            url: None,
            domain: None,
            pid: None,
            process_name: None,
            file_path: None,
            severity: Some(Severity::Warning),
            summary: truncate_text(
                &format!("无法读取浏览器历史记录：{browser}"),
                MAX_SUMMARY_CHARS,
            ),
            details: json!({
                "browser": browser,
                "profile": profile,
                "permissionDenied": true,
            }),
        }
    }
}

#[derive(Debug)]
pub(crate) struct BrowserHistoryScan {
    pub(crate) events: Vec<EndpointEvent>,
    pub(crate) has_more: bool,
    pub(crate) permission_status: String,
    pub(crate) permission_denied: Vec<PermissionDeniedDatabase>,
    pub(crate) errors: Vec<String>,
}

pub(crate) struct BrowserHistoryMonitor {
    config_dir: PathBuf,
    cursors: BTreeMap<String, VisitCursor>,
    cursors_loaded: bool,
    cursors_dirty: bool,
    signatures: HashMap<String, DatabaseSignature>,
    catching_up: HashSet<String>,
}

impl BrowserHistoryMonitor {
    pub(crate) fn new(config_dir: PathBuf) -> Self {
        Self {
            config_dir,
            cursors: BTreeMap::new(),
            cursors_loaded: false,
            cursors_dirty: false,
            signatures: HashMap::new(),
            catching_up: HashSet::new(),
        }
    }

    pub(crate) fn scan(
        &mut self,
        databases: &[BrowserDatabase],
        per_database_limit: usize,
        global_limit: usize,
    ) -> Result<BrowserHistoryScan, EndpointError> {
        self.ensure_cursors_loaded()?;
        let mut ordered = databases.to_vec();
        ordered.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then_with(|| left.browser.cmp(&right.browser))
        });
        ordered.dedup_by(|left, right| left.path == right.path);

        let active_paths: HashSet<String> = ordered
            .iter()
            .map(|database| path_key(&database.path))
            .collect();
        self.signatures
            .retain(|path, _| active_paths.contains(path));
        self.catching_up.retain(|path| active_paths.contains(path));

        let mut events = Vec::new();
        let mut has_more = false;
        let mut permission_denied = Vec::new();
        let mut errors = Vec::new();
        let mut unprocessed_databases = false;

        for database in &ordered {
            let remaining = global_limit.saturating_sub(events.len());
            if remaining == 0 {
                unprocessed_databases = true;
                break;
            }
            let key = path_key(&database.path);
            let signature = match database_signature(&database.path) {
                Ok(signature) => signature,
                Err(error) if error.is_missing() => {
                    self.signatures.remove(&key);
                    self.catching_up.remove(&key);
                    continue;
                }
                Err(error) if error.is_permission_denied() => {
                    self.signatures.remove(&key);
                    permission_denied.push(PermissionDeniedDatabase {
                        browser: database.browser.clone(),
                        profile: database.profile.clone(),
                        path: database.path.clone(),
                    });
                    continue;
                }
                Err(error) => {
                    self.signatures.remove(&key);
                    errors.push(format!(
                        "browser history {}: {error}",
                        truncate_text(&database.browser, 64)
                    ));
                    continue;
                }
            };
            if !self.catching_up.contains(&key) && self.signatures.get(&key) == Some(&signature) {
                continue;
            }
            let database_limit = per_database_limit.min(remaining).max(1);
            let cursor = self.cursors.get(&key).copied();
            match scan_database(database, cursor.as_ref(), database_limit) {
                Ok(result) => {
                    if let Some(scanned) = result.scanned_cursor {
                        match self.cursors.get_mut(&key) {
                            Some(existing) => {
                                if (scanned.last_visited_at_ms, scanned.last_visit_id)
                                    > (existing.last_visited_at_ms, existing.last_visit_id)
                                {
                                    *existing = scanned;
                                    self.cursors_dirty = true;
                                }
                            }
                            None => {
                                self.cursors.insert(key.clone(), scanned);
                                self.cursors_dirty = true;
                            }
                        }
                    }
                    for visit in &result.visits {
                        if let Some(event) = visit_event(database, &key, visit) {
                            events.push(event);
                        }
                    }
                    if result.has_more {
                        self.signatures.remove(&key);
                        self.catching_up.insert(key);
                        has_more = true;
                    } else {
                        self.catching_up.remove(&key);
                        self.signatures.insert(key, signature);
                    }
                }
                Err(error) if error.is_missing() => {
                    self.signatures.remove(&key);
                    self.catching_up.remove(&key);
                }
                Err(error) if error.is_permission_denied() => {
                    self.signatures.remove(&key);
                    self.catching_up.remove(&key);
                    permission_denied.push(PermissionDeniedDatabase {
                        browser: database.browser.clone(),
                        profile: database.profile.clone(),
                        path: database.path.clone(),
                    });
                }
                Err(error) => {
                    self.signatures.remove(&key);
                    self.catching_up.remove(&key);
                    errors.push(format!(
                        "browser history {}: {error}",
                        truncate_text(&database.browser, 64)
                    ));
                }
            }
        }
        if unprocessed_databases {
            has_more = true;
        }
        self.trim_cursor_entries();
        let permission_status = if permission_denied.is_empty() {
            "granted".to_string()
        } else {
            "missing".to_string()
        };
        Ok(BrowserHistoryScan {
            events,
            has_more,
            permission_status,
            permission_denied,
            errors,
        })
    }

    pub(crate) fn persist_cursors(&mut self) -> Result<(), EndpointError> {
        if !self.cursors_loaded {
            return Ok(());
        }
        if !self.cursors_dirty {
            return Ok(());
        }
        let file = CursorFile {
            schema_version: CURSOR_SCHEMA_VERSION,
            cursors: self.cursors.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&file)
            .map_err(|error| EndpointError::Storage(format!("encode browser cursor: {error}")))?;
        atomic_write(&self.config_dir.join(CURSOR_FILE_NAME), &bytes)?;
        self.cursors_dirty = false;
        Ok(())
    }

    fn ensure_cursors_loaded(&mut self) -> Result<(), EndpointError> {
        if self.cursors_loaded {
            return Ok(());
        }
        let path = self.config_dir.join(CURSOR_FILE_NAME);
        match fs::read(&path) {
            Ok(bytes) => {
                let file: CursorFile = serde_json::from_slice(&bytes).map_err(|error| {
                    EndpointError::Storage(format!("decode browser history cursor: {error}"))
                })?;
                self.cursors = file.cursors;
                self.trim_cursor_entries();
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.cursors.clear();
            }
            Err(error) => {
                return Err(EndpointError::Storage(format!(
                    "read browser history cursor: {error}"
                )));
            }
        }
        self.cursors_loaded = true;
        Ok(())
    }

    fn trim_cursor_entries(&mut self) {
        while self.cursors.len() > MAX_CURSOR_ENTRIES {
            self.cursors.pop_first();
            self.cursors_dirty = true;
        }
    }
}

pub(crate) fn discover_browser_databases() -> Vec<BrowserDatabase> {
    let roots = browser_roots();
    discover_in_roots(&roots)
}

pub(crate) fn discover_in_roots(roots: &[BrowserRoot]) -> Vec<BrowserDatabase> {
    let mut databases = Vec::new();
    let mut seen = HashSet::new();
    for root in roots {
        let target_name = match root.kind {
            BrowserDatabaseKind::Chromium => "History",
            BrowserDatabaseKind::Firefox => "places.sqlite",
            BrowserDatabaseKind::Safari => "History.db",
        };
        let mut stack = vec![(root.path.clone(), 0_usize)];
        while let Some((directory, depth)) = stack.pop() {
            if depth > 3 {
                continue;
            }
            let entries = match fs::read_dir(&directory) {
                Ok(entries) => entries,
                Err(error) => {
                    if depth == 0
                        && root.kind == BrowserDatabaseKind::Safari
                        && error.kind() == std::io::ErrorKind::PermissionDenied
                    {
                        let candidate = root.path.join(target_name);
                        if seen.insert(candidate.clone()) {
                            databases.push(BrowserDatabase {
                                browser: root.browser.clone(),
                                profile: profile_name(&candidate, root),
                                path: candidate,
                                kind: root.kind,
                            });
                        }
                    }
                    continue;
                }
            };
            let mut child_directories = Vec::new();
            for entry in entries {
                let Ok(entry) = entry else {
                    continue;
                };
                let path = entry.path();
                let Ok(file_type) = entry.file_type() else {
                    continue;
                };
                if file_type.is_file() {
                    if path.file_name().and_then(|name| name.to_str()) == Some(target_name)
                        && seen.insert(path.clone())
                    {
                        databases.push(BrowserDatabase {
                            browser: root.browser.clone(),
                            profile: profile_name(&path, root),
                            path,
                            kind: root.kind,
                        });
                    }
                } else if file_type.is_dir()
                    && depth < 3
                    && !skip_directory(
                        path.file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or(""),
                    )
                {
                    child_directories.push(path);
                }
            }
            child_directories.sort();
            for directory in child_directories.into_iter().rev() {
                stack.push((directory, depth + 1));
            }
        }
    }
    databases.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then_with(|| left.browser.cmp(&right.browser))
    });
    databases
}

fn profile_name(path: &Path, root: &BrowserRoot) -> String {
    path.parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .or_else(|| {
            root.path
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| root.browser.clone())
}

fn skip_directory(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("cache")
        || lower == "extensions"
        || lower.starts_with("extension ")
        || lower == "crashpad"
        || lower == "service worker"
        || lower == "blob_storage"
}

fn browser_roots() -> Vec<BrowserRoot> {
    let Some(dirs) = directories::BaseDirs::new() else {
        return Vec::new();
    };
    let mut roots = Vec::new();
    #[cfg(target_os = "macos")]
    {
        let support = dirs.config_dir();
        for (relative, browser) in [
            ("Google/Chrome", "Google Chrome"),
            ("Microsoft Edge", "Microsoft Edge"),
            ("BraveSoftware/Brave-Browser", "Brave Browser"),
            ("Chromium", "Chromium"),
            ("Vivaldi", "Vivaldi"),
            ("com.operasoftware.Opera", "Opera"),
            ("Arc/User Data", "Arc"),
            ("QQBrowser", "QQ Browser"),
            ("360Chrome", "360 Browser"),
            ("SogouExplorer", "Sogou Browser"),
        ] {
            roots.push(BrowserRoot::new(
                support.join(relative),
                browser,
                BrowserDatabaseKind::Chromium,
            ));
        }
        for (relative, browser) in [
            ("Firefox", "Firefox"),
            ("zen", "Zen"),
            ("Waterfox", "Waterfox"),
            ("LibreWolf", "LibreWolf"),
            ("Floorp", "Floorp"),
        ] {
            roots.push(BrowserRoot::new(
                support.join(relative),
                browser,
                BrowserDatabaseKind::Firefox,
            ));
        }
        roots.push(BrowserRoot::new(
            support.join("Safari"),
            "Safari",
            BrowserDatabaseKind::Safari,
        ));
    }
    #[cfg(target_os = "windows")]
    {
        let local = dirs.data_local_dir();
        for (relative, browser) in [
            ("Google/Chrome/User Data", "Google Chrome"),
            ("Microsoft/Edge/User Data", "Microsoft Edge"),
            ("BraveSoftware/Brave-Browser/User Data", "Brave Browser"),
            ("Chromium/User Data", "Chromium"),
            ("Vivaldi/User Data", "Vivaldi"),
            ("Arc/User Data", "Arc"),
            ("Tencent/QQBrowser/User Data", "QQ Browser"),
            ("360se6/User Data", "360 Browser"),
            ("360Chrome/Chrome/User Data", "360 Browser"),
            ("Sogou/SogouExplorer", "Sogou Browser"),
        ] {
            roots.push(BrowserRoot::new(
                local.join(relative),
                browser,
                BrowserDatabaseKind::Chromium,
            ));
        }
        let roaming = dirs.config_dir();
        for (relative, browser) in [
            ("Opera Software/Opera Stable", "Opera"),
            ("Opera Software/Opera GX Stable", "Opera"),
            ("QQBrowser/User Data", "QQ Browser"),
            ("Tencent/QQBrowser", "QQ Browser"),
            ("360se6/User Data", "360 Browser"),
            ("SogouExplorer", "Sogou Browser"),
        ] {
            roots.push(BrowserRoot::new(
                roaming.join(relative),
                browser,
                BrowserDatabaseKind::Chromium,
            ));
        }
        for (relative, browser) in [
            ("Mozilla/Firefox", "Firefox"),
            ("zen", "Zen"),
            ("Waterfox", "Waterfox"),
            ("LibreWolf", "LibreWolf"),
            ("Floorp", "Floorp"),
        ] {
            roots.push(BrowserRoot::new(
                roaming.join(relative),
                browser,
                BrowserDatabaseKind::Firefox,
            ));
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let home = dirs.home_dir();
        for (relative, browser) in [
            (".config/google-chrome", "Google Chrome"),
            (".config/microsoft-edge", "Microsoft Edge"),
            (".config/BraveSoftware/Brave-Browser", "Brave Browser"),
            (".config/chromium", "Chromium"),
            (".config/vivaldi", "Vivaldi"),
            (".config/opera", "Opera"),
            (".config/Arc/User Data", "Arc"),
            (".config/QQBrowser", "QQ Browser"),
            (".config/360browser", "360 Browser"),
            (".config/sogou", "Sogou Browser"),
            ("snap/chromium/common/chromium", "Chromium"),
            (
                ".var/app/com.google.Chrome/config/google-chrome",
                "Google Chrome",
            ),
            (".var/app/org.chromium.Chromium/config/chromium", "Chromium"),
            (
                ".var/app/com.microsoft.Edge/config/microsoft-edge",
                "Microsoft Edge",
            ),
            (
                ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
                "Brave Browser",
            ),
            (".var/app/com.opera.Opera/config/opera", "Opera"),
            (".var/app/com.vivaldi.Vivaldi/config/vivaldi", "Vivaldi"),
        ] {
            roots.push(BrowserRoot::new(
                home.join(relative),
                browser,
                BrowserDatabaseKind::Chromium,
            ));
        }
        for (relative, browser) in [
            (".mozilla/firefox", "Firefox"),
            ("snap/firefox/common/.mozilla/firefox", "Firefox"),
            (".zen", "Zen"),
            (".waterfox", "Waterfox"),
            (".librewolf", "LibreWolf"),
            (".floorp", "Floorp"),
            (".var/app/org.mozilla.firefox/.mozilla/firefox", "Firefox"),
            (".var/app/app.zen_browser.zen/.zen", "Zen"),
            (
                ".var/app/io.gitlab.librewolf-community/.librewolf",
                "LibreWolf",
            ),
        ] {
            roots.push(BrowserRoot::new(
                home.join(relative),
                browser,
                BrowserDatabaseKind::Firefox,
            ));
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", unix)))]
    {
        let _ = dirs;
    }
    roots
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn database_signature(path: &Path) -> Result<DatabaseSignature, HistoryReadError> {
    let main = file_stamp(path)?;
    let wal = match file_stamp(&with_suffix(path, "-wal")) {
        Ok(stamp) => Some(stamp),
        Err(error) if error.is_missing() => None,
        Err(error) => return Err(error),
    };
    Ok(DatabaseSignature { main, wal })
}

fn file_stamp(path: &Path) -> Result<FileStamp, HistoryReadError> {
    let metadata = fs::metadata(path).map_err(map_io_error)?;
    let modified = metadata
        .modified()
        .map_err(|error| HistoryReadError::Invalid(format!("read history metadata: {error}")))?;
    Ok(FileStamp {
        len: metadata.len(),
        modified,
    })
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}

fn map_io_error(error: std::io::Error) -> HistoryReadError {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => {
            HistoryReadError::PermissionDenied(error.to_string())
        }
        std::io::ErrorKind::NotFound => HistoryReadError::Missing(error.to_string()),
        _ => HistoryReadError::Invalid(error.to_string()),
    }
}

struct TemporaryDatabase {
    directory: PathBuf,
}

impl Drop for TemporaryDatabase {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn copy_database(
    database: &BrowserDatabase,
) -> Result<(TemporaryDatabase, PathBuf), HistoryReadError> {
    let directory =
        std::env::temp_dir().join(format!("string-bag-history-{}", Uuid::new_v4().simple()));
    fs::create_dir_all(&directory).map_err(map_io_error)?;
    let guard = TemporaryDatabase {
        directory: directory.clone(),
    };
    let destination = directory.join("history.sqlite");
    copy_database_file(&database.path, &destination)?;
    for suffix in ["-wal", "-shm"] {
        let source = with_suffix(&database.path, suffix);
        match fs::metadata(&source) {
            Ok(metadata) if metadata.is_file() => {
                let target = with_suffix(&destination, suffix);
                copy_database_file(&source, &target)?;
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(map_io_error(error)),
        }
    }
    Ok((guard, destination))
}

fn copy_database_file(source: &Path, destination: &Path) -> Result<(), HistoryReadError> {
    match fs::copy(source, destination) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err(HistoryReadError::Missing(error.to_string()))
        }
        Err(error) => Err(map_io_error(error)),
    }
}

struct VisitRecord {
    visit_id: i64,
    url: String,
    domain: String,
    title: Option<String>,
    visited_at_ms: i64,
    duration_secs: Option<u64>,
    transition: Option<String>,
}

struct DatabaseScan {
    visits: Vec<VisitRecord>,
    scanned_cursor: Option<VisitCursor>,
    has_more: bool,
}

fn scan_database(
    database: &BrowserDatabase,
    cursor: Option<&VisitCursor>,
    limit: usize,
) -> Result<DatabaseScan, HistoryReadError> {
    if limit == 0 {
        return Ok(DatabaseScan {
            visits: Vec::new(),
            scanned_cursor: None,
            has_more: false,
        });
    }
    let (_guard, copied_path) = copy_database(database)?;
    let connection = Connection::open_with_flags(
        &copied_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(map_sqlite_error)?;
    match database.kind {
        BrowserDatabaseKind::Chromium => query_chromium(&connection, cursor, limit),
        BrowserDatabaseKind::Firefox => query_firefox(&connection, cursor, limit),
        BrowserDatabaseKind::Safari => query_safari(&connection, cursor, limit),
    }
}

fn map_sqlite_error(error: rusqlite::Error) -> HistoryReadError {
    HistoryReadError::Invalid(format!("sqlite: {error}"))
}

fn chunk_size(limit: usize) -> usize {
    limit.clamp(64, 512)
}

fn table_columns(
    connection: &Connection,
    table: &str,
) -> Result<HashSet<String>, HistoryReadError> {
    let mut statement = connection
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(map_sqlite_error)?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(map_sqlite_error)?;
    let mut columns = HashSet::new();
    for row in rows {
        columns.insert(row.map_err(map_sqlite_error)?.to_ascii_lowercase());
    }
    Ok(columns)
}

fn query_chromium(
    connection: &Connection,
    cursor: Option<&VisitCursor>,
    limit: usize,
) -> Result<DatabaseScan, HistoryReadError> {
    let columns = table_columns(connection, "visits")?;
    let duration_expression = if columns.contains("visit_duration") {
        "v.visit_duration"
    } else {
        "NULL"
    };
    let transition_expression = if columns.contains("transition") {
        "v.transition"
    } else {
        "NULL"
    };
    let sql = format!(
        "SELECT v.id, u.url, u.title, v.visit_time, {duration_expression}, {transition_expression} \
         FROM visits v JOIN urls u ON u.id = v.url \
         WHERE v.visit_time > ?1 OR (v.visit_time = ?1 AND v.id > ?2) \
         ORDER BY v.visit_time ASC, v.id ASC LIMIT ?3"
    );
    let mut statement = connection.prepare(&sql).map_err(map_sqlite_error)?;
    let mut key_time = cursor
        .map(|value| {
            unix_ms_to_chromium_us(value.last_visited_at_ms.saturating_sub(CURSOR_OVERLAP_MS))
        })
        .unwrap_or(i64::MIN);
    let mut key_id = i64::MIN;
    let mut visits = Vec::new();
    let mut scanned_cursor = None;
    loop {
        if visits.len() >= limit {
            return Ok(DatabaseScan {
                visits,
                scanned_cursor,
                has_more: true,
            });
        }
        let chunk = chunk_size(limit);
        let rows = statement
            .query_map(params![key_time, key_id, chunk as i64], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                    row.get::<_, Option<i64>>(5)?,
                ))
            })
            .map_err(map_sqlite_error)?;
        let mut fetched = 0_usize;
        for row in rows {
            let (visit_id, url, title, visit_time, duration_us, transition) =
                row.map_err(map_sqlite_error)?;
            fetched += 1;
            key_time = visit_time;
            key_id = visit_id;
            let visited_at_ms = chromium_time_to_unix_ms(visit_time);
            if cursor.is_some_and(|value| !value.accepts(visited_at_ms, visit_id)) {
                continue;
            }
            advance_cursor(&mut scanned_cursor, visited_at_ms, visit_id);
            let Some((url, domain)) = normalize_visit_url(&url) else {
                continue;
            };
            let title = title
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            let duration_secs = duration_us
                .and_then(|value| u64::try_from(value).ok())
                .map(|value| value / 1_000_000)
                .filter(|value| *value > 0);
            let transition = transition.map(chromium_transition_label);
            visits.push(VisitRecord {
                visit_id,
                url,
                domain,
                title,
                visited_at_ms,
                duration_secs,
                transition,
            });
            if visits.len() >= limit {
                return Ok(DatabaseScan {
                    visits,
                    scanned_cursor,
                    has_more: true,
                });
            }
        }
        if fetched < chunk {
            break;
        }
    }
    Ok(DatabaseScan {
        visits,
        scanned_cursor,
        has_more: false,
    })
}

fn query_firefox(
    connection: &Connection,
    cursor: Option<&VisitCursor>,
    limit: usize,
) -> Result<DatabaseScan, HistoryReadError> {
    let columns = table_columns(connection, "moz_historyvisits")?;
    let transition_expression = if columns.contains("visit_type") {
        "v.visit_type"
    } else {
        "NULL"
    };
    let sql = format!(
        "SELECT v.id, p.url, p.title, v.visit_date, {transition_expression} \
         FROM moz_historyvisits v JOIN moz_places p ON p.id = v.place_id \
         WHERE v.visit_date > ?1 OR (v.visit_date = ?1 AND v.id > ?2) \
         ORDER BY v.visit_date ASC, v.id ASC LIMIT ?3"
    );
    let mut statement = connection.prepare(&sql).map_err(map_sqlite_error)?;
    let mut key_time = cursor
        .map(|value| {
            value
                .last_visited_at_ms
                .saturating_sub(CURSOR_OVERLAP_MS)
                .saturating_mul(1_000)
        })
        .unwrap_or(i64::MIN);
    let mut key_id = i64::MIN;
    let mut visits = Vec::new();
    let mut scanned_cursor = None;
    loop {
        if visits.len() >= limit {
            return Ok(DatabaseScan {
                visits,
                scanned_cursor,
                has_more: true,
            });
        }
        let chunk = chunk_size(limit);
        let rows = statement
            .query_map(params![key_time, key_id, chunk as i64], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                ))
            })
            .map_err(map_sqlite_error)?;
        let mut fetched = 0_usize;
        for row in rows {
            let (visit_id, url, title, visit_date, visit_type) = row.map_err(map_sqlite_error)?;
            fetched += 1;
            key_time = visit_date;
            key_id = visit_id;
            let visited_at_ms = visit_date.div_euclid(1_000);
            if cursor.is_some_and(|value| !value.accepts(visited_at_ms, visit_id)) {
                continue;
            }
            advance_cursor(&mut scanned_cursor, visited_at_ms, visit_id);
            let Some((url, domain)) = normalize_visit_url(&url) else {
                continue;
            };
            let title = title
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            visits.push(VisitRecord {
                visit_id,
                url,
                domain,
                title,
                visited_at_ms,
                duration_secs: None,
                transition: visit_type.map(firefox_transition_label),
            });
            if visits.len() >= limit {
                return Ok(DatabaseScan {
                    visits,
                    scanned_cursor,
                    has_more: true,
                });
            }
        }
        if fetched < chunk {
            break;
        }
    }
    Ok(DatabaseScan {
        visits,
        scanned_cursor,
        has_more: false,
    })
}

fn query_safari(
    connection: &Connection,
    cursor: Option<&VisitCursor>,
    limit: usize,
) -> Result<DatabaseScan, HistoryReadError> {
    let visit_columns = table_columns(connection, "history_visits")?;
    let item_columns = table_columns(connection, "history_items")?;
    let title_expression = match (
        visit_columns.contains("title"),
        item_columns.contains("title"),
    ) {
        (true, true) => "COALESCE(v.title, i.title)",
        (true, false) => "v.title",
        (false, true) => "i.title",
        (false, false) => "NULL",
    };
    let sql = format!(
        "SELECT v.id, i.url, {title_expression}, v.visit_time \
         FROM history_visits v JOIN history_items i ON i.id = v.history_item \
         WHERE v.visit_time > ?1 OR (v.visit_time = ?1 AND v.id > ?2) \
         ORDER BY v.visit_time ASC, v.id ASC LIMIT ?3"
    );
    let mut statement = connection.prepare(&sql).map_err(map_sqlite_error)?;
    let mut key_time = cursor
        .map(|value| {
            (value.last_visited_at_ms.saturating_sub(CURSOR_OVERLAP_MS) as f64 / 1_000.0)
                - SAFARI_EPOCH_OFFSET_SECS
        })
        .unwrap_or(-1.0e18);
    let mut key_id = i64::MIN;
    let mut visits = Vec::new();
    let mut scanned_cursor = None;
    loop {
        if visits.len() >= limit {
            return Ok(DatabaseScan {
                visits,
                scanned_cursor,
                has_more: true,
            });
        }
        let chunk = chunk_size(limit);
        let rows = statement
            .query_map(params![key_time, key_id, chunk as i64], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, f64>(3)?,
                ))
            })
            .map_err(map_sqlite_error)?;
        let mut fetched = 0_usize;
        for row in rows {
            let (visit_id, url, title, visit_time) = row.map_err(map_sqlite_error)?;
            fetched += 1;
            if !visit_time.is_finite() {
                continue;
            }
            key_time = visit_time;
            key_id = visit_id;
            let unix_ms = (visit_time + SAFARI_EPOCH_OFFSET_SECS) * 1_000.0;
            if !unix_ms.is_finite() || unix_ms < i64::MIN as f64 || unix_ms > i64::MAX as f64 {
                continue;
            }
            let visited_at_ms = unix_ms.floor() as i64;
            if cursor.is_some_and(|value| !value.accepts(visited_at_ms, visit_id)) {
                continue;
            }
            advance_cursor(&mut scanned_cursor, visited_at_ms, visit_id);
            let Some((url, domain)) = normalize_visit_url(&url) else {
                continue;
            };
            let title = title
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            visits.push(VisitRecord {
                visit_id,
                url,
                domain,
                title,
                visited_at_ms,
                duration_secs: None,
                transition: None,
            });
            if visits.len() >= limit {
                return Ok(DatabaseScan {
                    visits,
                    scanned_cursor,
                    has_more: true,
                });
            }
        }
        if fetched < chunk {
            break;
        }
    }
    Ok(DatabaseScan {
        visits,
        scanned_cursor,
        has_more: false,
    })
}

fn advance_cursor(cursor: &mut Option<VisitCursor>, visited_at_ms: i64, visit_id: i64) {
    let candidate = VisitCursor {
        last_visited_at_ms: visited_at_ms,
        last_visit_id: visit_id,
    };
    match cursor {
        Some(existing) => {
            if (candidate.last_visited_at_ms, candidate.last_visit_id)
                > (existing.last_visited_at_ms, existing.last_visit_id)
            {
                *existing = candidate;
            }
        }
        None => *cursor = Some(candidate),
    }
}

fn chromium_time_to_unix_ms(visit_time: i64) -> i64 {
    (visit_time.saturating_sub(CHROMIUM_EPOCH_OFFSET_US)).div_euclid(1_000)
}

fn unix_ms_to_chromium_us(unix_ms: i64) -> i64 {
    unix_ms
        .saturating_mul(1_000)
        .saturating_add(CHROMIUM_EPOCH_OFFSET_US)
}

fn normalize_visit_url(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = Url::parse(trimmed).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?;
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    Some((trimmed.to_string(), host))
}

fn chromium_transition_label(value: i64) -> String {
    match value & 0xff {
        0 => "link",
        1 => "typed",
        2 => "auto_bookmark",
        3 => "auto_subframe",
        4 => "manual_subframe",
        5 => "generated",
        6 => "auto_toplevel",
        7 => "form_submit",
        8 => "reload",
        9 => "keyword",
        10 => "keyword_generated",
        _ => "other",
    }
    .to_string()
}

fn firefox_transition_label(value: i64) -> String {
    match value {
        1 => "link",
        2 => "typed",
        3 => "bookmark",
        4 => "embed",
        5 => "redirect_permanent",
        6 => "redirect_temporary",
        7 => "download",
        8 => "framed_link",
        9 => "reload",
        _ => "other",
    }
    .to_string()
}

fn visit_event(
    database: &BrowserDatabase,
    profile_key: &str,
    visit: &VisitRecord,
) -> Option<EndpointEvent> {
    let occurred_at = rfc3339_from_unix_millis(visit.visited_at_ms)?;
    let url = truncate_text(&visit.url, MAX_URL_CHARS);
    let domain = truncate_text(&visit.domain, MAX_DOMAIN_CHARS);
    let title = visit
        .title
        .as_deref()
        .map(|value| truncate_text(value, MAX_TITLE_CHARS))
        .unwrap_or_default();
    let window_title = if title.is_empty() {
        url.clone()
    } else {
        title.clone()
    };
    let browser = truncate_text(&database.browser, 256);
    let profile = truncate_text(&database.profile, MAX_PROFILE_CHARS);
    let summary_title = if !title.is_empty() {
        title.as_str()
    } else if !domain.is_empty() {
        domain.as_str()
    } else {
        url.as_str()
    };
    let summary = truncate_text(
        &format!("浏览网站：{domain} - {summary_title}"),
        MAX_SUMMARY_CHARS,
    );
    let mut details = Map::new();
    details.insert("source".to_string(), json!("browser_history"));
    details.insert("browser".to_string(), json!(browser));
    details.insert("profile".to_string(), json!(profile));
    details.insert("url".to_string(), json!(url));
    details.insert("domain".to_string(), json!(domain));
    details.insert("title".to_string(), json!(title));
    details.insert("visitId".to_string(), json!(visit.visit_id));
    details.insert("visitedAtMs".to_string(), json!(visit.visited_at_ms));
    if let Some(duration_secs) = visit.duration_secs {
        details.insert("durationSecs".to_string(), json!(duration_secs));
    }
    if let Some(transition) = &visit.transition {
        details.insert("transition".to_string(), json!(transition));
    }
    Some(EndpointEvent {
        event_id: visit_event_id(&browser, profile_key, visit.visit_id, &url),
        kind: EventKind::Network,
        occurred_at,
        app_name: Some(browser),
        window_title: Some(truncate_text(&window_title, MAX_TITLE_CHARS)),
        url: Some(url),
        domain: Some(domain),
        pid: None,
        process_name: None,
        file_path: None,
        severity: Some(Severity::Info),
        summary,
        details: fit_details(details),
    })
}

fn rfc3339_from_unix_millis(millis: i64) -> Option<String> {
    DateTime::<Utc>::from_timestamp_millis(millis)
        .map(|value| value.to_rfc3339_opts(SecondsFormat::Millis, true))
}

fn visit_event_id(browser: &str, profile_key: &str, visit_id: i64, url: &str) -> String {
    let input = format!("browser-history|{browser}|{profile_key}|{visit_id}|{url}");
    let digest = Sha256::digest(input.as_bytes());
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        output.push(HEX[usize::from(byte >> 4)] as char);
        output.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    output
}

fn fit_details(mut details: Map<String, Value>) -> Value {
    if details_size(&details) <= MAX_DETAILS_BYTES {
        return Value::Object(details);
    }
    let keys = ["title", "url", "profile", "browser", "domain", "source"];
    let mut limit = 512_usize;
    loop {
        for key in keys {
            if let Some(Value::String(value)) = details.get_mut(key) {
                *value = truncate_text(value, limit);
            }
        }
        if details_size(&details) <= MAX_DETAILS_BYTES {
            return Value::Object(details);
        }
        if limit <= 16 {
            return Value::Object(details);
        }
        limit /= 2;
    }
}

fn details_size(details: &Map<String, Value>) -> usize {
    serde_json::to_vec(&Value::Object(details.clone()))
        .map(|bytes| bytes.len())
        .unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock;

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "string-bag-history-test-{}",
                Uuid::new_v4().simple()
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn open_database(path: &Path) -> Connection {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        Connection::open(path).unwrap()
    }

    fn chromium_time(ms: i64) -> i64 {
        ms.saturating_mul(1_000) + CHROMIUM_EPOCH_OFFSET_US
    }

    type ChromiumRow<'a> = (i64, &'a str, Option<&'a str>, i64, Option<i64>, Option<i64>);

    fn write_chromium_database(path: &Path, rows: &[ChromiumRow<'_>]) {
        let connection = open_database(path);
        connection
            .execute_batch(
                "CREATE TABLE urls (id INTEGER PRIMARY KEY, url TEXT NOT NULL, title TEXT);\
                 CREATE TABLE visits (id INTEGER PRIMARY KEY, url INTEGER NOT NULL, \
                 visit_time INTEGER NOT NULL, transition INTEGER, visit_duration INTEGER);",
            )
            .unwrap();
        for (index, (id, url, title, visited_at_ms, transition, duration_us)) in
            rows.iter().enumerate()
        {
            let url_id = index as i64 + 1;
            connection
                .execute(
                    "INSERT INTO urls (id, url, title) VALUES (?1, ?2, ?3)",
                    rusqlite::params![url_id, url, title],
                )
                .unwrap();
            connection
                .execute(
                    "INSERT INTO visits (id, url, visit_time, transition, visit_duration) \
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![
                        id,
                        url_id,
                        chromium_time(*visited_at_ms),
                        transition,
                        duration_us
                    ],
                )
                .unwrap();
        }
    }

    type FirefoxRow<'a> = (i64, &'a str, Option<&'a str>, i64, Option<i64>);

    fn write_firefox_database(path: &Path, rows: &[FirefoxRow<'_>]) {
        let connection = open_database(path);
        connection
            .execute_batch(
                "CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url TEXT NOT NULL, title TEXT);\
                 CREATE TABLE moz_historyvisits (id INTEGER PRIMARY KEY, place_id INTEGER NOT NULL, \
                 visit_date INTEGER NOT NULL, visit_type INTEGER);",
            )
            .unwrap();
        for (index, (id, url, title, visited_at_ms, visit_type)) in rows.iter().enumerate() {
            let place_id = index as i64 + 1;
            connection
                .execute(
                    "INSERT INTO moz_places (id, url, title) VALUES (?1, ?2, ?3)",
                    rusqlite::params![place_id, url, title],
                )
                .unwrap();
            connection
                .execute(
                    "INSERT INTO moz_historyvisits (id, place_id, visit_date, visit_type) \
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![
                        id,
                        place_id,
                        visited_at_ms.saturating_mul(1_000),
                        visit_type
                    ],
                )
                .unwrap();
        }
    }

    fn write_safari_database(
        path: &Path,
        rows: &[(i64, &str, Option<&str>, i64)],
        with_title: bool,
    ) {
        let connection = open_database(path);
        if with_title {
            connection
                .execute_batch(
                    "CREATE TABLE history_items (id INTEGER PRIMARY KEY, url TEXT NOT NULL);\
                     CREATE TABLE history_visits (id INTEGER PRIMARY KEY, history_item INTEGER NOT NULL, \
                     visit_time REAL NOT NULL, title TEXT);",
                )
                .unwrap();
        } else {
            connection
                .execute_batch(
                    "CREATE TABLE history_items (id INTEGER PRIMARY KEY, url TEXT NOT NULL);\
                     CREATE TABLE history_visits (id INTEGER PRIMARY KEY, history_item INTEGER NOT NULL, \
                     visit_time REAL NOT NULL);",
                )
                .unwrap();
        }
        for (index, (id, url, title, visited_at_ms)) in rows.iter().enumerate() {
            let item_id = index as i64 + 1;
            connection
                .execute(
                    "INSERT INTO history_items (id, url) VALUES (?1, ?2)",
                    rusqlite::params![item_id, url],
                )
                .unwrap();
            let visit_time = (*visited_at_ms as f64 / 1_000.0) - SAFARI_EPOCH_OFFSET_SECS;
            if with_title {
                connection
                    .execute(
                        "INSERT INTO history_visits (id, history_item, visit_time, title) \
                         VALUES (?1, ?2, ?3, ?4)",
                        rusqlite::params![id, item_id, visit_time, title],
                    )
                    .unwrap();
            } else {
                connection
                    .execute(
                        "INSERT INTO history_visits (id, history_item, visit_time) \
                         VALUES (?1, ?2, ?3)",
                        rusqlite::params![id, item_id, visit_time],
                    )
                    .unwrap();
            }
        }
    }

    fn chromium_database(path: &Path) -> BrowserDatabase {
        BrowserDatabase {
            browser: "Google Chrome".to_string(),
            profile: "Default".to_string(),
            path: path.to_path_buf(),
            kind: BrowserDatabaseKind::Chromium,
        }
    }

    fn expected_event_id(browser: &str, profile_key: &str, visit_id: i64, url: &str) -> String {
        let input = format!("browser-history|{browser}|{profile_key}|{visit_id}|{url}");
        let digest = Sha256::digest(input.as_bytes());
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut output = String::with_capacity(64);
        for byte in digest {
            output.push(HEX[usize::from(byte >> 4)] as char);
            output.push(HEX[usize::from(byte & 0x0f)] as char);
        }
        output
    }

    #[test]
    fn reads_chromium_visits_from_wal_and_shm_copies() {
        let directory = TempDir::new();
        let database_path = directory
            .path
            .join("Chrome")
            .join("Default")
            .join("History");
        let connection = open_database(&database_path);
        connection
            .execute_batch(
                "PRAGMA journal_mode=WAL;\
                 PRAGMA wal_autocheckpoint=0;\
                 CREATE TABLE urls (id INTEGER PRIMARY KEY, url TEXT NOT NULL, title TEXT);\
                 CREATE TABLE visits (id INTEGER PRIMARY KEY, url INTEGER NOT NULL, \
                 visit_time INTEGER NOT NULL, transition INTEGER, visit_duration INTEGER);",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO urls (id, url, title) \
                 VALUES (1, 'https://wal.example/page', 'WAL Page')",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO visits (id, url, visit_time, transition, visit_duration) \
                 VALUES (1, 1, ?1, 0, NULL)",
                rusqlite::params![chromium_time(1_700_000_030_000)],
            )
            .unwrap();
        assert!(with_suffix(&database_path, "-wal").is_file());
        let database = chromium_database(&database_path);
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let scan = monitor.scan(&[database], 100, 100).unwrap();
        assert_eq!(scan.events.len(), 1);
        assert_eq!(
            scan.events[0].url.as_deref(),
            Some("https://wal.example/page")
        );
        assert_eq!(scan.events[0].domain.as_deref(), Some("wal.example"));
        assert_eq!(
            scan.events[0].occurred_at,
            clock::from_unix_millis(1_700_000_030_000).unwrap()
        );
    }

    #[test]
    fn imports_chromium_visits_with_times_duration_transition_and_deterministic_id() {
        let directory = TempDir::new();
        let database_path = directory
            .path
            .join("Chrome")
            .join("Default")
            .join("History");
        write_chromium_database(
            &database_path,
            &[
                (
                    1,
                    "https://Example.COM./Path?q=1",
                    Some("Example Title"),
                    1_700_000_000_123,
                    Some(0),
                    Some(5_500_000),
                ),
                (
                    2,
                    "chrome://settings",
                    Some("Settings"),
                    1_700_000_000_500,
                    Some(1),
                    Some(0),
                ),
                (
                    3,
                    "file:///tmp/local.txt",
                    None,
                    1_700_000_000_600,
                    Some(1),
                    Some(0),
                ),
                (
                    4,
                    "https://Sub.Example.org/landing",
                    None,
                    1_700_000_001_000,
                    Some(1),
                    Some(0),
                ),
            ],
        );
        let database = chromium_database(&database_path);
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let scan = monitor
            .scan(std::slice::from_ref(&database), 100, 100)
            .unwrap();
        assert_eq!(scan.permission_status, "granted");
        assert!(!scan.has_more);
        assert!(scan.permission_denied.is_empty());
        assert!(scan.errors.is_empty());
        assert_eq!(scan.events.len(), 2);

        let first = &scan.events[0];
        assert_eq!(first.kind, EventKind::Network);
        assert_eq!(first.severity, Some(Severity::Info));
        assert_eq!(first.app_name.as_deref(), Some("Google Chrome"));
        assert_eq!(first.window_title.as_deref(), Some("Example Title"));
        assert_eq!(first.url.as_deref(), Some("https://Example.COM./Path?q=1"));
        assert_eq!(first.domain.as_deref(), Some("example.com"));
        assert_eq!(first.pid, None);
        assert_eq!(first.process_name, None);
        assert_eq!(first.file_path, None);
        assert_eq!(
            first.occurred_at,
            clock::from_unix_millis(1_700_000_000_123).unwrap()
        );
        assert_eq!(first.summary, "浏览网站：example.com - Example Title");
        assert_eq!(first.details["source"], "browser_history");
        assert_eq!(first.details["browser"], "Google Chrome");
        assert_eq!(first.details["profile"], "Default");
        assert_eq!(first.details["url"], "https://Example.COM./Path?q=1");
        assert_eq!(first.details["domain"], "example.com");
        assert_eq!(first.details["title"], "Example Title");
        assert_eq!(first.details["visitId"], 1);
        assert_eq!(first.details["visitedAtMs"], 1_700_000_000_123_i64);
        assert_eq!(first.details["durationSecs"], 5);
        assert_eq!(first.details["transition"], "link");
        let profile_key = database_path.to_string_lossy().into_owned();
        assert_eq!(
            first.event_id,
            expected_event_id(
                "Google Chrome",
                &profile_key,
                1,
                "https://Example.COM./Path?q=1"
            )
        );
        assert_eq!(first.event_id.len(), 64);
        assert!(
            first
                .event_id
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        );

        let second = &scan.events[1];
        assert_eq!(
            second.url.as_deref(),
            Some("https://Sub.Example.org/landing")
        );
        assert_eq!(second.domain.as_deref(), Some("sub.example.org"));
        assert_eq!(
            second.window_title.as_deref(),
            Some("https://Sub.Example.org/landing")
        );
        assert_eq!(second.details.get("durationSecs"), None);
        assert_eq!(second.details["transition"], "typed");
        assert_eq!(second.details["title"], "");
        assert!(serde_json::to_vec(&second.details).unwrap().len() <= MAX_DETAILS_BYTES);
    }

    #[test]
    fn imports_firefox_places_history_with_visit_time_conversion() {
        let directory = TempDir::new();
        let database_path = directory
            .path
            .join("Firefox")
            .join("abc.default")
            .join("places.sqlite");
        write_firefox_database(
            &database_path,
            &[
                (
                    10,
                    "http://News.Example.com/story",
                    Some("News"),
                    1_700_000_010_456,
                    Some(2),
                ),
                (11, "about:config", None, 1_700_000_011_000, Some(1)),
                (
                    12,
                    "https://docs.example.org/guide",
                    None,
                    1_700_000_012_000,
                    None,
                ),
            ],
        );
        let database = BrowserDatabase {
            browser: "Firefox".to_string(),
            profile: "abc.default".to_string(),
            path: database_path,
            kind: BrowserDatabaseKind::Firefox,
        };
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let scan = monitor.scan(&[database], 100, 100).unwrap();
        assert_eq!(scan.events.len(), 2);
        let first = &scan.events[0];
        assert_eq!(first.kind, EventKind::Network);
        assert_eq!(first.app_name.as_deref(), Some("Firefox"));
        assert_eq!(
            first.occurred_at,
            clock::from_unix_millis(1_700_000_010_456).unwrap()
        );
        assert_eq!(first.url.as_deref(), Some("http://News.Example.com/story"));
        assert_eq!(first.domain.as_deref(), Some("news.example.com"));
        assert_eq!(first.window_title.as_deref(), Some("News"));
        assert_eq!(first.summary, "浏览网站：news.example.com - News");
        assert_eq!(first.details["source"], "browser_history");
        assert_eq!(first.details["browser"], "Firefox");
        assert_eq!(first.details["profile"], "abc.default");
        assert_eq!(first.details["transition"], "typed");
        assert_eq!(first.details["visitId"], 10);
        assert_eq!(first.details["visitedAtMs"], 1_700_000_010_456_i64);
        assert_eq!(first.details.get("durationSecs"), None);
        let second = &scan.events[1];
        assert_eq!(
            second.window_title.as_deref(),
            Some("https://docs.example.org/guide")
        );
        assert_eq!(second.details.get("transition"), None);
    }

    #[test]
    fn imports_safari_history_with_and_without_title_column() {
        let directory = TempDir::new();
        let with_title_path = directory.path.join("Safari").join("History.db");
        let without_title_path = directory.path.join("Safari2").join("History.db");
        write_safari_database(
            &with_title_path,
            &[(
                21,
                "https://www.apple.com/mac/",
                Some("Mac"),
                1_700_000_020_500,
            )],
            true,
        );
        write_safari_database(
            &without_title_path,
            &[(22, "https://Example.org/", None, 1_700_000_021_250)],
            false,
        );
        let databases = [
            BrowserDatabase {
                browser: "Safari".to_string(),
                profile: "Safari".to_string(),
                path: with_title_path,
                kind: BrowserDatabaseKind::Safari,
            },
            BrowserDatabase {
                browser: "Safari".to_string(),
                profile: "Safari2".to_string(),
                path: without_title_path,
                kind: BrowserDatabaseKind::Safari,
            },
        ];
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let scan = monitor.scan(&databases, 100, 100).unwrap();
        assert_eq!(scan.events.len(), 2);
        let with_title = scan
            .events
            .iter()
            .find(|event| event.details["visitId"] == 21)
            .unwrap();
        assert_eq!(with_title.app_name.as_deref(), Some("Safari"));
        assert_eq!(with_title.window_title.as_deref(), Some("Mac"));
        assert_eq!(with_title.domain.as_deref(), Some("www.apple.com"));
        assert_eq!(
            with_title.occurred_at,
            clock::from_unix_millis(1_700_000_020_500).unwrap()
        );
        assert_eq!(with_title.details["profile"], "Safari");
        let without_title = scan
            .events
            .iter()
            .find(|event| event.details["visitId"] == 22)
            .unwrap();
        assert_eq!(
            without_title.window_title.as_deref(),
            Some("https://Example.org/")
        );
        assert_eq!(without_title.domain.as_deref(), Some("example.org"));
        assert_eq!(without_title.details["title"], "");
        assert_eq!(without_title.details.get("transition"), None);
        assert_eq!(
            without_title.occurred_at,
            clock::from_unix_millis(1_700_000_021_250).unwrap()
        );
    }

    #[test]
    fn cursor_resume_avoids_duplicates_and_reports_batch_cap() {
        let directory = TempDir::new();
        let config_dir = directory.path.join("config");
        let database_path = directory
            .path
            .join("Chrome")
            .join("Default")
            .join("History");
        write_chromium_database(
            &database_path,
            &[
                (
                    1,
                    "https://one.example/",
                    Some("One"),
                    1_700_000_000_000,
                    Some(0),
                    None,
                ),
                (
                    2,
                    "https://two.example/",
                    Some("Two"),
                    1_700_000_001_000,
                    Some(0),
                    None,
                ),
                (
                    3,
                    "https://three.example/",
                    Some("Three"),
                    1_700_000_001_000,
                    Some(0),
                    None,
                ),
                (
                    4,
                    "https://four.example/",
                    Some("Four"),
                    1_700_000_002_000,
                    Some(0),
                    None,
                ),
                (
                    5,
                    "chrome://internal",
                    None,
                    1_700_000_003_000,
                    Some(0),
                    None,
                ),
                (
                    6,
                    "https://six.example/",
                    Some("Six"),
                    1_700_000_004_000,
                    Some(0),
                    None,
                ),
            ],
        );
        let database = chromium_database(&database_path);
        let mut monitor = BrowserHistoryMonitor::new(config_dir.clone());
        let first = monitor
            .scan(std::slice::from_ref(&database), 3, 10)
            .unwrap();
        assert_eq!(first.events.len(), 3);
        assert!(first.has_more);
        assert_eq!(
            first
                .events
                .iter()
                .map(|event| event.details["visitId"].as_i64().unwrap())
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        monitor.persist_cursors().unwrap();
        let cursor_path = config_dir.join(CURSOR_FILE_NAME);
        let stored: Value = serde_json::from_slice(&fs::read(&cursor_path).unwrap()).unwrap();
        assert_eq!(stored["schemaVersion"], 1);
        let profile_key = database_path.to_string_lossy().into_owned();
        assert_eq!(
            stored["cursors"][&profile_key]["lastVisitedAtMs"],
            1_700_000_001_000_i64
        );
        assert_eq!(stored["cursors"][&profile_key]["lastVisitId"], 3);

        let second = monitor
            .scan(std::slice::from_ref(&database), 3, 10)
            .unwrap();
        assert_eq!(second.events.len(), 2);
        assert!(!second.has_more);
        assert_eq!(
            second
                .events
                .iter()
                .map(|event| event.details["visitId"].as_i64().unwrap())
                .collect::<Vec<_>>(),
            vec![4, 6]
        );
        monitor.persist_cursors().unwrap();
        let stored: Value = serde_json::from_slice(&fs::read(&cursor_path).unwrap()).unwrap();
        assert_eq!(
            stored["cursors"][&profile_key]["lastVisitedAtMs"],
            1_700_000_004_000_i64
        );
        assert_eq!(stored["cursors"][&profile_key]["lastVisitId"], 6);

        let mut all_ids: Vec<String> = first
            .events
            .iter()
            .chain(second.events.iter())
            .map(|event| event.event_id.clone())
            .collect();
        all_ids.sort();
        all_ids.dedup();
        assert_eq!(all_ids.len(), 5);

        let mut reopened = BrowserHistoryMonitor::new(config_dir);
        let third = reopened
            .scan(std::slice::from_ref(&database), 3, 10)
            .unwrap();
        assert!(third.events.is_empty());
        assert!(!third.has_more);

        let connection = Connection::open(&database_path).unwrap();
        connection
            .execute(
                "INSERT INTO urls (id, url, title) VALUES (7, 'https://seven.example/', 'Seven')",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO visits (id, url, visit_time, transition, visit_duration) \
                 VALUES (7, 7, ?1, 0, NULL)",
                rusqlite::params![chromium_time(1_700_000_005_000)],
            )
            .unwrap();
        let fourth = reopened.scan(&[database], 3, 10).unwrap();
        assert_eq!(fourth.events.len(), 1);
        assert_eq!(fourth.events[0].details["visitId"], 7);
        assert!(!fourth.has_more);
    }

    #[test]
    fn discovers_chromium_firefox_and_safari_databases_in_temp_roots() {
        let directory = TempDir::new();
        let chrome_root = directory.path.join("GoogleChrome");
        let firefox_root = directory.path.join("Firefox");
        let safari_root = directory.path.join("Safari");
        let expected_chrome_default = chrome_root.join("Default").join("History");
        let expected_chrome_profile = chrome_root.join("Profile 1").join("History");
        let expected_chrome_deep = chrome_root.join("a").join("b").join("c").join("History");
        fs::create_dir_all(expected_chrome_default.parent().unwrap()).unwrap();
        fs::create_dir_all(expected_chrome_profile.parent().unwrap()).unwrap();
        fs::create_dir_all(expected_chrome_deep.parent().unwrap()).unwrap();
        fs::write(&expected_chrome_default, b"db").unwrap();
        fs::write(&expected_chrome_profile, b"db").unwrap();
        fs::write(&expected_chrome_deep, b"db").unwrap();
        for skipped in [
            chrome_root.join("Default").join("Cache").join("History"),
            chrome_root.join("Extensions").join("History"),
            chrome_root
                .join("Default")
                .join("Code Cache")
                .join("History"),
            chrome_root
                .join("a")
                .join("b")
                .join("c")
                .join("d")
                .join("History"),
        ] {
            fs::create_dir_all(skipped.parent().unwrap()).unwrap();
            fs::write(&skipped, b"db").unwrap();
        }
        let expected_firefox = firefox_root
            .join("Profiles")
            .join("abc.default")
            .join("places.sqlite");
        fs::create_dir_all(expected_firefox.parent().unwrap()).unwrap();
        fs::write(&expected_firefox, b"db").unwrap();
        let skipped_firefox = firefox_root
            .join("Profiles")
            .join("abc.default")
            .join("Cache")
            .join("places.sqlite");
        fs::create_dir_all(skipped_firefox.parent().unwrap()).unwrap();
        fs::write(&skipped_firefox, b"db").unwrap();
        let expected_safari = safari_root.join("History.db");
        fs::create_dir_all(&safari_root).unwrap();
        fs::write(&expected_safari, b"db").unwrap();

        let roots = [
            BrowserRoot::new(chrome_root, "Google Chrome", BrowserDatabaseKind::Chromium),
            BrowserRoot::new(firefox_root, "Firefox", BrowserDatabaseKind::Firefox),
            BrowserRoot::new(safari_root, "Safari", BrowserDatabaseKind::Safari),
        ];
        let discovered = discover_in_roots(&roots);
        assert_eq!(discovered.len(), 5);
        let chrome_entries: Vec<&BrowserDatabase> = discovered
            .iter()
            .filter(|database| database.kind == BrowserDatabaseKind::Chromium)
            .collect();
        assert_eq!(chrome_entries.len(), 3);
        for database in &chrome_entries {
            assert_eq!(database.browser, "Google Chrome");
        }
        let default = chrome_entries
            .iter()
            .find(|database| database.path == expected_chrome_default)
            .unwrap();
        assert_eq!(default.profile, "Default");
        let profile = chrome_entries
            .iter()
            .find(|database| database.path == expected_chrome_profile)
            .unwrap();
        assert_eq!(profile.profile, "Profile 1");
        let deep = chrome_entries
            .iter()
            .find(|database| database.path == expected_chrome_deep)
            .unwrap();
        assert_eq!(deep.profile, "c");
        assert!(chrome_entries.iter().all(|database| {
            !database.path.to_string_lossy().contains("Cache")
                && !database.path.to_string_lossy().contains("Extensions")
                && !database.path.to_string_lossy().contains("/d/")
        }));
        let firefox = discovered
            .iter()
            .find(|database| database.kind == BrowserDatabaseKind::Firefox)
            .unwrap();
        assert_eq!(firefox.browser, "Firefox");
        assert_eq!(firefox.profile, "abc.default");
        assert_eq!(firefox.path, expected_firefox);
        let safari = discovered
            .iter()
            .find(|database| database.kind == BrowserDatabaseKind::Safari)
            .unwrap();
        assert_eq!(safari.browser, "Safari");
        assert_eq!(safari.profile, "Safari");
        assert_eq!(safari.path, expected_safari);
    }

    #[test]
    fn handles_missing_and_permission_denied_history_files() {
        let directory = TempDir::new();
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let missing = BrowserDatabase {
            browser: "Google Chrome".to_string(),
            profile: "Default".to_string(),
            path: directory.path.join("does-not-exist").join("History"),
            kind: BrowserDatabaseKind::Chromium,
        };
        let scan = monitor.scan(&[missing], 100, 100).unwrap();
        assert!(scan.events.is_empty());
        assert!(!scan.has_more);
        assert_eq!(scan.permission_status, "granted");
        assert!(scan.permission_denied.is_empty());
        assert!(scan.errors.is_empty());

        let permission_error = map_io_error(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "denied",
        ));
        assert!(permission_error.is_permission_denied());
        assert!(!permission_error.is_missing());
        let missing_error = map_io_error(std::io::Error::new(std::io::ErrorKind::NotFound, "gone"));
        assert!(missing_error.is_missing());
        assert!(!missing_error.is_permission_denied());
        let other_error = map_io_error(std::io::Error::other("broken"));
        assert!(!other_error.is_permission_denied());
        assert!(!other_error.is_missing());

        let denied = PermissionDeniedDatabase {
            browser: "Google Chrome".to_string(),
            profile: "Default".to_string(),
            path: directory.path.join("History"),
        };
        let event = denied.warning_event("2026-12-30T09:00:00.000Z".to_string());
        assert_eq!(event.kind, EventKind::System);
        assert_eq!(event.severity, Some(Severity::Warning));
        assert_eq!(event.summary, "无法读取浏览器历史记录：Google Chrome");
        assert_eq!(event.details["browser"], "Google Chrome");
        assert_eq!(event.details["profile"], "Default");
        assert_eq!(event.details["permissionDenied"], true);
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_history_file_maps_to_missing_permission_when_enforced() {
        use std::os::unix::fs::PermissionsExt;

        let directory = TempDir::new();
        let database_path = directory
            .path
            .join("Chrome")
            .join("Default")
            .join("History");
        write_chromium_database(
            &database_path,
            &[(
                1,
                "https://example.com/",
                Some("Example"),
                1_700_000_000_000,
                Some(0),
                None,
            )],
        );
        fs::set_permissions(&database_path, fs::Permissions::from_mode(0o000)).unwrap();
        let enforced = fs::File::open(&database_path).is_err();
        let database = chromium_database(&database_path);
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let scan = monitor.scan(&[database], 100, 100).unwrap();
        fs::set_permissions(&database_path, fs::Permissions::from_mode(0o600)).unwrap();
        if enforced {
            assert!(scan.events.is_empty());
            assert_eq!(scan.permission_status, "missing");
            assert_eq!(scan.permission_denied.len(), 1);
            assert_eq!(scan.permission_denied[0].browser, "Google Chrome");
        } else {
            assert_eq!(scan.events.len(), 1);
            assert_eq!(scan.permission_status, "granted");
            assert!(scan.permission_denied.is_empty());
        }
    }

    #[test]
    fn truncates_event_fields_and_details_to_contract_limits() {
        let directory = TempDir::new();
        let database_path = directory
            .path
            .join("Chrome")
            .join("Default")
            .join("History");
        let long_url = format!("https://Example.com/{}", "a\"".repeat(2_000));
        let long_title = "标题\"".repeat(1_500);
        write_chromium_database(
            &database_path,
            &[(
                1,
                &long_url,
                Some(&long_title),
                1_700_000_000_000,
                Some(0),
                None,
            )],
        );
        let database = chromium_database(&database_path);
        let mut monitor = BrowserHistoryMonitor::new(directory.path.join("config"));
        let scan = monitor.scan(&[database], 100, 100).unwrap();
        assert_eq!(scan.events.len(), 1);
        let event = &scan.events[0];
        assert!(event.url.as_deref().unwrap().chars().count() <= MAX_URL_CHARS);
        assert!(event.window_title.as_deref().unwrap().chars().count() <= MAX_TITLE_CHARS);
        assert!(event.summary.chars().count() <= MAX_SUMMARY_CHARS);
        assert!(event.domain.as_deref().unwrap().chars().count() <= MAX_DOMAIN_CHARS);
        let encoded = serde_json::to_vec(&event.details).unwrap();
        assert!(
            encoded.len() <= MAX_DETAILS_BYTES,
            "details size {}",
            encoded.len()
        );
    }
}
