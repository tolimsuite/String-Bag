use smooth_platform as os;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

const DOMAIN: &str = "com.apple.dock";
const KEYS: [(&str, Kind); 5] = [("autohide", Kind::Bool), ("autohide-delay", Kind::Float), ("autohide-time-modifier", Kind::Float), ("no-bouncing", Kind::Bool), ("launchanim", Kind::Bool)];

#[derive(Clone, Copy)]
enum Kind {
    Bool,
    Float,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub autohide: Option<String>,
    pub autohide_delay: Option<String>,
    pub autohide_time_modifier: Option<String>,
    pub no_bouncing: Option<String>,
    pub launchanim: Option<String>,
}

pub fn state_path() -> PathBuf {
    os::util::data_dir().join("dock-state.json")
}

pub fn to_json(snapshot: &Snapshot) -> String {
    serde_json::json!({
        "autohide": snapshot.autohide,
        "autohide-delay": snapshot.autohide_delay,
        "autohide-time-modifier": snapshot.autohide_time_modifier,
        "no-bouncing": snapshot.no_bouncing,
        "launchanim": snapshot.launchanim,
    })
    .to_string()
}

pub fn from_json(text: &str) -> Option<Snapshot> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    let field = |name: &str| object.get(name).and_then(serde_json::Value::as_str).map(str::to_string);
    Some(Snapshot {
        autohide: field("autohide"),
        autohide_delay: field("autohide-delay"),
        autohide_time_modifier: field("autohide-time-modifier"),
        no_bouncing: field("no-bouncing"),
        launchanim: field("launchanim"),
    })
}

fn restore_with(path: &Path, restore: impl FnOnce(&Snapshot) -> io::Result<()>) -> io::Result<bool> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let snapshot = from_json(&text).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "dock state is not valid"))?;
    restore(&snapshot)?;
    std::fs::remove_file(path)?;
    Ok(true)
}

fn ensure_state(path: &Path, capture: impl FnOnce() -> Snapshot) -> io::Result<()> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            if from_json(&text).is_none() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "existing dock state is not valid"));
            }
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => std::fs::write(path, to_json(&capture())),
        Err(e) => Err(e),
    }
}

fn guard_until(path: &Path, mut alive: impl FnMut() -> bool, mut wait: impl FnMut(), restore: impl FnOnce(&Snapshot) -> io::Result<()>) -> io::Result<bool> {
    while alive() {
        if !path.exists() {
            return Ok(false);
        }
        wait();
    }
    restore_with(path, restore)
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::process::{Command, Stdio};

    pub fn output(program: &str, args: &[&str]) -> Option<String> {
        let result = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        result.status.success().then(|| String::from_utf8_lossy(&result.stdout).trim().to_string())
    }

    fn status(program: &str, args: &[&str]) -> bool {
        Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
    }

    fn read_key(key: &str) -> Option<String> {
        output("defaults", &["read", DOMAIN, key]).filter(|value| !value.is_empty())
    }

    fn write_key(key: &str, kind: Kind, value: Option<&str>) {
        let Some(value) = value else {
            let _ = status("defaults", &["delete", DOMAIN, key]);
            return;
        };
        match kind {
            Kind::Bool => {
                let on = matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes");
                let _ = status("defaults", &["write", DOMAIN, key, "-bool", if on { "true" } else { "false" }]);
            }
            Kind::Float => {
                if value.parse::<f64>().is_ok() {
                    let _ = status("defaults", &["write", DOMAIN, key, "-float", value]);
                } else {
                    let _ = status("defaults", &["write", DOMAIN, key, "-string", value]);
                }
            }
        }
    }

    fn restart_dock() {
        let _ = status("killall", &["Dock"]);
    }

    pub fn available() -> bool {
        Command::new("defaults").arg("help").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).output().is_ok()
    }

    pub fn snapshot() -> Snapshot {
        Snapshot {
            autohide: read_key("autohide"),
            autohide_delay: read_key("autohide-delay"),
            autohide_time_modifier: read_key("autohide-time-modifier"),
            no_bouncing: read_key("no-bouncing"),
            launchanim: read_key("launchanim"),
        }
    }

    pub fn apply_hidden() {
        write_key("autohide", Kind::Bool, Some("1"));
        write_key("autohide-delay", Kind::Float, Some("1000"));
        write_key("autohide-time-modifier", Kind::Float, Some("0"));
        write_key("no-bouncing", Kind::Bool, Some("1"));
        write_key("launchanim", Kind::Bool, Some("0"));
        restart_dock();
    }

    pub fn apply_snapshot(snapshot: &Snapshot) {
        let values = [snapshot.autohide.as_deref(), snapshot.autohide_delay.as_deref(), snapshot.autohide_time_modifier.as_deref(), snapshot.no_bouncing.as_deref(), snapshot.launchanim.as_deref()];
        for ((key, kind), value) in KEYS.iter().zip(values) {
            write_key(key, *kind, value);
        }
        restart_dock();
    }

    pub fn spawn_guard(path: &Path) -> bool {
        let Ok(exe) = std::env::current_exe() else { return false };
        let mut command = Command::new(exe);
        command.arg("--guard-dock").arg(std::process::id().to_string()).arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        command.spawn().is_ok()
    }

    pub fn alive(pid: i32) -> bool {
        unsafe extern "C" {
            fn kill(pid: i32, signal: i32) -> i32;
        }
        // SAFETY: kill with signal 0 only checks whether the process exists.
        unsafe { kill(pid, 0) == 0 }
    }
}

#[cfg(target_os = "macos")]
pub fn snapshot() -> Snapshot {
    if !platform::available() {
        return Snapshot { autohide: None, autohide_delay: None, autohide_time_modifier: None, no_bouncing: None, launchanim: None };
    }
    platform::snapshot()
}

pub struct DockGuard {
    path: PathBuf,
    armed: bool,
}

impl DockGuard {
    pub fn restore(&mut self) {
        if !self.armed {
            return;
        }
        self.armed = false;
        if let Err(e) = restore_file(&self.path) {
            eprintln!("could not restore the Dock: {e}");
        }
    }
}

impl Drop for DockGuard {
    fn drop(&mut self) {
        self.restore();
    }
}

#[cfg(target_os = "macos")]
pub fn take_over() -> Option<DockGuard> {
    if !platform::available() {
        return None;
    }
    let path = state_path();
    if let Some(parent) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            eprintln!("could not create the data folder for the Dock state: {e}");
            return None;
        }
    }
    // Keep a leftover snapshot from an earlier run so hidden settings are never saved as the user's own.
    if let Err(e) = ensure_state(&path, platform::snapshot) {
        eprintln!("could not prepare the Dock state: {e}");
        return None;
    }
    platform::apply_hidden();
    if !platform::spawn_guard(&path) {
        if let Err(e) = restore_file(&path) {
            eprintln!("could not restore the Dock after the guard failed to start: {e}");
        }
        return None;
    }
    Some(DockGuard { path, armed: true })
}

#[cfg(not(target_os = "macos"))]
pub fn take_over() -> Option<DockGuard> {
    None
}

#[cfg(target_os = "macos")]
fn restore_snapshot(snapshot: &Snapshot) -> io::Result<()> {
    platform::apply_snapshot(snapshot);
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn restore_snapshot(_snapshot: &Snapshot) -> io::Result<()> {
    Ok(())
}

fn restore_file(path: &Path) -> io::Result<()> {
    restore_with(path, restore_snapshot).map(|_| ())
}

fn restore_offline_at(path: &Path, restore: impl FnOnce(&Snapshot) -> io::Result<()>) -> bool {
    match restore_with(path, restore) {
        Ok(restored) => restored,
        Err(e) => {
            eprintln!("could not restore the Dock: {e}");
            false
        }
    }
}

pub fn restore_offline() -> bool {
    restore_offline_at(&state_path(), restore_snapshot)
}

#[cfg(target_os = "macos")]
fn ignore_termination_signals() {
    const SIGHUP: i32 = 1;
    const SIGTERM: i32 = 15;
    const SIG_IGN: usize = 1;
    unsafe extern "C" {
        fn signal(signal: i32, handler: usize) -> usize;
    }
    // SAFETY: SIG_IGN has no handler and keeps the guard alive until the parent exits.
    unsafe {
        signal(SIGHUP, SIG_IGN);
        signal(SIGTERM, SIG_IGN);
    }
}

#[cfg(target_os = "macos")]
pub fn guard(parent: i32, state: &str) {
    let path = PathBuf::from(state);
    ignore_termination_signals();
    let result = guard_until(&path, || platform::alive(parent), || std::thread::sleep(Duration::from_millis(300)), restore_snapshot);
    if let Err(e) = result {
        eprintln!("could not restore the Dock: {e}");
    }
}

#[cfg(not(target_os = "macos"))]
pub fn guard(_parent: i32, _state: &str) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!("string-bag-dock-{}-{name}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sample_snapshot() -> Snapshot {
        Snapshot { autohide: Some("0".into()), autohide_delay: None, autohide_time_modifier: Some("0.5".into()), no_bouncing: None, launchanim: Some("1".into()) }
    }

    #[test]
    fn dock_snapshot_round_trips_and_keeps_missing_keys_as_null() {
        let snapshot = sample_snapshot();
        let text = to_json(&snapshot);
        assert_eq!(from_json(&text), Some(snapshot));
        assert!(text.contains("\"autohide-delay\":null"));
        assert_eq!(from_json("not json"), None);
    }

    #[test]
    fn dock_snapshot_accepts_missing_keys_and_rejects_non_objects() {
        let parsed = from_json(r#"{"autohide":"1"}"#).expect("object with one key");
        assert_eq!(parsed, Snapshot { autohide: Some("1".into()), autohide_delay: None, autohide_time_modifier: None, no_bouncing: None, launchanim: None });
        assert_eq!(from_json("{}"), Some(Snapshot { autohide: None, autohide_delay: None, autohide_time_modifier: None, no_bouncing: None, launchanim: None }));
        assert_eq!(from_json("[]"), None);
        assert_eq!(from_json("null"), None);
    }

    #[test]
    fn ensure_state_keeps_existing_stale_snapshot() {
        let dir = TempDir::new("stale");
        let path = dir.file("dock-state.json");
        let original = sample_snapshot();
        let original_json = to_json(&original);
        std::fs::write(&path, &original_json).unwrap();
        let captured = Cell::new(false);
        ensure_state(&path, || {
            captured.set(true);
            Snapshot { autohide: Some("hidden".into()), autohide_delay: None, autohide_time_modifier: None, no_bouncing: None, launchanim: None }
        })
        .unwrap();
        assert!(!captured.get());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original_json);
        assert_eq!(from_json(&original_json), Some(original));
    }

    #[test]
    fn ensure_state_writes_snapshot_when_no_state_file_exists() {
        let dir = TempDir::new("fresh");
        let path = dir.file("dock-state.json");
        let original = sample_snapshot();
        ensure_state(&path, || original.clone()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(from_json(&text), Some(original));
    }

    #[test]
    fn ensure_state_rejects_invalid_existing_state_without_overwriting() {
        let dir = TempDir::new("invalid-state");
        let path = dir.file("dock-state.json");
        std::fs::write(&path, "not json").unwrap();
        let captured = Cell::new(false);
        let error = ensure_state(&path, || {
            captured.set(true);
            sample_snapshot()
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!captured.get());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "not json");
    }

    #[test]
    fn restore_with_applies_stale_snapshot_and_removes_state_file() {
        let dir = TempDir::new("restore-stale");
        let path = dir.file("dock-state.json");
        let original = sample_snapshot();
        std::fs::write(&path, to_json(&original)).unwrap();
        let applied = Cell::new(0);
        let restored = restore_with(&path, |snapshot| {
            assert_eq!(snapshot, &original);
            applied.set(applied.get() + 1);
            Ok(())
        })
        .unwrap();
        assert!(restored);
        assert_eq!(applied.get(), 1);
        assert!(!path.exists());
    }

    #[test]
    fn restore_with_missing_state_is_a_noop() {
        let dir = TempDir::new("restore-missing");
        let path = dir.file("dock-state.json");
        let applied = Cell::new(false);
        let restored = restore_with(&path, |_| {
            applied.set(true);
            Ok(())
        })
        .unwrap();
        assert!(!restored);
        assert!(!applied.get());
    }

    #[test]
    fn restore_with_invalid_json_fails_and_keeps_state_file() {
        let dir = TempDir::new("restore-invalid");
        let path = dir.file("dock-state.json");
        std::fs::write(&path, "not json").unwrap();
        let applied = Cell::new(false);
        let error = restore_with(&path, |_| {
            applied.set(true);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!applied.get());
        assert!(path.exists());
    }

    #[test]
    fn restore_with_keeps_state_file_when_apply_fails() {
        let dir = TempDir::new("restore-apply-failure");
        let path = dir.file("dock-state.json");
        std::fs::write(&path, to_json(&sample_snapshot())).unwrap();
        let error = restore_with(&path, |_| Err(io::Error::other("defaults failed"))).unwrap_err();
        assert_eq!(error.to_string(), "defaults failed");
        assert!(path.exists());
    }

    #[test]
    fn restore_offline_helper_reports_missing_state_as_false() {
        let dir = TempDir::new("offline-missing");
        let path = dir.file("dock-state.json");
        let called = Cell::new(false);
        let restored = restore_offline_at(&path, |_| {
            called.set(true);
            Ok(())
        });
        assert!(!restored);
        assert!(!called.get());
    }

    #[test]
    fn restore_offline_helper_restores_and_removes_valid_state() {
        let dir = TempDir::new("offline-valid");
        let path = dir.file("dock-state.json");
        let original = sample_snapshot();
        std::fs::write(&path, to_json(&original)).unwrap();
        let applied = Cell::new(false);
        let restored = restore_offline_at(&path, |snapshot| {
            assert_eq!(snapshot, &original);
            applied.set(true);
            Ok(())
        });
        assert!(restored);
        assert!(applied.get());
        assert!(!path.exists());
    }

    #[test]
    fn restore_offline_helper_returns_false_for_invalid_state() {
        let dir = TempDir::new("offline-invalid");
        let path = dir.file("dock-state.json");
        std::fs::write(&path, "not json").unwrap();
        let called = Cell::new(false);
        let restored = restore_offline_at(&path, |_| {
            called.set(true);
            Ok(())
        });
        assert!(!restored);
        assert!(!called.get());
        assert!(path.exists());
    }

    #[test]
    fn guard_restores_once_after_parent_exits() {
        let dir = TempDir::new("guard-once");
        let path = dir.file("dock-state.json");
        let original = sample_snapshot();
        std::fs::write(&path, to_json(&original)).unwrap();
        let checks = Cell::new(0);
        let waits = Cell::new(0);
        let applied = Cell::new(0);
        let outcome = guard_until(
            &path,
            || {
                checks.set(checks.get() + 1);
                checks.get() < 3
            },
            || waits.set(waits.get() + 1),
            |snapshot| {
                assert_eq!(snapshot, &original);
                applied.set(applied.get() + 1);
                Ok(())
            },
        )
        .unwrap();
        assert!(outcome);
        assert_eq!(checks.get(), 3);
        assert_eq!(waits.get(), 2);
        assert_eq!(applied.get(), 1);
        assert!(!path.exists());
    }

    #[test]
    fn guard_stops_without_restoring_when_state_file_is_gone() {
        let dir = TempDir::new("guard-gone");
        let path = dir.file("dock-state.json");
        let waits = Cell::new(0);
        let applied = Cell::new(false);
        let outcome = guard_until(
            &path,
            || true,
            || waits.set(waits.get() + 1),
            |_| {
                applied.set(true);
                Ok(())
            },
        )
        .unwrap();
        assert!(!outcome);
        assert_eq!(waits.get(), 0);
        assert!(!applied.get());
    }

    #[test]
    fn guard_missing_state_after_parent_exit_is_a_noop() {
        let dir = TempDir::new("guard-missing-after-exit");
        let path = dir.file("dock-state.json");
        let applied = Cell::new(false);
        let outcome = guard_until(
            &path,
            || {
                std::fs::remove_file(&path).ok();
                false
            },
            || {},
            |_| {
                applied.set(true);
                Ok(())
            },
        )
        .unwrap();
        assert!(!outcome);
        assert!(!applied.get());
    }
}
