use endpoint::{EndpointConfig, EndpointError, EndpointEvent, EndpointRuntime, EndpointStatus};
use tauri::State;

use crate::state::{AppState, DnsRecord, RequestRecord};

const DEFAULT_EVENTS_LIMIT: u32 = 50;
const MAX_EVENTS_LIMIT: u32 = 200;

pub fn endpoint_status_impl(endpoint: &EndpointRuntime) -> EndpointStatus {
    endpoint.status()
}

pub fn endpoint_config_impl(endpoint: &EndpointRuntime) -> EndpointConfig {
    endpoint.config()
}

pub fn endpoint_save_config_impl(
    endpoint: &EndpointRuntime,
    config: EndpointConfig,
) -> Result<EndpointStatus, String> {
    let saved = endpoint.update_config(config).map_err(map_error)?;
    if saved.enabled {
        if !endpoint.is_running() {
            endpoint.start().map_err(map_error)?;
        }
    } else if endpoint.is_running() {
        endpoint.stop().map_err(map_error)?;
    }
    Ok(endpoint.status())
}

pub fn endpoint_start_impl(endpoint: &EndpointRuntime) -> Result<EndpointStatus, String> {
    let mut config = endpoint.config();
    config.enabled = true;
    endpoint.update_config(config).map_err(map_error)?;
    endpoint.start().map_err(map_error)?;
    Ok(endpoint.status())
}

pub fn endpoint_stop_impl(endpoint: &EndpointRuntime) -> Result<EndpointStatus, String> {
    let mut config = endpoint.config();
    config.enabled = false;
    endpoint.update_config(config).map_err(map_error)?;
    endpoint.stop().map_err(map_error)?;
    Ok(endpoint.status())
}

pub fn endpoint_sync_now_impl(endpoint: &EndpointRuntime) -> EndpointStatus {
    endpoint.sync_now();
    endpoint.status()
}

pub fn endpoint_recent_events_impl(
    endpoint: &EndpointRuntime,
    limit: Option<u32>,
) -> Vec<EndpointEvent> {
    limit_events(endpoint.recent_events(), limit)
}

pub fn apply_autostart<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    enabled: bool,
) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;

    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|error| format!("更新开机自启失败: {error}"))
}

pub fn network_activity_from_request(record: &RequestRecord) -> endpoint::NetworkActivity {
    endpoint::NetworkActivity {
        occurred_at_ms: record.timestamp_ms,
        kind: endpoint::NetworkActivityKind::Request,
        method: Some(record.method.clone()),
        url: Some(record.url.clone()),
        domain: record.host.clone(),
        status: record.status,
        bytes_sent: record.bytes_sent,
        bytes_received: record.bytes_received,
        elapsed_ms: record.elapsed_ms,
        ok: record.error.is_none() && record.status.is_some_and(|status| status < 400),
        error: record.error.clone(),
    }
}

pub fn network_activity_from_dns(record: &DnsRecord) -> endpoint::NetworkActivity {
    endpoint::NetworkActivity {
        occurred_at_ms: record.timestamp_ms,
        kind: endpoint::NetworkActivityKind::Dns,
        method: None,
        url: None,
        domain: record.host.clone(),
        status: None,
        bytes_sent: 0,
        bytes_received: 0,
        elapsed_ms: record.elapsed_ms,
        ok: record.ok,
        error: record.error.clone(),
    }
}

fn limit_events(events: Vec<EndpointEvent>, limit: Option<u32>) -> Vec<EndpointEvent> {
    let limit = limit.unwrap_or(DEFAULT_EVENTS_LIMIT).min(MAX_EVENTS_LIMIT) as usize;
    events.into_iter().take(limit).collect()
}

fn map_error(error: EndpointError) -> String {
    error.to_string()
}

#[tauri::command]
pub fn endpoint_status(state: State<'_, AppState>) -> EndpointStatus {
    endpoint_status_impl(state.endpoint())
}

#[tauri::command]
pub fn endpoint_config(state: State<'_, AppState>) -> EndpointConfig {
    endpoint_config_impl(state.endpoint())
}

#[tauri::command]
pub fn endpoint_save_config(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    config: EndpointConfig,
) -> Result<EndpointStatus, String> {
    let status = endpoint_save_config_impl(state.endpoint(), config)?;
    apply_autostart(&app, status.auto_launch)?;
    Ok(status)
}

#[tauri::command]
pub fn endpoint_start(state: State<'_, AppState>) -> Result<EndpointStatus, String> {
    endpoint_start_impl(state.endpoint())
}

#[tauri::command]
pub fn endpoint_stop(state: State<'_, AppState>) -> Result<EndpointStatus, String> {
    endpoint_stop_impl(state.endpoint())
}

#[tauri::command]
pub fn endpoint_sync_now(state: State<'_, AppState>) -> EndpointStatus {
    endpoint_sync_now_impl(state.endpoint())
}

#[tauri::command]
pub fn endpoint_recent_events(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Vec<EndpointEvent> {
    endpoint_recent_events_impl(state.endpoint(), limit)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use endpoint::{EndpointPolicy, EventKind};
    use serde_json::json;

    use super::*;

    struct TestRuntime {
        dir: PathBuf,
        runtime: EndpointRuntime,
    }

    impl TestRuntime {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "string-bag-endpoint-test-{}-{stamp}-{sequence}",
                std::process::id()
            ));
            let runtime = EndpointRuntime::new(dir.clone());
            Self { dir, runtime }
        }
    }

    impl Drop for TestRuntime {
        fn drop(&mut self) {
            self.runtime.shutdown();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn quiet_config() -> EndpointConfig {
        EndpointConfig {
            server_url: String::new(),
            enrollment_token: String::new(),
            policy: EndpointPolicy {
                capture_enabled: false,
                activity_enabled: false,
                process_tracking_enabled: false,
                communication_tracking_enabled: false,
                internet_tracking_enabled: false,
                screen_recording_enabled: false,
                dlp_enabled: false,
                clipboard_dlp_enabled: false,
                remote_assistance_enabled: false,
                ..EndpointPolicy::default()
            },
            ..EndpointConfig::default()
        }
    }

    fn sample_event(index: usize) -> EndpointEvent {
        EndpointEvent {
            event_id: format!("event-{index}"),
            kind: EventKind::System,
            occurred_at: "2026-12-30T09:00:00Z".to_string(),
            app_name: None,
            window_title: None,
            url: None,
            domain: None,
            pid: None,
            process_name: None,
            file_path: None,
            severity: None,
            summary: format!("event {index}"),
            details: json!({}),
        }
    }

    #[test]
    fn fresh_runtime_reports_default_status() {
        let test = TestRuntime::new();
        let app = AppState::with_client_and_endpoint(
            connectx::Client::with_config(connectx::ClientConfig::default()),
            test.runtime.clone(),
        );
        let status = endpoint_status_impl(app.endpoint());
        assert!(!status.running);
        assert!(!status.configured);
        assert!(!status.registered);
        assert!(!status.connected);
        assert!(status.recent_events.is_empty());
        assert!(status.device_uid.len() >= 8);
        assert!(endpoint_recent_events_impl(app.endpoint(), None).is_empty());
    }

    #[test]
    fn save_config_persists_and_roundtrips_from_disk() {
        let test = TestRuntime::new();
        let config = EndpointConfig {
            device_name: "测试终端".to_string(),
            server_url: "http://127.0.0.1:8080/apis/insight.tolim.cn/v1/".to_string(),
            enrollment_token: "enroll-token".to_string(),
            enabled: false,
            auto_launch: false,
            silent_start: true,
            background_mode: true,
            ..quiet_config()
        };
        let status = endpoint_save_config_impl(&test.runtime, config.clone()).unwrap();
        assert!(!status.running);
        assert!(status.configured);
        assert_eq!(status.device_name, "测试终端");
        assert_eq!(
            status.server_url,
            "http://127.0.0.1:8080/apis/insight.tolim.cn/v1"
        );

        let saved = endpoint_config_impl(&test.runtime);
        assert_eq!(saved.device_uid, config.device_uid);
        assert_eq!(saved.enrollment_token, "enroll-token");
        assert!(!saved.auto_launch);
        assert!(!saved.policy.capture_enabled);

        let reloaded = EndpointRuntime::new(test.dir.clone());
        assert_eq!(endpoint_config_impl(&reloaded), saved);
    }

    #[test]
    fn save_config_persists_domain_policy_fields() {
        let test = TestRuntime::new();
        let base = quiet_config();
        let config = EndpointConfig {
            policy: EndpointPolicy {
                domain_policy_enabled: true,
                blocked_domains: vec!["blocked.example".to_string(), "*.ads.example".to_string()],
                allowed_domains: vec!["allowed.example".to_string()],
                ..base.policy
            },
            ..base
        };
        endpoint_save_config_impl(&test.runtime, config).unwrap();
        let saved = endpoint_config_impl(&test.runtime);
        assert!(saved.policy.domain_policy_enabled);
        assert_eq!(
            saved.policy.blocked_domains,
            vec!["blocked.example".to_string(), "*.ads.example".to_string()]
        );
        assert_eq!(
            saved.policy.allowed_domains,
            vec!["allowed.example".to_string()]
        );
    }

    #[test]
    fn save_config_rejects_invalid_server_url() {
        let test = TestRuntime::new();
        let invalid = EndpointConfig {
            server_url: "ftp://example.invalid/apis".to_string(),
            ..quiet_config()
        };
        let error = endpoint_save_config_impl(&test.runtime, invalid).unwrap_err();
        assert!(error.contains("serverUrl"), "unexpected error: {error}");
        let status = endpoint_status_impl(&test.runtime);
        assert!(!status.running);
        assert!(status.server_url.starts_with("http://"));
    }

    #[test]
    fn start_and_stop_toggle_running_and_persist_enabled_flag() {
        let test = TestRuntime::new();
        endpoint_save_config_impl(
            &test.runtime,
            EndpointConfig {
                enabled: false,
                ..quiet_config()
            },
        )
        .unwrap();
        assert!(!endpoint_status_impl(&test.runtime).running);

        let started = endpoint_start_impl(&test.runtime).unwrap();
        assert!(started.running);
        assert!(endpoint_config_impl(&test.runtime).enabled);

        let stopped = endpoint_stop_impl(&test.runtime).unwrap();
        assert!(!stopped.running);
        assert!(!endpoint_config_impl(&test.runtime).enabled);

        let enabled_by_save = endpoint_save_config_impl(
            &test.runtime,
            EndpointConfig {
                enabled: true,
                ..quiet_config()
            },
        )
        .unwrap();
        assert!(enabled_by_save.running);

        let disabled_by_save = endpoint_save_config_impl(
            &test.runtime,
            EndpointConfig {
                enabled: false,
                ..quiet_config()
            },
        )
        .unwrap();
        assert!(!disabled_by_save.running);
    }

    #[test]
    fn sync_now_returns_current_status() {
        let test = TestRuntime::new();
        let status = endpoint_sync_now_impl(&test.runtime);
        assert!(!status.running);
        assert_eq!(
            status.device_uid,
            endpoint_config_impl(&test.runtime).device_uid
        );
    }

    #[test]
    fn recent_events_limit_defaults_and_caps() {
        let events: Vec<EndpointEvent> = (0..250).map(sample_event).collect();
        let default = limit_events(events.clone(), None);
        assert_eq!(default.len(), 50);
        assert_eq!(default[0].event_id, "event-0");
        assert_eq!(default[49].event_id, "event-49");

        let requested = limit_events(events.clone(), Some(10));
        assert_eq!(requested.len(), 10);
        assert_eq!(requested[9].event_id, "event-9");

        let capped = limit_events(events.clone(), Some(500));
        assert_eq!(capped.len(), 200);
        assert_eq!(capped[199].event_id, "event-199");

        assert!(limit_events(events, Some(0)).is_empty());
    }

    #[test]
    fn network_activity_conversion_maps_records() {
        let ok_request = RequestRecord {
            id: 1,
            timestamp_ms: 1_700_000_000_000,
            method: "GET".to_string(),
            url: "https://example.com/a".to_string(),
            host: "example.com".to_string(),
            status: Some(200),
            bytes_sent: 64,
            bytes_received: 512,
            elapsed_ms: 12.5,
            from_cache: false,
            coalesced: false,
            reused_connection: true,
            error: None,
        };
        let request = network_activity_from_request(&ok_request);
        assert_eq!(request.occurred_at_ms, 1_700_000_000_000);
        assert!(matches!(
            request.kind,
            endpoint::NetworkActivityKind::Request
        ));
        assert_eq!(request.method.as_deref(), Some("GET"));
        assert_eq!(request.url.as_deref(), Some("https://example.com/a"));
        assert_eq!(request.domain, "example.com");
        assert_eq!(request.status, Some(200));
        assert!(request.ok);
        assert!(request.error.is_none());

        let failed_request = RequestRecord {
            id: 2,
            status: Some(503),
            error: Some("服务不可用".to_string()),
            ..ok_request
        };
        let request = network_activity_from_request(&failed_request);
        assert!(!request.ok);
        assert_eq!(request.error.as_deref(), Some("服务不可用"));

        let dns = network_activity_from_dns(&DnsRecord {
            id: 1,
            timestamp_ms: 1_700_000_000_100,
            host: "example.com".to_string(),
            addresses: vec!["127.0.0.1:80".to_string()],
            elapsed_ms: 3.0,
            ok: true,
            error: None,
        });
        assert!(matches!(dns.kind, endpoint::NetworkActivityKind::Dns));
        assert_eq!(dns.domain, "example.com");
        assert!(dns.method.is_none());
        assert!(dns.ok);
    }
}
