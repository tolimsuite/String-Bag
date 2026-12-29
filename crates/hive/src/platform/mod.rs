use std::collections::BTreeMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "windows", test))]
mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Integer,

    IntegerList(usize),

    Choice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TunableSpec {
    pub key: &'static str,

    pub description: &'static str,

    pub kind: ValueKind,

    pub requires_root: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tunable {
    pub key: String,
    pub value: Option<String>,
    pub description: String,
    pub kind: String,
    pub requires_root: bool,
    pub supported: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TuningSnapshot {
    pub platform: String,
    pub captured_at_unix: u64,
    pub values: BTreeMap<String, String>,
}

impl TuningSnapshot {
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self).map_err(|e| Error::Other(format!("序列化快照失败: {e}")))
    }

    pub fn from_json(json: &str) -> Result<Self> {
        serde_json::from_str(json).map_err(|e| Error::InvalidInput(format!("解析快照失败: {e}")))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.to_json()?)?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        Self::from_json(&json)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunableSetting {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TuningProfile {
    pub name: String,
    pub description: String,
    pub settings: Vec<TunableSetting>,
}

impl TuningProfile {
    pub fn custom(
        name: impl Into<String>,
        description: impl Into<String>,
        settings: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            settings: settings
                .into_iter()
                .map(|(key, value)| TunableSetting {
                    key: key.into(),
                    value: value.into(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApplyStatus {
    Applied,

    Unchanged,

    Unsupported,

    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyOutcome {
    pub key: String,
    pub previous: Option<String>,
    pub requested: String,
    pub status: ApplyStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyReport {
    pub platform: String,
    pub outcomes: Vec<ApplyOutcome>,

    pub snapshot: Option<TuningSnapshot>,
}

impl ApplyReport {
    pub fn applied(&self) -> usize {
        self.count(|s| matches!(s, ApplyStatus::Applied))
    }

    pub fn unchanged(&self) -> usize {
        self.count(|s| matches!(s, ApplyStatus::Unchanged))
    }

    pub fn unsupported(&self) -> usize {
        self.count(|s| matches!(s, ApplyStatus::Unsupported))
    }

    pub fn failed(&self) -> usize {
        self.count(|s| matches!(s, ApplyStatus::Failed(_)))
    }

    pub fn count(&self, predicate: impl Fn(&ApplyStatus) -> bool) -> usize {
        self.outcomes
            .iter()
            .filter(|o| predicate(&o.status))
            .count()
    }

    pub fn is_success(&self) -> bool {
        self.failed() == 0
    }
}

pub trait TunableBackend: Send + Sync {
    fn platform(&self) -> &'static str;
    fn specs(&self) -> Vec<TunableSpec>;
    fn read(&self, key: &str) -> Result<Option<String>>;
    fn write(&self, key: &str, value: &str) -> Result<()>;
}

pub fn platform_name() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        "unsupported"
    }
}

pub fn platform_supported() -> bool {
    cfg!(any(
        target_os = "macos",
        target_os = "linux",
        target_os = "windows"
    ))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
struct UnsupportedBackend;

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
impl TunableBackend for UnsupportedBackend {
    fn platform(&self) -> &'static str {
        platform_name()
    }

    fn specs(&self) -> Vec<TunableSpec> {
        Vec::new()
    }

    fn read(&self, _key: &str) -> Result<Option<String>> {
        Ok(None)
    }

    fn write(&self, key: &str, _value: &str) -> Result<()> {
        Err(Error::Unsupported(format!(
            "当前平台不支持系统 TCP 参数调优（{key}）"
        )))
    }
}

pub fn native_backend() -> Box<dyn TunableBackend> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacosBackend)
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxBackend)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsBackend::new())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Box::new(UnsupportedBackend)
    }
}

fn kind_label(kind: ValueKind) -> String {
    match kind {
        ValueKind::Integer => "integer".into(),
        ValueKind::IntegerList(n) => format!("integer-list({n})"),
        ValueKind::Choice => "choice".into(),
    }
}

pub fn list_tunables() -> Vec<Tunable> {
    list_tunables_with(native_backend().as_ref())
}

pub fn list_tunables_with(backend: &dyn TunableBackend) -> Vec<Tunable> {
    backend
        .specs()
        .into_iter()
        .map(|spec| {
            let value = backend.read(spec.key).ok().flatten();
            Tunable {
                key: spec.key.to_string(),
                value: value.clone(),
                description: spec.description.to_string(),
                kind: kind_label(spec.kind),
                requires_root: spec.requires_root,
                supported: value.is_some(),
            }
        })
        .collect()
}

pub fn snapshot() -> Result<TuningSnapshot> {
    snapshot_with(native_backend().as_ref())
}

pub fn snapshot_with(backend: &dyn TunableBackend) -> Result<TuningSnapshot> {
    let mut values = BTreeMap::new();
    for spec in backend.specs() {
        if let Some(value) = backend.read(spec.key)? {
            values.insert(spec.key.to_string(), value);
        }
    }
    Ok(TuningSnapshot {
        platform: backend.platform().to_string(),
        captured_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        values,
    })
}

fn profile(name: &str, description: &str, settings: &[(&str, &str)]) -> TuningProfile {
    TuningProfile::custom(name, description, settings.iter().copied())
}

pub fn profiles() -> Vec<TuningProfile> {
    #[cfg(target_os = "macos")]
    {
        vec![
            profile(
                "throughput",
                "提升大流量吞吐：增大 TCP 收发缓冲与自动调节上限，开启 TSO 与 TCP Fast Open",
                macos::THROUGHPUT,
            ),
            profile(
                "low_latency",
                "降低交互延迟：关闭延迟确认（delayed ACK），缩短 keepalive 探测周期",
                macos::LOW_LATENCY,
            ),
        ]
    }
    #[cfg(target_os = "linux")]
    {
        vec![
            profile(
                "throughput",
                "提升大流量吞吐：增大 TCP 缓冲与自动调节上限，启用 BBR、MTU 探测与 TCP Fast Open",
                linux::THROUGHPUT,
            ),
            profile(
                "low_latency",
                "降低交互延迟：开启 TCP Fast Open、MTU 探测，关闭空闲后慢启动",
                linux::LOW_LATENCY,
            ),
        ]
    }
    #[cfg(target_os = "windows")]
    {
        vec![
            profile(
                "throughput",
                "提升大流量吞吐：开启接收窗口自动调优与时间戳，使用 Cubic 拥塞控制",
                windows::THROUGHPUT,
            ),
            profile(
                "low_latency",
                "改善延迟稳定性：开启时间戳与 ECN，保持接收窗口自动调优",
                windows::LOW_LATENCY,
            ),
        ]
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Vec::new()
    }
}

fn validate_value(kind: ValueKind, value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value {
        return Err(Error::InvalidInput("参数值不能为空或带首尾空白".into()));
    }
    match kind {
        ValueKind::Integer => value
            .parse::<i64>()
            .map(|_| ())
            .map_err(|_| Error::InvalidInput(format!("期望整数，得到 `{value}`"))),
        ValueKind::IntegerList(n) => {
            let parts: Vec<&str> = value.split_whitespace().collect();
            if parts.len() != n {
                return Err(Error::InvalidInput(format!(
                    "期望 {n} 个整数，得到 {} 个",
                    parts.len()
                )));
            }
            for part in parts {
                part.parse::<i64>()
                    .map_err(|_| Error::InvalidInput(format!("期望整数，得到 `{part}`")))?;
            }
            Ok(())
        }
        ValueKind::Choice => {
            let ok = value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            if ok {
                Ok(())
            } else {
                Err(Error::InvalidInput(format!(
                    "期望字母/数字/下划线/连字符，得到 `{value}`"
                )))
            }
        }
    }
}

fn apply_one(
    backend: &dyn TunableBackend,
    specs: &[TunableSpec],
    key: &str,
    value: &str,
) -> ApplyOutcome {
    let Some(spec) = specs.iter().find(|s| s.key == key) else {
        return ApplyOutcome {
            key: key.to_string(),
            previous: None,
            requested: value.to_string(),
            status: ApplyStatus::Unsupported,
        };
    };

    let previous = match backend.read(spec.key) {
        Ok(Some(v)) => v,
        Ok(None) => {
            return ApplyOutcome {
                key: key.to_string(),
                previous: None,
                requested: value.to_string(),
                status: ApplyStatus::Unsupported,
            };
        }
        Err(e) => {
            return ApplyOutcome {
                key: key.to_string(),
                previous: None,
                requested: value.to_string(),
                status: ApplyStatus::Failed(e.to_string()),
            };
        }
    };

    if let Err(e) = validate_value(spec.kind, value) {
        return ApplyOutcome {
            key: key.to_string(),
            previous: Some(previous),
            requested: value.to_string(),
            status: ApplyStatus::Failed(e.to_string()),
        };
    }

    if previous == value {
        return ApplyOutcome {
            key: key.to_string(),
            previous: Some(previous),
            requested: value.to_string(),
            status: ApplyStatus::Unchanged,
        };
    }

    match backend.write(spec.key, value) {
        Ok(()) => ApplyOutcome {
            key: key.to_string(),
            previous: Some(previous),
            requested: value.to_string(),
            status: ApplyStatus::Applied,
        },
        Err(e) => ApplyOutcome {
            key: key.to_string(),
            previous: Some(previous),
            requested: value.to_string(),
            status: ApplyStatus::Failed(e.to_string()),
        },
    }
}

pub fn apply_profile_with(
    backend: &dyn TunableBackend,
    profile: &TuningProfile,
) -> Result<ApplyReport> {
    let before = snapshot_with(backend)?;
    let specs = backend.specs();
    let outcomes = profile
        .settings
        .iter()
        .map(|s| apply_one(backend, &specs, &s.key, &s.value))
        .collect();
    Ok(ApplyReport {
        platform: backend.platform().to_string(),
        outcomes,
        snapshot: Some(before),
    })
}

pub fn apply_profile(profile: &TuningProfile) -> Result<ApplyReport> {
    apply_profile_with(native_backend().as_ref(), profile)
}

pub fn restore_with(
    backend: &dyn TunableBackend,
    snapshot: &TuningSnapshot,
) -> Result<ApplyReport> {
    if snapshot.platform != backend.platform() {
        return Err(Error::InvalidConfig(format!(
            "快照平台 `{}` 与当前平台 `{}` 不匹配",
            snapshot.platform,
            backend.platform()
        )));
    }
    let specs = backend.specs();
    let outcomes = snapshot
        .values
        .iter()
        .map(|(key, value)| apply_one(backend, &specs, key, value))
        .collect();
    Ok(ApplyReport {
        platform: backend.platform().to_string(),
        outcomes,
        snapshot: None,
    })
}

pub fn restore(snapshot: &TuningSnapshot) -> Result<ApplyReport> {
    restore_with(native_backend().as_ref(), snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static MOCK_SPECS: &[TunableSpec] = &[
        TunableSpec {
            key: "mock.int",
            description: "整数项",
            kind: ValueKind::Integer,
            requires_root: true,
        },
        TunableSpec {
            key: "mock.list",
            description: "整数列表",
            kind: ValueKind::IntegerList(3),
            requires_root: true,
        },
        TunableSpec {
            key: "mock.choice",
            description: "枚举标识符",
            kind: ValueKind::Choice,
            requires_root: false,
        },
        TunableSpec {
            key: "mock.readonly",
            description: "不可写项",
            kind: ValueKind::Integer,
            requires_root: false,
        },
    ];

    struct MockBackend {
        values: Mutex<BTreeMap<String, String>>,
        fail_keys: Vec<String>,
    }

    impl MockBackend {
        fn new() -> Self {
            let mut values = BTreeMap::new();
            values.insert("mock.int".into(), "10".into());
            values.insert("mock.list".into(), "1 2 3".into());
            values.insert("mock.choice".into(), "cubic".into());
            values.insert("mock.readonly".into(), "7".into());
            Self {
                values: Mutex::new(values),
                fail_keys: vec!["mock.readonly".into()],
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

        fn read(&self, key: &str) -> Result<Option<String>> {
            Ok(self.get(key))
        }

        fn write(&self, key: &str, value: &str) -> Result<()> {
            if self.fail_keys.iter().any(|k| k == key) {
                return Err(Error::Permission(format!("{key} 需要管理员权限")));
            }
            self.values
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
    }

    #[test]
    fn validate_value_kinds() {
        assert!(validate_value(ValueKind::Integer, "123").is_ok());
        assert!(validate_value(ValueKind::Integer, "-1").is_ok());
        assert!(validate_value(ValueKind::Integer, "12a").is_err());
        assert!(validate_value(ValueKind::Integer, " 12").is_err());
        assert!(validate_value(ValueKind::IntegerList(3), "1 2 3").is_ok());
        assert!(validate_value(ValueKind::IntegerList(3), "1 2").is_err());
        assert!(validate_value(ValueKind::IntegerList(3), "1 x 3").is_err());
        assert!(validate_value(ValueKind::Choice, "bbr").is_ok());
        assert!(validate_value(ValueKind::Choice, "reno2").is_ok());
        assert!(validate_value(ValueKind::Choice, "a b").is_err());
        assert!(validate_value(ValueKind::Choice, "").is_err());
    }

    #[test]
    fn list_tunables_reports_values_and_support() {
        let backend = MockBackend::new();
        let list = list_tunables_with(&backend);
        assert_eq!(list.len(), 4);
        let int_item = list.iter().find(|t| t.key == "mock.int").unwrap();
        assert_eq!(int_item.value.as_deref(), Some("10"));
        assert!(int_item.supported);
        assert!(int_item.requires_root);
        assert_eq!(int_item.kind, "integer");
        let list_item = list.iter().find(|t| t.key == "mock.list").unwrap();
        assert_eq!(list_item.kind, "integer-list(3)");
    }

    #[test]
    fn apply_profile_snapshots_and_reports_each_item() {
        let backend = MockBackend::new();
        let profile = TuningProfile::custom(
            "test",
            "测试方案",
            [
                ("mock.int", "20"),
                ("mock.list", "4 5 6"),
                ("mock.choice", "cubic"),
                ("mock.readonly", "8"),
                ("mock.unknown", "1"),
                ("mock.int2", "x"),
            ],
        );
        let report = apply_profile_with(&backend, &profile).unwrap();
        assert_eq!(report.platform, "mock");
        assert_eq!(report.outcomes.len(), 6);
        assert_eq!(report.applied(), 2);
        assert_eq!(report.unchanged(), 1);
        assert_eq!(report.unsupported(), 2);
        assert_eq!(report.failed(), 1);
        assert!(!report.is_success());

        let by_key = |k: &str| report.outcomes.iter().find(|o| o.key == k).unwrap().clone();
        assert_eq!(by_key("mock.int").status, ApplyStatus::Applied);
        assert_eq!(by_key("mock.int").previous.as_deref(), Some("10"));
        assert_eq!(by_key("mock.list").status, ApplyStatus::Applied);
        assert_eq!(by_key("mock.choice").status, ApplyStatus::Unchanged);
        assert!(matches!(
            by_key("mock.readonly").status,
            ApplyStatus::Failed(_)
        ));
        assert_eq!(by_key("mock.unknown").status, ApplyStatus::Unsupported);

        let snap = report.snapshot.unwrap();
        assert_eq!(snap.platform, "mock");
        assert_eq!(snap.values["mock.int"], "10");
        assert_eq!(snap.values["mock.list"], "1 2 3");
        assert_eq!(snap.values["mock.readonly"], "7");

        assert_eq!(backend.get("mock.int").as_deref(), Some("20"));
        assert_eq!(backend.get("mock.list").as_deref(), Some("4 5 6"));
        assert_eq!(backend.get("mock.choice").as_deref(), Some("cubic"));
        assert_eq!(backend.get("mock.readonly").as_deref(), Some("7"));

        let restore_report = restore_with(&backend, &snap).unwrap();
        assert_eq!(restore_report.applied(), 2);
        assert_eq!(restore_report.unchanged(), 2);
        assert_eq!(restore_report.failed(), 0);
        assert!(restore_report.snapshot.is_none());
        assert_eq!(backend.get("mock.int").as_deref(), Some("10"));
        assert_eq!(backend.get("mock.list").as_deref(), Some("1 2 3"));
    }

    #[test]
    fn invalid_value_is_rejected_before_write() {
        let backend = MockBackend::new();
        let profile = TuningProfile::custom("bad", "", [("mock.int", "not-a-number")]);
        let report = apply_profile_with(&backend, &profile).unwrap();
        assert_eq!(report.failed(), 1);
        assert_eq!(backend.get("mock.int").as_deref(), Some("10"));
    }

    #[test]
    fn restore_checks_platform() {
        let backend = MockBackend::new();
        let snap = TuningSnapshot {
            platform: "other-os".into(),
            captured_at_unix: 0,
            values: BTreeMap::new(),
        };
        let err = restore_with(&backend, &snap).unwrap_err();
        assert!(matches!(err, Error::InvalidConfig(_)));
    }

    #[test]
    fn snapshot_json_roundtrip_and_file() {
        let backend = MockBackend::new();
        let snap = snapshot_with(&backend).unwrap();
        assert_eq!(snap.values.len(), 4);

        let json = snap.to_json().unwrap();
        let back = TuningSnapshot::from_json(&json).unwrap();
        assert_eq!(snap, back);

        let dir = std::env::temp_dir().join(format!(
            "hive-test-{}-{}",
            std::process::id(),
            snap.captured_at_unix
        ));
        let path = dir.join("nested").join("snapshot.json");
        snap.save(&path).unwrap();
        let loaded = TuningSnapshot::load(&path).unwrap();
        assert_eq!(snap, loaded);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn native_profile_smoke() {
        if platform_supported() {
            let tunables = list_tunables();
            assert!(!tunables.is_empty());
            assert!(tunables.iter().any(|t| t.supported));
            let snap = snapshot().unwrap();
            assert_eq!(snap.platform, platform_name());
            assert!(!snap.values.is_empty());
            let profiles = profiles();
            assert_eq!(profiles.len(), 2);
            assert!(!profiles[0].settings.is_empty());
        } else {
            assert!(profiles().is_empty());
            assert!(list_tunables().is_empty());
        }
    }
}
