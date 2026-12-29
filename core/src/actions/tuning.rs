use std::path::Path;

use serde::{Deserialize, Serialize};

use hive::platform::{
    ApplyReport, Tunable, TunableBackend, TuningProfile, TuningSnapshot,
    apply_profile as hive_apply_profile, apply_profile_with, list_tunables as hive_list_tunables,
    profiles, restore as hive_restore, restore_with, snapshot,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotFileReport {
    pub path: String,
    pub platform: String,
    pub entries: usize,
}

pub fn list_tunables_impl() -> Vec<Tunable> {
    hive_list_tunables()
}

pub fn tuning_snapshot_impl() -> Result<TuningSnapshot, String> {
    snapshot().map_err(|e| format!("采集系统 TCP 参数快照失败: {e}"))
}

pub fn tuning_profiles_impl() -> Vec<TuningProfile> {
    profiles()
}

pub fn apply_profile_impl(profile: &TuningProfile) -> Result<ApplyReport, String> {
    hive_apply_profile(profile).map_err(|e| format!("应用调优方案失败: {e}"))
}

pub fn restore_snapshot_impl(snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
    hive_restore(snapshot).map_err(|e| format!("回滚快照失败: {e}"))
}

pub fn apply_profile_with_backend(
    backend: &dyn TunableBackend,
    profile: &TuningProfile,
) -> Result<ApplyReport, String> {
    apply_profile_with(backend, profile).map_err(|e| format!("应用调优方案失败: {e}"))
}

pub fn restore_with_backend(
    backend: &dyn TunableBackend,
    snapshot: &TuningSnapshot,
) -> Result<ApplyReport, String> {
    restore_with(backend, snapshot).map_err(|e| format!("回滚快照失败: {e}"))
}

pub fn save_snapshot_file_impl(
    snapshot: &TuningSnapshot,
    path: &Path,
) -> Result<SnapshotFileReport, String> {
    snapshot
        .save(path)
        .map_err(|e| format!("保存快照文件失败: {e}"))?;
    Ok(SnapshotFileReport {
        path: path.display().to_string(),
        platform: snapshot.platform.clone(),
        entries: snapshot.values.len(),
    })
}

pub fn load_snapshot_file_impl(path: &Path) -> Result<TuningSnapshot, String> {
    TuningSnapshot::load(path).map_err(|e| format!("读取快照文件失败: {e}"))
}

#[tauri::command]
pub fn list_tunables() -> Vec<Tunable> {
    list_tunables_impl()
}

#[tauri::command]
pub fn tuning_snapshot() -> Result<TuningSnapshot, String> {
    tuning_snapshot_impl()
}

#[tauri::command]
pub fn tuning_profiles() -> Vec<TuningProfile> {
    tuning_profiles_impl()
}

#[tauri::command]
pub fn apply_profile(profile: TuningProfile) -> Result<ApplyReport, String> {
    apply_profile_impl(&profile)
}

#[tauri::command]
pub fn restore_snapshot(snapshot: TuningSnapshot) -> Result<ApplyReport, String> {
    restore_snapshot_impl(&snapshot)
}

#[tauri::command]
pub fn save_snapshot_file(
    snapshot: TuningSnapshot,
    path: String,
) -> Result<SnapshotFileReport, String> {
    save_snapshot_file_impl(&snapshot, Path::new(&path))
}

#[tauri::command]
pub fn load_snapshot_file(path: String) -> Result<TuningSnapshot, String> {
    load_snapshot_file_impl(Path::new(&path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    use hive::platform::{ApplyStatus, TunableSpec, ValueKind};

    static MOCK_SPECS: &[TunableSpec] = &[
        TunableSpec {
            key: "mock.int",
            description: "整数项",
            kind: ValueKind::Integer,
            requires_root: true,
        },
        TunableSpec {
            key: "mock.choice",
            description: "枚举项",
            kind: ValueKind::Choice,
            requires_root: false,
        },
    ];

    struct MockBackend {
        values: Mutex<BTreeMap<String, String>>,
    }

    impl MockBackend {
        fn new() -> Self {
            let mut values = BTreeMap::new();
            values.insert("mock.int".into(), "10".into());
            values.insert("mock.choice".into(), "cubic".into());
            Self {
                values: Mutex::new(values),
            }
        }

        fn get(&self, key: &str) -> Option<String> {
            self.values.lock().unwrap().get(key).cloned()
        }
    }

    impl TunableBackend for MockBackend {
        fn platform(&self) -> &'static str {
            "mock"
        }

        fn specs(&self) -> Vec<TunableSpec> {
            MOCK_SPECS.to_vec()
        }

        fn read(&self, key: &str) -> Result<Option<String>, hive::Error> {
            Ok(self.get(key))
        }

        fn write(&self, key: &str, value: &str) -> Result<(), hive::Error> {
            self.values
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
    }

    #[test]
    fn native_read_only_commands_are_safe() {
        let tunables = list_tunables_impl();
        let profiles = tuning_profiles_impl();
        if hive::platform::platform_supported() {
            assert!(!tunables.is_empty());
            assert!(tunables.iter().any(|t| t.supported));
            assert_eq!(profiles.len(), 2);
            assert!(!profiles[0].settings.is_empty());
            let snap = tuning_snapshot_impl().unwrap();
            assert_eq!(snap.platform, hive::platform::platform_name());
            assert!(!snap.values.is_empty());
            assert!(serde_json::to_value(&snap).is_ok());
        } else {
            assert!(tunables.is_empty());
            assert!(profiles.is_empty());
        }
    }

    #[test]
    fn native_apply_and_restore_with_empty_work_do_not_write() {
        let empty_profile = TuningProfile::custom("noop", "空方案", Vec::<(String, String)>::new());
        let applied = apply_profile_impl(&empty_profile).unwrap();
        assert!(applied.outcomes.is_empty());
        assert!(applied.snapshot.is_some());
        assert_eq!(applied.platform, hive::platform::platform_name());

        let empty_snapshot = TuningSnapshot {
            platform: hive::platform::platform_name().to_string(),
            captured_at_unix: 0,
            values: BTreeMap::new(),
        };
        let restored = restore_snapshot_impl(&empty_snapshot).unwrap();
        assert!(restored.outcomes.is_empty());
        assert_eq!(restored.platform, hive::platform::platform_name());
    }

    #[test]
    fn mock_backend_apply_and_restore_roundtrip() {
        let backend = MockBackend::new();
        let profile = TuningProfile::custom(
            "test",
            "测试方案",
            [
                ("mock.int", "20"),
                ("mock.choice", "cubic"),
                ("mock.unknown", "1"),
            ],
        );
        let report = apply_profile_with_backend(&backend, &profile).unwrap();
        assert_eq!(report.platform, "mock");
        assert_eq!(report.applied(), 1);
        assert_eq!(report.unchanged(), 1);
        assert_eq!(report.unsupported(), 1);
        assert_eq!(report.failed(), 0);
        assert!(report.is_success());
        assert_eq!(backend.get("mock.int").as_deref(), Some("20"));

        let snap = report.snapshot.clone().unwrap();
        assert_eq!(snap.values["mock.int"], "10");
        let restored = restore_with_backend(&backend, &snap).unwrap();
        assert_eq!(restored.applied(), 1);
        assert_eq!(restored.unchanged(), 1);
        assert_eq!(backend.get("mock.int").as_deref(), Some("10"));
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn invalid_value_fails_without_writing() {
        let backend = MockBackend::new();
        let profile = TuningProfile::custom("bad", "", [("mock.int", "not-int")]);
        let report = apply_profile_with_backend(&backend, &profile).unwrap();
        assert_eq!(report.failed(), 1);
        assert_eq!(backend.get("mock.int").as_deref(), Some("10"));
        let status = &report.outcomes[0].status;
        assert!(matches!(status, ApplyStatus::Failed(_)));
    }

    #[test]
    fn snapshot_file_save_and_load_roundtrip() {
        let backend = MockBackend::new();
        let snap = hive::platform::snapshot_with(&backend).unwrap();
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "string-bag-core-tuning-{}-{unique}",
            std::process::id()
        ));
        let path = dir.join("nested").join("snapshot.json");
        let saved = save_snapshot_file_impl(&snap, &path).unwrap();
        assert_eq!(saved.platform, "mock");
        assert_eq!(saved.entries, 2);
        assert_eq!(saved.path, path.display().to_string());

        let loaded = load_snapshot_file_impl(&path).unwrap();
        assert_eq!(loaded, snap);
        assert!(serde_json::to_value(&saved).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn loading_missing_snapshot_file_returns_error() {
        let path = std::env::temp_dir().join("string-bag-core-missing-snapshot.json");
        let _ = std::fs::remove_file(&path);
        assert!(load_snapshot_file_impl(&path).is_err());
    }
}
