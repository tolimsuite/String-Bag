use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
use std::process::Command;

use serde_json::Value;

use super::{TunableBackend, TunableSpec, ValueKind};
use crate::error::{Error, Result};

pub(super) const THROUGHPUT: &[(&str, &str)] = &[
    ("windows.tcp.autotuning", "Normal"),
    ("windows.tcp.congestion", "Cubic"),
    ("windows.tcp.timestamps", "Enabled"),
];

pub(super) const LOW_LATENCY: &[(&str, &str)] = &[
    ("windows.tcp.autotuning", "Normal"),
    ("windows.tcp.timestamps", "Enabled"),
    ("windows.tcp.ecn", "Enabled"),
];

#[derive(Debug, Clone, Copy)]
pub(super) struct PropertySpec {
    pub key: &'static str,
    pub property: &'static str,
    pub description: &'static str,
    pub kind: ValueKind,
}

pub(super) const PROPERTIES: &[PropertySpec] = &[
    PropertySpec {
        key: "windows.tcp.autotuning",
        property: "AutoTuningLevelLocal",
        description: "接收窗口自动调优级别（Disabled/Restricted/HighlyRestricted/Normal/Experimental）",
        kind: ValueKind::Choice,
    },
    PropertySpec {
        key: "windows.tcp.congestion",
        property: "CongestionProvider",
        description: "TCP 拥塞控制算法（取决于系统支持的提供者，如 Cubic/CTCP/DCTCP）",
        kind: ValueKind::Choice,
    },
    PropertySpec {
        key: "windows.tcp.ecn",
        property: "EcnCapability",
        description: "显式拥塞通知 ECN（Enabled/Disabled）",
        kind: ValueKind::Choice,
    },
    PropertySpec {
        key: "windows.tcp.timestamps",
        property: "Timestamps",
        description: "TCP 时间戳选项（Enabled/Disabled）",
        kind: ValueKind::Choice,
    },
    PropertySpec {
        key: "windows.tcp.scaling_heuristics",
        property: "ScalingHeuristics",
        description: "窗口缩放启发式（Enabled/Disabled）",
        kind: ValueKind::Choice,
    },
    PropertySpec {
        key: "windows.tcp.initial_rto",
        property: "InitialRto",
        description: "初始重传超时（毫秒，300~20000）",
        kind: ValueKind::Integer,
    },
    PropertySpec {
        key: "windows.tcp.min_rto",
        property: "MinRto",
        description: "最小重传超时（毫秒，20~300）",
        kind: ValueKind::Integer,
    },
    PropertySpec {
        key: "windows.tcp.max_syn_retransmissions",
        property: "MaxSynRetransmissions",
        description: "SYN 最大重传次数（0~255）",
        kind: ValueKind::Integer,
    },
    PropertySpec {
        key: "windows.tcp.non_sack_rtt_resiliency",
        property: "NonSackRttResiliency",
        description: "无 SACK 时的 RTT 弹性选项（Enabled/Disabled）",
        kind: ValueKind::Choice,
    },
];

pub trait CommandRunner: Send + Sync {
    fn run(&self, script: &str) -> Result<String>;
}

#[cfg(target_os = "windows")]
#[allow(dead_code)]
struct PowerShellRunner;

#[cfg(target_os = "windows")]
impl CommandRunner for PowerShellRunner {
    fn run(&self, script: &str) -> Result<String> {
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ])
            .output()
            .map_err(|e| Error::Platform(format!("无法启动 PowerShell: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let message = if stderr.is_empty() { stdout } else { stderr };
            return Err(classify_powershell_error(&message));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
struct PowerShellRunner;

#[cfg(not(target_os = "windows"))]
impl CommandRunner for PowerShellRunner {
    fn run(&self, _script: &str) -> Result<String> {
        Err(Error::Unsupported(
            "当前系统不是 Windows，无法调用 PowerShell 的 NetTCPSetting".into(),
        ))
    }
}

pub(super) fn classify_powershell_error(message: &str) -> Error {
    let lower = message.to_ascii_lowercase();
    let permission_markers = [
        "access is denied",
        "permissiondenied",
        "requires elevation",
        "elevated",
        "administrator",
        "拒绝访问",
        "权限不足",
        "需要管理员",
        "管理员权限",
    ];
    if permission_markers.iter().any(|m| lower.contains(m)) {
        Error::Permission(format!(
            "修改 Windows TCP 参数需要管理员权限（请以管理员身份运行）: {}",
            message.trim()
        ))
    } else {
        Error::Platform(format!("PowerShell 执行失败: {}", message.trim()))
    }
}

fn property_of(key: &str) -> Option<&'static PropertySpec> {
    PROPERTIES.iter().find(|p| p.key == key)
}

pub(super) fn build_get_script() -> String {
    let mut object = String::new();
    for prop in PROPERTIES {
        object.push_str(&format!(
            "{} = [string]$s.{}; ",
            prop.property, prop.property
        ));
    }
    format!(
        "$ErrorActionPreference = 'Stop'; $s = Get-NetTCPSetting -SettingName Internet -ErrorAction Stop; [pscustomobject]@{{ {object}}} | ConvertTo-Json -Compress"
    )
}

pub(super) fn build_set_script(prop: &PropertySpec, value: &str) -> String {
    let literal = match prop.kind {
        ValueKind::Integer => value.to_string(),
        ValueKind::IntegerList(_) | ValueKind::Choice => {
            format!("'{}'", value.replace('\'', "''"))
        }
    };
    format!(
        "$ErrorActionPreference = 'Stop'; Set-NetTCPSetting -SettingName Internet -{} {} -ErrorAction Stop | Out-Null",
        prop.property, literal
    )
}

pub(super) fn parse_get_output(json: &str) -> Result<BTreeMap<String, String>> {
    let trimmed = json.trim();
    if trimmed.is_empty() {
        return Err(Error::Protocol("PowerShell 未返回任何内容".into()));
    }
    let value: Value = serde_json::from_str(trimmed)
        .map_err(|e| Error::Protocol(format!("解析 NetTCPSetting 输出失败: {e}")))?;
    let Some(object) = value.as_object() else {
        return Err(Error::Protocol("NetTCPSetting 输出不是 JSON 对象".into()));
    };
    let mut out = BTreeMap::new();
    for prop in PROPERTIES {
        if let Some(raw) = object.get(prop.property) {
            let text = match raw {
                Value::String(s) => s.trim().to_string(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => continue,
            };
            if !text.is_empty() {
                out.insert(prop.key.to_string(), text);
            }
        }
    }
    Ok(out)
}

pub struct WindowsBackend {
    runner: Arc<dyn CommandRunner>,
    cache: Mutex<Option<BTreeMap<String, String>>>,
}

impl WindowsBackend {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {
            runner: Arc::new(PowerShellRunner),
            cache: Mutex::new(None),
        }
    }

    #[cfg(test)]
    pub(super) fn with_runner(runner: Arc<dyn CommandRunner>) -> Self {
        Self {
            runner,
            cache: Mutex::new(None),
        }
    }

    fn load_all(&self) -> Result<BTreeMap<String, String>> {
        {
            let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(values) = cache.as_ref() {
                return Ok(values.clone());
            }
        }
        let stdout = self.runner.run(&build_get_script())?;
        let values = parse_get_output(&stdout)?;
        *self.cache.lock().unwrap_or_else(|e| e.into_inner()) = Some(values.clone());
        Ok(values)
    }
}

impl TunableBackend for WindowsBackend {
    fn platform(&self) -> &'static str {
        "windows"
    }

    fn specs(&self) -> Vec<TunableSpec> {
        PROPERTIES
            .iter()
            .map(|p| TunableSpec {
                key: p.key,
                description: p.description,
                kind: p.kind,
                requires_root: true,
            })
            .collect()
    }

    fn read(&self, key: &str) -> Result<Option<String>> {
        if property_of(key).is_none() {
            return Ok(None);
        }
        let values = self.load_all()?;
        Ok(values.get(key).cloned())
    }

    fn write(&self, key: &str, value: &str) -> Result<()> {
        let Some(prop) = property_of(key) else {
            return Err(Error::Unsupported(format!("未知参数: {key}")));
        };
        let script = build_set_script(prop, value);
        self.runner.run(&script)?;
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(values) = cache.as_mut() {
            values.insert(key.to_string(), value.to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{
        TuningProfile, apply_profile_with, list_tunables_with, restore_with, snapshot_with,
    };

    const SAMPLE_JSON: &str = r#"{"AutoTuningLevelLocal":"Normal","CongestionProvider":"CUBIC","EcnCapability":"Disabled","Timestamps":"Disabled","ScalingHeuristics":"Disabled","InitialRto":"3000","MinRto":"300","MaxSynRetransmissions":"2","NonSackRttResiliency":"Disabled"}"#;

    struct MockRunner {
        calls: Mutex<Vec<String>>,
        get_response: String,
        fail_set_with: Option<String>,
    }

    impl MockRunner {
        fn new(get_response: &str) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                get_response: get_response.to_string(),
                fail_set_with: None,
            }
        }

        fn failing_sets(get_response: &str, marker: &str) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                get_response: get_response.to_string(),
                fail_set_with: Some(marker.to_string()),
            }
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl CommandRunner for MockRunner {
        fn run(&self, script: &str) -> Result<String> {
            self.calls.lock().unwrap().push(script.to_string());
            if script.contains("Set-NetTCPSetting")
                && let Some(marker) = &self.fail_set_with
            {
                return Err(classify_powershell_error(marker));
            }
            if script.contains("Get-NetTCPSetting") {
                Ok(self.get_response.clone())
            } else {
                Ok(String::new())
            }
        }
    }

    fn backend_with(mock: Arc<MockRunner>) -> WindowsBackend {
        WindowsBackend::with_runner(mock)
    }

    #[test]
    fn get_script_requests_all_known_properties() {
        let script = build_get_script();
        assert!(script.contains("Get-NetTCPSetting -SettingName Internet"));
        assert!(script.contains("ConvertTo-Json -Compress"));
        for prop in PROPERTIES {
            assert!(script.contains(prop.property), "缺少属性 {}", prop.property);
        }
    }

    #[test]
    fn parses_get_output_and_lists_tunables() {
        assert!(parse_get_output("").is_err());
        assert!(parse_get_output("not json").is_err());
        assert!(parse_get_output("[1,2]").is_err());

        let parsed = parse_get_output(SAMPLE_JSON).unwrap();
        assert_eq!(parsed["windows.tcp.autotuning"], "Normal");
        assert_eq!(parsed["windows.tcp.congestion"], "CUBIC");
        assert_eq!(parsed["windows.tcp.initial_rto"], "3000");

        let mock = Arc::new(MockRunner::new(SAMPLE_JSON));
        let backend = backend_with(Arc::clone(&mock));
        let list = list_tunables_with(&backend);
        assert_eq!(list.len(), PROPERTIES.len());
        assert!(list.iter().all(|t| t.supported));
        assert_eq!(
            list.iter()
                .find(|t| t.key == "windows.tcp.congestion")
                .unwrap()
                .value
                .as_deref(),
            Some("CUBIC")
        );

        assert_eq!(
            backend.read("windows.tcp.autotuning").unwrap().as_deref(),
            Some("Normal")
        );
        assert_eq!(backend.read("windows.tcp.not_real").unwrap(), None);
        assert_eq!(mock.calls().len(), 1);
    }

    #[test]
    fn apply_writes_changed_values_and_updates_cache() {
        let mock = Arc::new(MockRunner::new(SAMPLE_JSON));
        let backend = backend_with(Arc::clone(&mock));
        let report = apply_profile_with(
            &backend,
            &TuningProfile::custom(
                "test",
                "",
                [
                    ("windows.tcp.autotuning", "Normal"),
                    ("windows.tcp.congestion", "Cubic"),
                    ("windows.tcp.initial_rto", "1000"),
                ],
            ),
        )
        .unwrap();
        assert_eq!(report.platform, "windows");
        assert_eq!(report.unchanged(), 1);
        assert_eq!(report.applied(), 2);
        assert_eq!(report.failed(), 0);
        assert!(report.is_success());

        let calls = mock.calls();

        assert_eq!(calls.len(), 3);
        assert!(calls[1].contains("-CongestionProvider 'Cubic'"));
        assert!(calls[2].contains("-InitialRto 1000"));

        assert_eq!(
            backend.read("windows.tcp.congestion").unwrap().as_deref(),
            Some("Cubic")
        );
        assert_eq!(mock.calls().len(), 3);

        let snap = report.snapshot.unwrap();
        assert_eq!(snap.values["windows.tcp.congestion"], "CUBIC");
        assert_eq!(snap.values["windows.tcp.initial_rto"], "3000");

        let restore = restore_with(&backend, &snap).unwrap();
        assert_eq!(restore.applied(), 2);
        assert_eq!(restore.unchanged(), 7);
        let calls = mock.calls();
        assert!(
            calls
                .iter()
                .any(|c| c.contains("-CongestionProvider 'CUBIC'"))
        );
        assert!(calls.iter().any(|c| c.contains("-InitialRto 3000")));
        assert_eq!(
            backend.read("windows.tcp.congestion").unwrap().as_deref(),
            Some("CUBIC")
        );
    }

    #[test]
    fn invalid_values_are_rejected_before_running_powershell() {
        let mock = Arc::new(MockRunner::new(SAMPLE_JSON));
        let backend = backend_with(Arc::clone(&mock));
        let report = apply_profile_with(
            &backend,
            &TuningProfile::custom("bad", "", [("windows.tcp.initial_rto", "abc")]),
        )
        .unwrap();
        assert_eq!(report.failed(), 1);

        assert!(
            mock.calls()
                .iter()
                .all(|c| !c.contains("Set-NetTCPSetting"))
        );
    }

    #[test]
    fn permission_errors_are_reported_per_key() {
        let mock = Arc::new(MockRunner::failing_sets(SAMPLE_JSON, "Access is denied."));
        let backend = backend_with(Arc::clone(&mock));
        let report = apply_profile_with(
            &backend,
            &TuningProfile::custom("test", "", [("windows.tcp.congestion", "Cubic")]),
        )
        .unwrap();
        assert_eq!(report.failed(), 1);
        assert!(!report.is_success());
        assert!(report.snapshot.is_some());
        let outcome = &report.outcomes[0];
        assert!(matches!(
            outcome.status,
            crate::platform::ApplyStatus::Failed(_)
        ));
        let message = format!("{:?}", outcome.status);
        assert!(message.contains("管理员权限"), "{message}");
    }

    #[test]
    fn error_classification_distinguishes_permission_and_platform() {
        assert!(matches!(
            classify_powershell_error("Access is denied."),
            Error::Permission(_)
        ));
        assert!(matches!(
            classify_powershell_error("拒绝访问。"),
            Error::Permission(_)
        ));
        assert!(matches!(
            classify_powershell_error("The term 'Get-NetTCPSetting' is not recognized"),
            Error::Platform(_)
        ));
    }

    #[test]
    fn cmdlet_failure_propagates_from_snapshot() {
        let mock = Arc::new(MockRunner::new(""));
        let backend = backend_with(Arc::clone(&mock));
        let err = snapshot_with(&backend).unwrap_err();
        assert!(matches!(err, Error::Protocol(_)));
        let mock = Arc::new(MockRunner::new("not-json"));
        let backend = backend_with(mock);
        assert!(matches!(
            snapshot_with(&backend).unwrap_err(),
            Error::Protocol(_)
        ));
    }

    #[test]
    fn profiles_reference_known_properties() {
        for (key, value) in THROUGHPUT.iter().chain(LOW_LATENCY.iter()) {
            let prop = property_of(key).unwrap_or_else(|| panic!("未声明的键: {key}"));
            assert!(!value.is_empty());
            assert!(PROPERTIES.iter().any(|p| p.key == prop.key));
        }

        for (key, value) in THROUGHPUT.iter().chain(LOW_LATENCY.iter()) {
            let prop = property_of(key).unwrap();
            crate::platform::validate_value(prop.kind, value).unwrap();
        }
    }
}
