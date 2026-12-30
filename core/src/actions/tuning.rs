use std::path::Path;
#[cfg(target_os = "macos")]
use std::process::Command;

use serde::{Deserialize, Serialize};

#[cfg(target_os = "macos")]
use hive::platform::{ApplyOutcome, ApplyStatus};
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

#[cfg(target_os = "macos")]
pub(crate) fn current_euid() -> u32 {
    unsafe { libc::geteuid() }
}

#[cfg(target_os = "macos")]
fn validate_sysctl_token(key: &str, value: &str) -> Result<(), String> {
    let key_ok = !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
    let value_ok = !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | ','));
    if key_ok && value_ok {
        Ok(())
    } else {
        Err(format!("非法的系统调优参数 `{key}={value}`"))
    }
}

#[cfg(target_os = "macos")]
fn validate_sysctl_integer(key: &str, value: &str) -> Result<(), String> {
    validate_sysctl_token(key, value)?;
    let parsed: i32 = value
        .parse()
        .map_err(|_| format!("参数 {key} 需要 32 位整数，得到 `{value}`"))?;
    if parsed.to_string() != value {
        return Err(format!("参数 {key} 的值 `{value}` 不是规范整数"));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn is_user_cancelled(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    message.contains("-128") || lower.contains("canceled") || lower.contains("cancelled")
}

#[cfg(target_os = "macos")]
mod mac_authorization {
    use std::ffi::{CString, c_char, c_void};
    use std::sync::{Mutex, OnceLock};

    type AuthorizationRef = *mut c_void;

    const K_AUTH_FLAG_DEFAULTS: u32 = 0;
    const ERR_AUTH_DENIED: i32 = -60005;
    const ERR_AUTH_CANCELED: i32 = -60006;
    const ERR_AUTH_INTERACTION_NOT_ALLOWED: i32 = -60007;
    const ERR_AUTH_TOOL_EXECUTE_FAILURE: i32 = -60031;

    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        fn AuthorizationCreate(
            rights: *const c_void,
            environment: *const c_void,
            flags: u32,
            authorization: *mut AuthorizationRef,
        ) -> i32;
        fn AuthorizationExecuteWithPrivileges(
            authorization: AuthorizationRef,
            path_to_tool: *const c_char,
            options: u32,
            arguments: *const *mut c_char,
            communications_pipe: *mut *mut c_void,
        ) -> i32;
    }

    static AUTH_REF: OnceLock<Mutex<Option<usize>>> = OnceLock::new();

    fn auth_slot() -> &'static Mutex<Option<usize>> {
        AUTH_REF.get_or_init(|| Mutex::new(None))
    }

    pub fn describe_status(status: i32) -> String {
        match status {
            ERR_AUTH_CANCELED | ERR_AUTH_DENIED => {
                "需要管理员授权才能应用网络加速参数（已取消授权）".to_string()
            }
            ERR_AUTH_INTERACTION_NOT_ALLOWED => "当前环境无法弹出管理员授权窗口".to_string(),
            ERR_AUTH_TOOL_EXECUTE_FAILURE => "无法以管理员权限执行 sysctl".to_string(),
            other => format!("管理员授权失败（错误码 {other}）"),
        }
    }

    pub fn is_cancelled(status: i32) -> bool {
        matches!(status, ERR_AUTH_CANCELED | ERR_AUTH_DENIED)
    }

    pub fn run_sysctl(arguments: &[String]) -> Result<(), (i32, String)> {
        let tool =
            CString::new("/usr/sbin/sysctl").map_err(|_| (-1, "非法的工具路径".to_string()))?;
        let c_arguments: Vec<CString> = arguments
            .iter()
            .map(|argument| {
                CString::new(argument.as_str()).map_err(|_| (-1, "非法的 sysctl 参数".to_string()))
            })
            .collect::<Result<_, _>>()?;
        let mut pointers: Vec<*mut c_char> = c_arguments
            .iter()
            .map(|argument| argument.as_ptr().cast_mut())
            .collect();
        pointers.push(std::ptr::null_mut());

        let slot = auth_slot();
        let mut guard = slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.is_none() {
            let mut authorization: AuthorizationRef = std::ptr::null_mut();
            let status = unsafe {
                AuthorizationCreate(
                    std::ptr::null(),
                    std::ptr::null(),
                    K_AUTH_FLAG_DEFAULTS,
                    &mut authorization,
                )
            };
            if status != 0 || authorization.is_null() {
                return Err((status, describe_status(status)));
            }
            *guard = Some(authorization as usize);
        }
        let authorization = guard.expect("authorization reference is cached") as AuthorizationRef;
        let status = unsafe {
            AuthorizationExecuteWithPrivileges(
                authorization,
                tool.as_ptr(),
                K_AUTH_FLAG_DEFAULTS,
                pointers.as_ptr(),
                std::ptr::null_mut(),
            )
        };
        if status == 0 {
            return Ok(());
        }
        Err((status, describe_status(status)))
    }
}

#[cfg(target_os = "macos")]
fn privileged_sysctl_write_via_osascript(arguments: &[String]) -> Result<(), String> {
    let shell_command = format!("/usr/sbin/sysctl {}", arguments.join(" "));
    let escaped = shell_command.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!("do shell script \"{escaped}\" with administrator privileges");
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|error| format!("无法发起管理员授权请求: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let message = if stderr.is_empty() { stdout } else { stderr };
    if is_user_cancelled(&message) {
        return Err("需要管理员授权才能应用网络加速参数（已取消授权）".to_string());
    }
    Err(format!("应用系统调优参数失败: {message}"))
}

#[cfg(target_os = "macos")]
fn privileged_sysctl_write(pairs: &[(String, String)]) -> Result<(), String> {
    if pairs.is_empty() {
        return Ok(());
    }
    let mut arguments = Vec::with_capacity(pairs.len() * 2 + 1);
    arguments.push("-w".to_string());
    for (key, value) in pairs {
        validate_sysctl_integer(key, value)?;
        arguments.push(format!("{key}={value}"));
    }
    match mac_authorization::run_sysctl(&arguments) {
        Ok(()) => Ok(()),
        Err((status, message))
            if !mac_authorization::is_cancelled(status) && !message.is_empty() =>
        {
            privileged_sysctl_write_via_osascript(&arguments)
        }
        Err((_, message)) => Err(message),
    }
}

#[cfg(target_os = "macos")]
fn verify_sysctl_values_once(pairs: &[(String, String)]) -> Result<(), String> {
    let after = snapshot().map_err(|error| format!("校验系统参数失败: {error}"))?;
    for (key, expected) in pairs {
        match after.values.get(key) {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                return Err(format!("参数 {key} 写入后为 {actual}，期望 {expected}"));
            }
            None => return Err(format!("参数 {key} 写入后不可读取")),
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn verify_sysctl_values(pairs: &[(String, String)]) -> Result<(), String> {
    let mut last_error = String::new();
    for attempt in 0..10 {
        match verify_sysctl_values_once(pairs) {
            Ok(()) => return Ok(()),
            Err(error) => last_error = error,
        }
        if attempt < 9 {
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
    }
    Err(last_error)
}

#[cfg(target_os = "macos")]
fn apply_profile_macos_privileged(profile: &TuningProfile) -> Result<ApplyReport, String> {
    let before = snapshot().map_err(|error| format!("采集系统调优快照失败: {error}"))?;
    let mut writes: Vec<(String, String)> = Vec::new();
    for setting in &profile.settings {
        if let Some(previous) = before.values.get(&setting.key)
            && previous != &setting.value
        {
            writes.push((setting.key.clone(), setting.value.clone()));
        }
    }
    if !writes.is_empty() {
        privileged_sysctl_write(&writes)?;
        verify_sysctl_values(&writes)?;
    }
    let outcomes = profile
        .settings
        .iter()
        .map(|setting| match before.values.get(&setting.key) {
            None => ApplyOutcome {
                key: setting.key.clone(),
                previous: None,
                requested: setting.value.clone(),
                status: ApplyStatus::Unsupported,
            },
            Some(previous) if previous == &setting.value => ApplyOutcome {
                key: setting.key.clone(),
                previous: Some(previous.clone()),
                requested: setting.value.clone(),
                status: ApplyStatus::Unchanged,
            },
            Some(previous) => ApplyOutcome {
                key: setting.key.clone(),
                previous: Some(previous.clone()),
                requested: setting.value.clone(),
                status: ApplyStatus::Applied,
            },
        })
        .collect();
    Ok(ApplyReport {
        platform: "macos".to_string(),
        outcomes,
        snapshot: Some(before),
    })
}

#[cfg(target_os = "macos")]
fn restore_snapshot_macos_privileged(snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
    let current =
        hive::platform::snapshot().map_err(|error| format!("读取当前系统参数失败: {error}"))?;
    let writes: Vec<(String, String)> = snapshot
        .values
        .iter()
        .filter(|(key, value)| {
            current
                .values
                .get(*key)
                .is_some_and(|actual| actual != *value)
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    if !writes.is_empty() {
        privileged_sysctl_write(&writes)?;
        verify_sysctl_values(&writes)?;
    }
    Ok(ApplyReport {
        platform: "macos".to_string(),
        outcomes: Vec::new(),
        snapshot: None,
    })
}

pub fn apply_profile_impl(profile: &TuningProfile) -> Result<ApplyReport, String> {
    #[cfg(target_os = "macos")]
    if current_euid() != 0 {
        return apply_profile_macos_privileged(profile);
    }
    hive_apply_profile(profile).map_err(|e| format!("应用调优方案失败: {e}"))
}

pub fn restore_snapshot_impl(snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
    #[cfg(target_os = "macos")]
    if current_euid() != 0 {
        return restore_snapshot_macos_privileged(snapshot);
    }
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

    #[cfg(target_os = "macos")]
    #[test]
    fn authorization_status_messages_are_mapped() {
        assert!(mac_authorization::describe_status(-60006).contains("已取消授权"));
        assert!(mac_authorization::describe_status(-60005).contains("已取消授权"));
        assert!(mac_authorization::describe_status(-60007).contains("无法弹出"));
        assert!(mac_authorization::describe_status(-60031).contains("sysctl"));
        assert!(mac_authorization::describe_status(-60099).contains("-60099"));
        assert!(mac_authorization::is_cancelled(-60006));
        assert!(!mac_authorization::is_cancelled(-60007));
        assert!(!mac_authorization::is_cancelled(-60031));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn sysctl_token_validation_rejects_shell_metacharacters() {
        assert!(validate_sysctl_token("net.inet.tcp.sendspace", "1048576").is_ok());
        assert!(validate_sysctl_token("net.inet.tcp.mode", "a-b_c,1").is_ok());
        assert!(validate_sysctl_token("net.inet.tcp.sendspace", "1; rm -rf /").is_err());
        assert!(validate_sysctl_token("bad key", "1").is_err());
        assert!(validate_sysctl_token("", "1").is_err());
        assert!(validate_sysctl_token("net.inet.tcp.sendspace", "").is_err());
        assert!(validate_sysctl_integer("net.inet.tcp.sendspace", "1048576").is_ok());
        assert!(validate_sysctl_integer("net.inet.tcp.sendspace", "abc").is_err());
        assert!(validate_sysctl_integer("net.inet.tcp.sendspace", "01048576").is_err());
        assert!(is_user_cancelled("execution error: User canceled. (-128)"));
        assert!(!is_user_cancelled("sysctl: unknown oid"));
    }
}
