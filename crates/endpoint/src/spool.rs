use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::api::{EventBatch, ScreenshotRecord};
use crate::clock::unix_millis_now;
use crate::error::EndpointError;
use crate::model::EndpointEvent;
use crate::storage::atomic_write;

pub(crate) const SPOOL_MAX_BYTES: u64 = 50 * 1024 * 1024;
pub(crate) const EVENT_BATCH_LIMIT: usize = 50;
const MAX_EVENT_BATCH_EVENTS: usize = 200;

pub(crate) struct Spool {
    root: PathBuf,
    max_bytes: u64,
    sequence: AtomicU64,
    guard: Mutex<()>,
}

pub(crate) struct PendingBatch {
    pub path: PathBuf,
    pub batch: EventBatch,
}

pub(crate) struct PendingScreenshot {
    pub meta_path: PathBuf,
    pub bin_path: PathBuf,
    pub meta: ScreenshotRecord,
}

impl Spool {
    pub(crate) fn new(config_dir: &Path) -> Self {
        Self::with_max_bytes(config_dir, SPOOL_MAX_BYTES)
    }

    pub(crate) fn with_max_bytes(config_dir: &Path, max_bytes: u64) -> Self {
        Self {
            root: config_dir.join("spool"),
            max_bytes,
            sequence: AtomicU64::new(0),
            guard: Mutex::new(()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, ()> {
        self.guard.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn events_dir(&self) -> PathBuf {
        self.root.join("events")
    }

    fn screenshots_dir(&self) -> PathBuf {
        self.root.join("screenshots")
    }

    fn quarantine_dir(&self) -> PathBuf {
        self.root.join("quarantine")
    }

    #[cfg(test)]
    pub(crate) fn persist_event(&self, event: &EndpointEvent) -> Result<(), EndpointError> {
        self.persist_events(std::slice::from_ref(event))
    }

    pub(crate) fn persist_events(&self, events: &[EndpointEvent]) -> Result<(), EndpointError> {
        let _guard = self.lock();
        let events_dir = self.events_dir();
        ensure_dir(&events_dir)?;
        for event in events {
            let sequence = self.sequence.fetch_add(1, Ordering::Relaxed);
            let safe_id = sanitize_component(&event.event_id);
            let name = format!(
                "evt-{:020}-{:010}-{safe_id}.json",
                unix_millis_now(),
                sequence
            );
            let bytes = serde_json::to_vec(event)
                .map_err(|error| EndpointError::Storage(format!("encode event: {error}")))?;
            atomic_write(&events_dir.join(name), &bytes)?;
        }
        self.enforce_budget_locked()
    }

    pub(crate) fn create_event_batch(
        &self,
        limit: usize,
    ) -> Result<Option<PendingBatch>, EndpointError> {
        let limit = limit.clamp(1, MAX_EVENT_BATCH_EVENTS);
        let _guard = self.lock();
        let events_dir = self.events_dir();
        ensure_dir(&events_dir)?;

        let entries = list_entries(&events_dir)?;
        for (_, path) in entries
            .iter()
            .filter(|(name, _)| name.starts_with("batch-") && name.ends_with(".json"))
        {
            match read_event_batch(path) {
                Ok(batch)
                    if !batch.events.is_empty() && batch.events.len() <= MAX_EVENT_BATCH_EVENTS =>
                {
                    return Ok(Some(PendingBatch {
                        path: path.clone(),
                        batch,
                    }));
                }
                _ => {
                    self.quarantine_file_locked(path)?;
                }
            }
        }

        let mut event_files: Vec<(PathBuf, EndpointEvent)> = Vec::new();
        for (_, path) in entries
            .iter()
            .filter(|(name, _)| name.starts_with("evt-") && name.ends_with(".json"))
        {
            if event_files.len() >= limit {
                break;
            }
            let bytes = match fs::read(path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => {
                    self.quarantine_file_locked(path)?;
                    continue;
                }
            };
            match serde_json::from_slice::<EndpointEvent>(&bytes) {
                Ok(event) => event_files.push((path.clone(), event)),
                Err(_) => {
                    self.quarantine_file_locked(path)?;
                }
            }
        }
        if event_files.is_empty() {
            return Ok(None);
        }

        let batch = EventBatch {
            events: event_files.iter().map(|(_, event)| event.clone()).collect(),
        };
        let sequence = self.sequence.fetch_add(1, Ordering::Relaxed);
        let first_timestamp = event_files
            .first()
            .and_then(|(path, _)| path.file_name())
            .and_then(|name| name.to_str())
            .map(parse_timestamp)
            .filter(|timestamp| *timestamp > 0)
            .unwrap_or_else(unix_millis_now);
        let batch_name = format!("batch-{first_timestamp:020}-{sequence:010}.json");
        let batch_path = events_dir.join(batch_name);
        let bytes = serde_json::to_vec(&batch)
            .map_err(|error| EndpointError::Storage(format!("encode event batch: {error}")))?;
        atomic_write(&batch_path, &bytes)?;
        for (path, _) in &event_files {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(EndpointError::Storage(format!(
                        "remove spooled event {}: {error}",
                        path.display()
                    )));
                }
            }
        }
        Ok(Some(PendingBatch {
            path: batch_path,
            batch,
        }))
    }

    pub(crate) fn remove_batch(&self, path: &Path) -> Result<(), EndpointError> {
        let _guard = self.lock();
        remove_file_if_exists(path)
    }

    pub(crate) fn quarantine_batch(&self, path: &Path) -> Result<(), EndpointError> {
        let _guard = self.lock();
        self.quarantine_file_locked(path)
    }

    pub(crate) fn persist_screenshot(
        &self,
        meta: &ScreenshotRecord,
        bytes: &[u8],
    ) -> Result<(), EndpointError> {
        let _guard = self.lock();
        let screenshots_dir = self.screenshots_dir();
        ensure_dir(&screenshots_dir)?;
        let sequence = self.sequence.fetch_add(1, Ordering::Relaxed);
        let safe_id = sanitize_component(&meta.frame_id);
        let stem = format!("shot-{:020}-{:010}-{safe_id}", unix_millis_now(), sequence);
        let bin_path = screenshots_dir.join(format!("{stem}.bin"));
        let meta_path = screenshots_dir.join(format!("{stem}.json"));
        atomic_write(&bin_path, bytes)?;
        let mut stored = meta.clone();
        stored.data_base64 = None;
        let encoded = serde_json::to_vec(&stored).map_err(|error| {
            EndpointError::Storage(format!("encode screenshot metadata: {error}"))
        })?;
        if let Err(error) = atomic_write(&meta_path, &encoded) {
            let _ = fs::remove_file(&bin_path);
            return Err(error);
        }
        self.enforce_budget_locked()
    }

    pub(crate) fn next_screenshot(&self) -> Result<Option<PendingScreenshot>, EndpointError> {
        let _guard = self.lock();
        let screenshots_dir = self.screenshots_dir();
        ensure_dir(&screenshots_dir)?;
        let entries = list_entries(&screenshots_dir)?;
        for (_, meta_path) in entries
            .iter()
            .filter(|(name, _)| name.starts_with("shot-") && name.ends_with(".json"))
        {
            let bytes = match fs::read(meta_path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(EndpointError::Storage(format!(
                        "read screenshot metadata {}: {error}",
                        meta_path.display()
                    )));
                }
            };
            let mut meta: ScreenshotRecord = match serde_json::from_slice(&bytes) {
                Ok(meta) => meta,
                Err(_) => {
                    self.quarantine_screenshot_files_locked(meta_path)?;
                    continue;
                }
            };
            meta.data_base64 = None;
            let bin_path = meta_path.with_extension("bin");
            if !bin_path.is_file() {
                self.quarantine_screenshot_files_locked(meta_path)?;
                continue;
            }
            return Ok(Some(PendingScreenshot {
                meta_path: meta_path.clone(),
                bin_path,
                meta,
            }));
        }
        Ok(None)
    }

    pub(crate) fn read_screenshot_bytes(
        &self,
        item: &PendingScreenshot,
    ) -> Result<Vec<u8>, EndpointError> {
        fs::read(&item.bin_path).map_err(|error| {
            EndpointError::Storage(format!(
                "read screenshot payload {}: {error}",
                item.bin_path.display()
            ))
        })
    }

    pub(crate) fn remove_screenshot(&self, item: &PendingScreenshot) -> Result<(), EndpointError> {
        let _guard = self.lock();
        remove_file_if_exists(&item.meta_path)?;
        remove_file_if_exists(&item.bin_path)
    }

    pub(crate) fn quarantine_screenshot(
        &self,
        item: &PendingScreenshot,
    ) -> Result<(), EndpointError> {
        let _guard = self.lock();
        self.quarantine_screenshot_files_locked(&item.meta_path)
    }

    pub(crate) fn pending_count(&self) -> Result<usize, EndpointError> {
        let _guard = self.lock();
        let mut pending = 0;
        for (name, path) in list_entries(&self.events_dir())? {
            if !name.ends_with(".json") {
                continue;
            }
            if name.starts_with("batch-") {
                pending += read_event_batch(&path)
                    .map(|batch| batch.events.len().max(1))
                    .unwrap_or(1);
            } else if name.starts_with("evt-") {
                pending += 1;
            }
        }
        for (name, _) in list_entries(&self.screenshots_dir())? {
            if name.starts_with("shot-") && name.ends_with(".json") {
                pending += 1;
            }
        }
        Ok(pending)
    }

    fn quarantine_screenshot_files_locked(&self, meta_path: &Path) -> Result<(), EndpointError> {
        let bin_path = meta_path.with_extension("bin");
        self.quarantine_file_locked(meta_path)?;
        if bin_path.exists() {
            self.quarantine_file_locked(&bin_path)?;
        }
        Ok(())
    }

    fn quarantine_file_locked(&self, source: &Path) -> Result<(), EndpointError> {
        let quarantine_dir = self.quarantine_dir();
        ensure_dir(&quarantine_dir)?;
        let Some(name) = source.file_name() else {
            return remove_file_if_exists(source);
        };
        let destination = quarantine_dir.join(name);
        if destination.exists() {
            remove_file_if_exists(&destination)?;
        }
        match fs::rename(source, &destination) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => {
                if fs::remove_file(source).is_ok() {
                    Ok(())
                } else {
                    Err(EndpointError::Storage(format!(
                        "quarantine {}: {error}",
                        source.display()
                    )))
                }
            }
        }
    }

    fn enforce_budget_locked(&self) -> Result<(), EndpointError> {
        struct BudgetEntry {
            timestamp: u64,
            sort_key: String,
            size: u64,
            paths: Vec<PathBuf>,
        }

        let mut entries: Vec<BudgetEntry> = Vec::new();
        for (name, path) in list_entries(&self.events_dir())? {
            if !name.ends_with(".json") || !(name.starts_with("evt-") || name.starts_with("batch-"))
            {
                continue;
            }
            let size = file_size(&path)?;
            entries.push(BudgetEntry {
                timestamp: parse_timestamp(&name),
                sort_key: name,
                size,
                paths: vec![path],
            });
        }

        let mut shot_sizes: std::collections::HashMap<
            String,
            (u64, Option<PathBuf>, Option<PathBuf>),
        > = std::collections::HashMap::new();
        for (name, path) in list_entries(&self.screenshots_dir())? {
            if !name.starts_with("shot-") {
                continue;
            }
            let Some(stem) = name.rsplit_once('.').map(|(stem, _)| stem.to_string()) else {
                continue;
            };
            let size = file_size(&path)?;
            let record = shot_sizes.entry(stem).or_insert((0, None, None));
            record.0 = record.0.saturating_add(size);
            if name.ends_with(".json") {
                record.1 = Some(path);
            } else if name.ends_with(".bin") {
                record.2 = Some(path);
            }
        }
        for (stem, (size, meta_path, bin_path)) in shot_sizes {
            let mut paths = Vec::new();
            if let Some(path) = meta_path {
                paths.push(path);
            }
            if let Some(path) = bin_path {
                paths.push(path);
            }
            if !paths.is_empty() {
                entries.push(BudgetEntry {
                    timestamp: parse_timestamp(&stem),
                    sort_key: stem,
                    size,
                    paths,
                });
            }
        }

        let mut total: u64 = entries.iter().map(|entry| entry.size).sum();
        if total <= self.max_bytes {
            return Ok(());
        }
        entries.sort_by(|left, right| {
            left.timestamp
                .cmp(&right.timestamp)
                .then_with(|| left.sort_key.cmp(&right.sort_key))
        });
        for entry in entries {
            if total <= self.max_bytes {
                break;
            }
            for path in &entry.paths {
                remove_file_if_exists(path)?;
            }
            total = total.saturating_sub(entry.size);
        }
        Ok(())
    }
}

fn ensure_dir(directory: &Path) -> Result<(), EndpointError> {
    fs::create_dir_all(directory).map_err(|error| {
        EndpointError::Storage(format!(
            "create spool directory {}: {error}",
            directory.display()
        ))
    })
}

fn remove_file_if_exists(path: &Path) -> Result<(), EndpointError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(EndpointError::Storage(format!(
            "remove {}: {error}",
            path.display()
        ))),
    }
}

fn file_size(path: &Path) -> Result<u64, EndpointError> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(EndpointError::Storage(format!(
            "read metadata {}: {error}",
            path.display()
        ))),
    }
}

fn list_entries(directory: &Path) -> Result<Vec<(String, PathBuf)>, EndpointError> {
    let reader = match fs::read_dir(directory) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(EndpointError::Storage(format!(
                "read spool directory {}: {error}",
                directory.display()
            )));
        }
    };
    let mut entries = Vec::new();
    for entry in reader {
        let entry = entry.map_err(|error| {
            EndpointError::Storage(format!(
                "read spool entry in {}: {error}",
                directory.display()
            ))
        })?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let file_type = entry.file_type().map_err(|error| {
            EndpointError::Storage(format!(
                "read spool file type {}: {error}",
                entry.path().display()
            ))
        })?;
        if file_type.is_file() {
            entries.push((name, entry.path()));
        }
    }
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(entries)
}

fn read_event_batch(path: &Path) -> Result<EventBatch, EndpointError> {
    let bytes = fs::read(path).map_err(|error| {
        EndpointError::Storage(format!("read event batch {}: {error}", path.display()))
    })?;
    serde_json::from_slice::<EventBatch>(&bytes).map_err(|error| {
        EndpointError::Storage(format!("decode event batch {}: {error}", path.display()))
    })
}

fn parse_timestamp(name: &str) -> u64 {
    name.split('-')
        .nth(1)
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0)
}

fn sanitize_component(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .take(64)
        .collect();
    if cleaned.is_empty() {
        "item".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use uuid::Uuid;

    use super::*;
    use crate::model::{EventKind, Severity};

    fn temp_config_dir() -> PathBuf {
        std::env::temp_dir().join(format!("string-bag-endpoint-spool-{}", Uuid::new_v4()))
    }

    fn sample_event(id: &str, summary_chars: usize) -> EndpointEvent {
        EndpointEvent {
            event_id: id.to_string(),
            kind: EventKind::System,
            occurred_at: crate::clock::now_rfc3339(),
            app_name: None,
            window_title: None,
            url: None,
            domain: None,
            pid: None,
            process_name: None,
            file_path: None,
            severity: Some(Severity::Info),
            summary: "x".repeat(summary_chars),
            details: json!({}),
        }
    }

    fn sample_screenshot(frame_id: &str) -> ScreenshotRecord {
        ScreenshotRecord {
            frame_id: frame_id.to_string(),
            captured_at: crate::clock::now_rfc3339(),
            kind: "recording_frame".to_string(),
            recording_id: Some("recording-1".to_string()),
            monitor: "primary".to_string(),
            width: 100,
            height: 50,
            mime_type: "image/jpeg".to_string(),
            visual_hash: "0000000000000000".to_string(),
            data_base64: None,
        }
    }

    #[test]
    fn event_batch_is_persisted_oldest_first_and_reused_after_restart() {
        let dir = temp_config_dir();
        let spool = Spool::new(&dir);
        spool.persist_event(&sample_event("event-1", 10)).unwrap();
        spool.persist_event(&sample_event("event-2", 10)).unwrap();
        spool.persist_event(&sample_event("event-3", 10)).unwrap();
        assert_eq!(spool.pending_count().unwrap(), 3);

        let batch = spool.create_event_batch(2).unwrap().unwrap();
        assert_eq!(batch.batch.events.len(), 2);
        assert_eq!(batch.batch.events[0].event_id, "event-1");
        assert_eq!(batch.batch.events[1].event_id, "event-2");
        assert!(batch.path.is_file());
        assert_eq!(spool.pending_count().unwrap(), 3);

        let reopened = Spool::new(&dir);
        let existing = reopened.create_event_batch(50).unwrap().unwrap();
        assert_eq!(existing.path, batch.path);
        assert_eq!(existing.batch.events.len(), 2);

        reopened.remove_batch(&existing.path).unwrap();
        assert_eq!(reopened.pending_count().unwrap(), 1);
        let remaining = reopened.create_event_batch(50).unwrap().unwrap();
        assert_eq!(remaining.batch.events.len(), 1);
        assert_eq!(remaining.batch.events[0].event_id, "event-3");
        reopened.remove_batch(&remaining.path).unwrap();
        assert_eq!(reopened.pending_count().unwrap(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_entries_are_quarantined_without_blocking_valid_events() {
        let dir = temp_config_dir();
        let spool = Spool::new(&dir);
        spool
            .persist_event(&sample_event("good-event", 10))
            .unwrap();
        let corrupt = spool
            .events_dir()
            .join("evt-00000000000000000001-0000000000-bad.json");
        fs::write(&corrupt, b"{not-json").unwrap();

        let batch = spool.create_event_batch(10).unwrap().unwrap();
        assert_eq!(batch.batch.events.len(), 1);
        assert_eq!(batch.batch.events[0].event_id, "good-event");
        let quarantined = spool
            .quarantine_dir()
            .join("evt-00000000000000000001-0000000000-bad.json");
        assert!(quarantined.is_file());
        assert!(!corrupt.exists());

        spool.quarantine_batch(&batch.path).unwrap();
        assert!(!batch.path.exists());
        assert_eq!(spool.pending_count().unwrap(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn screenshot_spool_roundtrips_and_quarantines_invalid_items() {
        let dir = temp_config_dir();
        let spool = Spool::new(&dir);
        let meta = sample_screenshot("frame-1");
        let bytes = vec![0xFF, 0xD8, 1, 2, 3, 4];
        spool.persist_screenshot(&meta, &bytes).unwrap();
        assert_eq!(spool.pending_count().unwrap(), 1);

        let item = spool.next_screenshot().unwrap().unwrap();
        assert_eq!(item.meta.frame_id, "frame-1");
        assert_eq!(item.meta.kind, "recording_frame");
        assert_eq!(item.meta.recording_id.as_deref(), Some("recording-1"));
        assert_eq!(item.meta.monitor, "primary");
        assert_eq!(spool.read_screenshot_bytes(&item).unwrap(), bytes);
        spool.remove_screenshot(&item).unwrap();
        assert_eq!(spool.pending_count().unwrap(), 0);

        let meta = sample_screenshot("frame-2");
        spool.persist_screenshot(&meta, &bytes).unwrap();
        let item = spool.next_screenshot().unwrap().unwrap();
        spool.quarantine_screenshot(&item).unwrap();
        assert_eq!(spool.pending_count().unwrap(), 0);
        assert!(
            spool
                .quarantine_dir()
                .join(item.meta_path.file_name().unwrap())
                .is_file()
        );

        let corrupt_meta = spool
            .screenshots_dir()
            .join("shot-00000000000000000001-0000000000-bad.json");
        fs::write(&corrupt_meta, b"{broken").unwrap();
        assert!(spool.next_screenshot().unwrap().is_none());
        assert!(!corrupt_meta.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn budget_enforcement_drops_oldest_events() {
        let dir = temp_config_dir();
        let max_bytes = 1700;
        let spool = Spool::with_max_bytes(&dir, max_bytes);
        for index in 0..4 {
            spool
                .persist_event(&sample_event(&format!("budget-{index}"), 500))
                .unwrap();
        }
        let names: Vec<String> = list_entries(&spool.events_dir())
            .unwrap()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert!(!names.iter().any(|name| name.contains("budget-0")));
        assert!(names.iter().any(|name| name.contains("budget-3")));
        let total: u64 = list_entries(&spool.events_dir())
            .unwrap()
            .iter()
            .map(|(_, path)| file_size(path).unwrap())
            .sum();
        assert!(total <= max_bytes, "total {total} exceeded {max_bytes}");
        assert!(spool.pending_count().unwrap() >= 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
