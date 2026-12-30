use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::browser_history::BrowserDatabase;
use crate::clock;
use crate::config::{EndpointConfig, EndpointPolicy};
use crate::domain;
use crate::error::EndpointError;
use crate::model::{
    DomainBlocked, EndpointBinding, EndpointEvent, EndpointStatus, EventKind, NetworkActivity,
    NetworkActivityKind, PermissionStatus, Severity,
};
use crate::screen::CaptureFn;
use crate::spool::Spool;
use crate::storage::{atomic_write, truncate_text};
use crate::worker::{WaitSignal, WorkerContext, run_worker};

const CONFIG_FILE: &str = "endpoint-config.json";
const REGISTRATION_FILE: &str = "endpoint-registration.json";
const RECENT_EVENT_LIMIT: usize = 100;
const CONNECTED_WINDOW: Duration = Duration::from_secs(60);
const STOP_JOIN_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ErrorSource {
    Config,
    Network,
    Capture,
    Storage,
    Activity,
    Collector,
    Watcher,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RegistrationState {
    pub(crate) device_id: String,
    pub(crate) device_code: String,
    pub(crate) device_token: String,
    pub(crate) device_number: Option<String>,
    pub(crate) binding: EndpointBinding,
    pub(crate) policy: Option<EndpointPolicy>,
    pub(crate) policy_revision: u64,
    pub(crate) last_remote_message: Option<crate::model::RemoteMessage>,
}

impl RegistrationState {
    pub(crate) fn is_registered(&self) -> bool {
        !self.device_token.is_empty()
    }

    fn normalize(mut self) -> Self {
        self.device_id = self.device_id.trim().to_string();
        self.device_code = self.device_code.trim().to_string();
        self.device_token = self.device_token.trim().to_string();
        self.device_number = self
            .device_number
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        if let Some(policy) = self.policy.take() {
            self.policy = Some(policy.normalize());
        }
        if let Some(message) = self.last_remote_message.take() {
            let text = message.text.trim().to_string();
            if !text.is_empty() {
                self.last_remote_message = Some(crate::model::RemoteMessage {
                    id: message.id,
                    text,
                    received_at: message.received_at,
                });
            }
        }
        if self.device_token.is_empty() {
            self.device_id.clear();
            self.device_code.clear();
            self.device_number = None;
            self.binding = EndpointBinding::default();
            self.policy = None;
            self.policy_revision = 0;
        }
        self
    }

    fn validate(&self) -> Result<(), EndpointError> {
        if !self.device_token.is_empty() && !is_valid_device_token(&self.device_token) {
            return Err(EndpointError::InvalidConfig(
                "deviceToken must be 64 lowercase hex characters".to_string(),
            ));
        }
        if let Some(policy) = &self.policy {
            policy.validate()?;
        }
        Ok(())
    }
}

fn is_valid_device_token(token: &str) -> bool {
    token.len() == 64
        && token
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

pub(crate) struct RuntimeState {
    pub(crate) running: bool,
    pub(crate) config: EndpointConfig,
    pub(crate) registration: RegistrationState,
    pub(crate) permissions: PermissionStatus,
    pub(crate) last_error: Option<String>,
    pub(crate) last_error_source: Option<ErrorSource>,
    pub(crate) last_sync_at: Option<String>,
    pub(crate) last_heartbeat_at: Option<String>,
    pub(crate) last_connected_at: Option<Instant>,
    pub(crate) spool_pending: usize,
    pub(crate) events_sent: u64,
    pub(crate) events_queued: u64,
    pub(crate) screenshots_sent: u64,
    pub(crate) current_app: Option<String>,
    pub(crate) current_window_title: Option<String>,
    pub(crate) current_url: Option<String>,
    pub(crate) recording: bool,
    pub(crate) recording_id: Option<String>,
    pub(crate) recent_events: Vec<EndpointEvent>,
    pub(crate) capture: Option<CaptureFn>,
    pub(crate) foreground: Option<crate::activity::ForegroundFn>,
    pub(crate) browser_history_sources: Option<Vec<BrowserDatabase>>,
    pub(crate) system_connections_enabled: bool,
}

fn default_foreground_provider() -> Option<crate::activity::ForegroundFn> {
    #[cfg(test)]
    {
        Some(Arc::new(|| {
            Err("foreground polling is disabled in tests".to_string())
        }))
    }
    #[cfg(not(test))]
    {
        None
    }
}

fn default_browser_history_sources() -> Option<Vec<BrowserDatabase>> {
    #[cfg(test)]
    {
        Some(Vec::new())
    }
    #[cfg(not(test))]
    {
        None
    }
}

fn default_system_connections_enabled() -> bool {
    #[cfg(test)]
    {
        false
    }
    #[cfg(not(test))]
    {
        true
    }
}

impl RuntimeState {
    pub(crate) fn set_error(&mut self, source: ErrorSource, message: impl Into<String>) {
        let message: String = message.into();
        self.last_error = Some(truncate_text(&message, 512));
        self.last_error_source = Some(source);
    }

    pub(crate) fn clear_error(&mut self, source: ErrorSource) {
        if self.last_error_source == Some(source) {
            self.last_error = None;
            self.last_error_source = None;
        }
    }
}

pub(crate) fn lock_state(state: &Mutex<RuntimeState>) -> MutexGuard<'_, RuntimeState> {
    state.lock().unwrap_or_else(|error| error.into_inner())
}

pub(crate) fn effective_policy(state: &RuntimeState) -> EndpointPolicy {
    state
        .registration
        .policy
        .clone()
        .unwrap_or_else(|| state.config.policy.clone())
}

pub(crate) fn persist_registration(
    config_dir: &Path,
    registration: &RegistrationState,
) -> Result<(), EndpointError> {
    let bytes = serde_json::to_vec_pretty(registration)
        .map_err(|error| EndpointError::Storage(format!("encode registration: {error}")))?;
    atomic_write(&config_dir.join(REGISTRATION_FILE), &bytes)
}

pub(crate) fn record_event(state: &Mutex<RuntimeState>, spool: &Spool, event: EndpointEvent) {
    record_events(state, spool, vec![event]);
}

pub(crate) fn record_events(
    state: &Mutex<RuntimeState>,
    spool: &Spool,
    events: Vec<EndpointEvent>,
) {
    if events.is_empty() {
        return;
    }
    let registered = {
        let mut guard = lock_state(state);
        for event in &events {
            guard.recent_events.insert(0, event.clone());
        }
        guard.recent_events.truncate(RECENT_EVENT_LIMIT);
        guard.registration.is_registered()
    };
    if !registered {
        return;
    }
    let count = events.len();
    match spool.persist_events(&events) {
        Ok(()) => {
            let pending = spool.pending_count();
            let mut guard = lock_state(state);
            guard.events_queued = guard.events_queued.saturating_add(count as u64);
            match pending {
                Ok(count) => {
                    guard.spool_pending = count;
                    guard.clear_error(ErrorSource::Storage);
                }
                Err(error) => guard.set_error(ErrorSource::Storage, error.to_string()),
            }
        }
        Err(error) => {
            let mut guard = lock_state(state);
            guard.set_error(
                ErrorSource::Storage,
                format!("persist endpoint event: {error}"),
            );
        }
    }
}

struct WorkerHandle {
    stop: Arc<AtomicBool>,
    wake: Arc<WaitSignal>,
    join: Option<JoinHandle<()>>,
}

pub fn default_config_dir() -> PathBuf {
    directories::ProjectDirs::from("cn", "tolim", "string-bag")
        .map(|dirs| dirs.data_dir().join("endpoint"))
        .unwrap_or_else(|| std::env::temp_dir().join("string-bag-endpoint"))
}

#[derive(Clone)]
pub struct EndpointRuntime {
    config_dir: PathBuf,
    state: Arc<Mutex<RuntimeState>>,
    spool: Arc<Spool>,
    worker: Arc<Mutex<Option<WorkerHandle>>>,
    lifecycle: Arc<Mutex<()>>,
}

impl EndpointRuntime {
    pub fn new(config_dir: PathBuf) -> Self {
        let mut config = EndpointConfig::default().normalize();
        let mut last_error: Option<String> = None;
        let mut last_error_source: Option<ErrorSource> = None;

        let config_path = config_dir.join(CONFIG_FILE);
        if config_path.exists() {
            let loaded = fs::read(&config_path)
                .map_err(|error| format!("read {}: {error}", config_path.display()))
                .and_then(|bytes| {
                    serde_json::from_slice::<EndpointConfig>(&bytes)
                        .map_err(|error| format!("decode endpoint config: {error}"))
                });
            match loaded {
                Ok(loaded) => {
                    let normalized = loaded.normalize();
                    match normalized.validate() {
                        Ok(()) => config = normalized,
                        Err(error) => {
                            last_error = Some(format!("invalid endpoint config: {error}"));
                            last_error_source = Some(ErrorSource::Config);
                        }
                    }
                }
                Err(error) => {
                    last_error = Some(format!("failed to load endpoint config: {error}"));
                    last_error_source = Some(ErrorSource::Config);
                }
            }
        }

        let mut registration = RegistrationState::default();
        let registration_path = config_dir.join(REGISTRATION_FILE);
        if registration_path.exists() {
            let loaded = fs::read(&registration_path)
                .map_err(|error| format!("read {}: {error}", registration_path.display()))
                .and_then(|bytes| {
                    serde_json::from_slice::<RegistrationState>(&bytes)
                        .map_err(|error| format!("decode endpoint registration: {error}"))
                });
            match loaded {
                Ok(loaded) => {
                    let normalized = loaded.normalize();
                    match normalized.validate() {
                        Ok(()) => registration = normalized,
                        Err(error) => {
                            if last_error.is_none() {
                                last_error =
                                    Some(format!("invalid endpoint registration: {error}"));
                                last_error_source = Some(ErrorSource::Storage);
                            }
                        }
                    }
                }
                Err(error) => {
                    if last_error.is_none() {
                        last_error = Some(format!("failed to load endpoint registration: {error}"));
                        last_error_source = Some(ErrorSource::Storage);
                    }
                }
            }
        }

        let spool = Arc::new(Spool::new(&config_dir));
        let spool_pending = match spool.pending_count() {
            Ok(pending) => pending,
            Err(error) => {
                if last_error.is_none() {
                    last_error = Some(format!("failed to scan spool: {error}"));
                    last_error_source = Some(ErrorSource::Storage);
                }
                0
            }
        };

        let permissions = PermissionStatus {
            screen: "unknown".to_string(),
            clipboard: "unknown".to_string(),
            accessibility: if cfg!(target_os = "macos") {
                "unknown".to_string()
            } else {
                "not_required".to_string()
            },
            browser_history: "unknown".to_string(),
        };

        Self {
            config_dir,
            state: Arc::new(Mutex::new(RuntimeState {
                running: false,
                config,
                registration,
                permissions,
                last_error,
                last_error_source,
                last_sync_at: None,
                last_heartbeat_at: None,
                last_connected_at: None,
                spool_pending,
                events_sent: 0,
                events_queued: 0,
                screenshots_sent: 0,
                current_app: None,
                current_window_title: None,
                current_url: None,
                recording: false,
                recording_id: None,
                recent_events: Vec::new(),
                capture: None,
                foreground: default_foreground_provider(),
                browser_history_sources: default_browser_history_sources(),
                system_connections_enabled: default_system_connections_enabled(),
            })),
            spool,
            worker: Arc::new(Mutex::new(None)),
            lifecycle: Arc::new(Mutex::new(())),
        }
    }

    pub fn open_default() -> Self {
        Self::new(default_config_dir())
    }

    pub fn config(&self) -> EndpointConfig {
        self.lock_state().config.clone()
    }

    pub fn update_config(&self, config: EndpointConfig) -> Result<EndpointConfig, EndpointError> {
        let previous_uid = self.lock_state().config.device_uid.clone();
        let uid_was_empty = config.device_uid.trim().is_empty();
        let mut normalized = config.normalize();
        if uid_was_empty {
            normalized.device_uid = previous_uid;
        }
        normalized.validate()?;
        let encoded = serde_json::to_vec_pretty(&normalized)
            .map_err(|error| EndpointError::Storage(error.to_string()))?;
        atomic_write(&self.config_dir.join(CONFIG_FILE), &encoded)?;

        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let was_running = {
            let mut guard = self.lock_state();
            guard.config = normalized.clone();
            guard.clear_error(ErrorSource::Config);
            guard.running
        };
        if was_running {
            self.stop_worker_inner();
            self.start_worker_inner()?;
        }
        Ok(normalized)
    }

    pub fn status(&self) -> EndpointStatus {
        let guard = self.lock_state();
        let policy = effective_policy(&guard);
        let registered = guard.registration.is_registered();
        let connected = registered
            && guard.running
            && guard
                .last_connected_at
                .map(|instant| instant.elapsed() <= CONNECTED_WINDOW)
                .unwrap_or(false);
        let capture_active = guard.config.enabled && policy.capture_enabled;
        let status_phase = if guard.running && capture_active {
            "active"
        } else {
            "paused"
        };
        EndpointStatus {
            running: guard.running,
            configured: !guard.config.server_url.is_empty()
                && !guard.config.enrollment_token.is_empty(),
            registered,
            connected,
            server_url: guard.config.server_url.clone(),
            device_uid: guard.config.device_uid.clone(),
            device_code: guard.registration.device_code.clone(),
            device_name: guard.config.device_name.clone(),
            device_number: guard.registration.device_number.clone(),
            binding: guard.registration.binding.clone(),
            policy,
            policy_revision: guard.registration.policy_revision,
            last_sync_at: guard.last_sync_at.clone(),
            last_heartbeat_at: guard.last_heartbeat_at.clone(),
            last_error: guard.last_error.clone(),
            spool_pending: guard.spool_pending,
            events_sent: guard.events_sent,
            events_queued: guard.events_queued,
            screenshots_sent: guard.screenshots_sent,
            current_app: guard.current_app.clone(),
            current_window_title: guard.current_window_title.clone(),
            current_url: guard.current_url.clone(),
            status_phase: status_phase.to_string(),
            permissions: guard.permissions.clone(),
            recording: guard.recording,
            recording_id: guard.recording_id.clone(),
            last_remote_message: guard.registration.last_remote_message.clone(),
            recent_events: guard.recent_events.clone(),
            auto_launch: guard.config.auto_launch,
            silent_start: guard.config.silent_start,
            background_mode: guard.config.background_mode,
        }
    }

    pub fn recent_events(&self) -> Vec<EndpointEvent> {
        self.lock_state().recent_events.clone()
    }

    pub fn check_domain_access(
        &self,
        host: &str,
        source: &str,
        url: Option<&str>,
    ) -> Result<(), DomainBlocked> {
        let policy = {
            let guard = self.lock_state();
            effective_policy(&guard)
        };
        let block = match domain::evaluate_domain_access(&policy, host) {
            Ok(_) => return Ok(()),
            Err(block) => block,
        };
        let url = url
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| truncate_text(value, 1024));
        let summary = domain_block_summary(&block.host, block.rule.as_deref(), block.reason);
        let details = json!({
            "action": "blocked",
            "source": source,
            "host": &block.host,
            "rule": block.rule.as_deref(),
            "reason": block.reason,
            "url": url.as_deref(),
        });
        let event = EndpointEvent {
            event_id: Uuid::new_v4().to_string(),
            kind: EventKind::Network,
            occurred_at: clock::now_rfc3339(),
            app_name: None,
            window_title: None,
            url: url.clone(),
            domain: Some(block.host.clone()),
            pid: None,
            process_name: None,
            file_path: None,
            severity: Some(Severity::Warning),
            summary: summary.clone(),
            details,
        };
        record_event(&self.state, &self.spool, event);
        self.sync_now();
        Err(DomainBlocked {
            host: block.host,
            rule: block.rule,
            reason: block.reason.to_string(),
            message: summary,
        })
    }

    pub fn start(&self) -> Result<(), EndpointError> {
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        self.start_worker_inner()
    }

    pub fn stop(&self) -> Result<(), EndpointError> {
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        self.stop_worker_inner();
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.lock_state().running
    }

    pub fn sync_now(&self) {
        let guard = self
            .worker
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(handle) = guard.as_ref() {
            handle.wake.notify();
        }
    }

    pub fn ingest_network_activity(&self, entries: Vec<NetworkActivity>) {
        if entries.is_empty() {
            return;
        }
        let tracking_enabled = {
            let guard = self.lock_state();
            let policy = effective_policy(&guard);
            guard.config.enabled && policy.internet_tracking_enabled
        };
        if !tracking_enabled {
            return;
        }
        let mut sorted = entries;
        sorted.sort_by_key(|entry| entry.occurred_at_ms);
        let events: Vec<EndpointEvent> = sorted.iter().map(network_activity_to_event).collect();
        record_events(&self.state, &self.spool, events);
        self.sync_now();
    }

    pub fn shutdown(&self) {
        let _ = self.stop();
    }

    #[cfg(test)]
    pub(crate) fn set_capture_for_test(&self, capture: CaptureFn) {
        self.lock_state().capture = Some(capture);
    }

    #[cfg(test)]
    pub(crate) fn set_foreground_for_test(&self, foreground: crate::activity::ForegroundFn) {
        self.lock_state().foreground = Some(foreground);
    }

    #[cfg(test)]
    pub(crate) fn set_browser_history_sources_for_test(&self, sources: Vec<BrowserDatabase>) {
        self.lock_state().browser_history_sources = Some(sources);
    }

    #[cfg(test)]
    pub(crate) fn set_system_connections_enabled_for_test(&self, enabled: bool) {
        self.lock_state().system_connections_enabled = enabled;
    }

    fn lock_state(&self) -> MutexGuard<'_, RuntimeState> {
        lock_state(&self.state)
    }

    fn start_worker_inner(&self) -> Result<(), EndpointError> {
        let mut worker_guard = self
            .worker
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(handle) = worker_guard.as_mut() {
            let finished = handle.join.as_ref().is_some_and(JoinHandle::is_finished);
            if !finished {
                self.lock_state().running = true;
                return Ok(());
            }
            let finished_handle = worker_guard.take();
            drop(worker_guard);
            if let Some(mut handle) = finished_handle
                && let Some(join) = handle.join.take()
            {
                let _ = join.join();
            }
            worker_guard = self
                .worker
                .lock()
                .unwrap_or_else(|error| error.into_inner());
        }

        let stop = Arc::new(AtomicBool::new(false));
        let wake = Arc::new(WaitSignal::new());
        let capture = self
            .lock_state()
            .capture
            .clone()
            .unwrap_or_else(|| Arc::new(crate::screen::default_capture));
        let context = WorkerContext {
            state: Arc::clone(&self.state),
            config_dir: self.config_dir.clone(),
            spool: Arc::clone(&self.spool),
            capture,
        };
        let thread_stop = Arc::clone(&stop);
        let thread_wake = Arc::clone(&wake);
        let join = match thread::Builder::new()
            .name("endpoint-worker".to_string())
            .spawn(move || run_worker(context, thread_stop, thread_wake))
        {
            Ok(join) => join,
            Err(error) => {
                let mut guard = self.lock_state();
                guard.running = false;
                guard.set_error(
                    ErrorSource::Storage,
                    format!("spawn endpoint worker: {error}"),
                );
                return Err(EndpointError::Storage(format!(
                    "spawn endpoint worker: {error}"
                )));
            }
        };
        self.lock_state().running = true;
        *worker_guard = Some(WorkerHandle {
            stop,
            wake,
            join: Some(join),
        });
        Ok(())
    }

    fn stop_worker_inner(&self) {
        let handle = {
            let mut worker_guard = self
                .worker
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            self.lock_state().running = false;
            worker_guard.take()
        };
        let Some(mut handle) = handle else {
            return;
        };
        handle.stop.store(true, Ordering::Release);
        handle.wake.notify();
        if let Some(join) = handle.join.take() {
            let deadline = Instant::now() + STOP_JOIN_TIMEOUT;
            while !join.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(20));
            }
            if join.is_finished() {
                let _ = join.join();
            }
        }
    }
}

fn domain_block_summary(host: &str, rule: Option<&str>, reason: &str) -> String {
    let summary = if reason == "blocked" {
        match rule {
            Some(rule) => format!("已阻断域名访问：{host}（规则：{rule}）"),
            None => format!("已阻断域名访问：{host}"),
        }
    } else {
        format!("访问域名不在允许列表内：{host}")
    };
    truncate_text(&summary, 512)
}

fn network_activity_to_event(activity: &NetworkActivity) -> EndpointEvent {
    let occurred_at = if activity.occurred_at_ms == 0 {
        clock::now_rfc3339()
    } else {
        clock::from_unix_millis(activity.occurred_at_ms).unwrap_or_else(clock::now_rfc3339)
    };
    let domain = truncate_text(activity.domain.trim(), 255);
    let method = activity
        .method
        .as_deref()
        .map(|value| truncate_text(value.trim(), 16).to_ascii_uppercase())
        .filter(|value| !value.is_empty());
    let activity_kind = match activity.kind {
        NetworkActivityKind::Request => "request",
        NetworkActivityKind::Dns => "dns",
    };
    let mut details = serde_json::Map::new();
    details.insert("activityKind".to_string(), json!(activity_kind));
    if let Some(method) = &method {
        details.insert("method".to_string(), json!(method));
    }
    if let Some(status) = activity.status {
        details.insert("status".to_string(), json!(status));
    }
    details.insert("bytesSent".to_string(), json!(activity.bytes_sent));
    details.insert("bytesReceived".to_string(), json!(activity.bytes_received));
    let elapsed_ms = if activity.elapsed_ms.is_finite() {
        activity.elapsed_ms
    } else {
        0.0
    };
    details.insert("elapsedMs".to_string(), json!(elapsed_ms));
    details.insert("ok".to_string(), json!(activity.ok));
    if let Some(error) = &activity.error {
        let error = truncate_text(error.trim(), 512);
        if !error.is_empty() {
            details.insert("error".to_string(), json!(error));
        }
    }
    let summary = match activity.kind {
        NetworkActivityKind::Request => {
            let method_text = method.as_deref().unwrap_or("GET");
            match (activity.ok, activity.status) {
                (true, Some(status)) => format!("网络请求：{method_text} {domain} ({status})"),
                (true, None) => format!("网络请求：{method_text} {domain}"),
                (false, Some(status)) => format!("网络请求失败：{method_text} {domain} ({status})"),
                (false, None) => format!("网络请求失败：{method_text} {domain}"),
            }
        }
        NetworkActivityKind::Dns => {
            if activity.ok {
                format!("DNS 查询：{domain}")
            } else {
                format!("DNS 查询失败：{domain}")
            }
        }
    };
    let url = activity
        .url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| truncate_text(value, 1024));
    let domain_value = if domain.is_empty() {
        None
    } else {
        Some(domain)
    };
    EndpointEvent {
        event_id: Uuid::new_v4().to_string(),
        kind: EventKind::Network,
        occurred_at,
        app_name: None,
        window_title: None,
        url,
        domain: domain_value,
        pid: None,
        process_name: None,
        file_path: None,
        severity: Some(Severity::Info),
        summary: truncate_text(&summary, 512),
        details: Value::Object(details),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
    use std::net::TcpListener;

    use crate::browser_history::{BrowserDatabase, BrowserDatabaseKind};
    use crate::model::{BindingKind, EventKind, NetworkActivityKind};
    use crate::screen::CapturedFrame;
    use crate::test_server::{MockServer, MockState, disabled_collectors_policy, wait_until};

    fn temp_config_dir() -> PathBuf {
        std::env::temp_dir().join(format!("string-bag-endpoint-test-{}", Uuid::new_v4()))
    }

    fn disabled_policy() -> EndpointPolicy {
        serde_json::from_value::<EndpointPolicy>(disabled_collectors_policy())
            .expect("valid policy fixture")
    }

    #[test]
    fn runtime_disables_real_history_and_connection_collection_by_default_in_tests() {
        let dir = temp_config_dir();
        let runtime = EndpointRuntime::new(dir.clone());
        {
            let state = runtime.lock_state();
            assert!(!state.system_connections_enabled);
            assert_eq!(state.browser_history_sources, Some(Vec::new()));
        }
        runtime.set_system_connections_enabled_for_test(true);
        assert!(runtime.lock_state().system_connections_enabled);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_registers_uploads_network_events_and_persists_state() {
        let dir = temp_config_dir();
        let mock = MockState {
            control_binding: Some(json!({
                "kind": "employee",
                "employee": {
                    "id": "emp-1",
                    "employeeNumber": "E001",
                    "name": "张三",
                    "department": "研发"
                },
                "room": null
            })),
            policy_revision: 7,
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);

        let runtime = EndpointRuntime::new(dir.clone());
        assert!(runtime.status().last_error.is_none());
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll-secret".to_string(),
            policy: disabled_policy(),
            ..EndpointConfig::default()
        };
        let saved = runtime.update_config(config).expect("save config");
        runtime.start().expect("start worker");
        assert!(runtime.is_running());
        assert!(
            wait_until(Duration::from_secs(5), || {
                let status = runtime.status();
                status.registered
                    && status.connected
                    && status.binding.kind == BindingKind::Employee
            }),
            "worker did not register and connect: {:?}",
            runtime.status()
        );

        let status = runtime.status();
        assert_eq!(status.device_code, "SB-AB12CD");
        assert_eq!(status.policy_revision, 7);
        assert_eq!(status.binding.kind, BindingKind::Employee);
        assert_eq!(
            status
                .binding
                .employee
                .as_ref()
                .map(|item| item.name.as_str()),
            Some("张三")
        );
        assert_eq!(status.policy, disabled_policy());
        assert_eq!(status.status_phase, "active");
        assert!(status.configured);
        assert!(status.last_heartbeat_at.is_some());
        assert!(status.last_sync_at.is_some());
        assert!(
            status.last_error.is_none(),
            "unexpected error: {:?}",
            status.last_error
        );

        {
            let mock_state = server.state();
            assert_eq!(mock_state.register_requests.len(), 1);
            let register = &mock_state.register_requests[0];
            assert_eq!(register["deviceUid"], saved.device_uid);
            assert_eq!(register["enrollmentToken"], "enroll-secret");
            assert_eq!(register["os"], std::env::consts::OS);
            assert_eq!(register["arch"], std::env::consts::ARCH);
            assert_eq!(register["agentVersion"], env!("CARGO_PKG_VERSION"));
            assert!(
                register["hostname"]
                    .as_str()
                    .is_some_and(|value| !value.is_empty()),
                "hostname missing: {register}"
            );
            assert!(!mock_state.heartbeat_requests.is_empty());
            assert!(mock_state.control_requests >= 1);
            let heartbeat = &mock_state.heartbeat_requests[0];
            assert_eq!(heartbeat["status"], "active");
            assert_eq!(heartbeat["captureEnabled"], true);
            assert_eq!(heartbeat["screenRecording"], false);
            assert_eq!(heartbeat["spoolPending"], 0);
            assert_eq!(heartbeat["permissions"]["screen"], "unknown");
            assert_eq!(heartbeat["permissions"]["clipboard"], "unknown");
            assert!(
                heartbeat["agentVersion"]
                    .as_str()
                    .is_some_and(|value| !value.is_empty())
            );
        }

        runtime.ingest_network_activity(vec![
            NetworkActivity {
                occurred_at_ms: 1_700_000_000_500,
                kind: NetworkActivityKind::Request,
                method: Some("get".to_string()),
                url: Some("https://example.com/a".to_string()),
                domain: "example.com".to_string(),
                status: Some(200),
                bytes_sent: 10,
                bytes_received: 20,
                elapsed_ms: 5.5,
                ok: true,
                error: None,
            },
            NetworkActivity {
                occurred_at_ms: 1_700_000_000_000,
                kind: NetworkActivityKind::Dns,
                method: None,
                url: None,
                domain: "example.org".to_string(),
                status: None,
                bytes_sent: 0,
                bytes_received: 0,
                elapsed_ms: 1.0,
                ok: false,
                error: Some("timeout".to_string()),
            },
        ]);

        assert!(
            wait_until(Duration::from_secs(5), || {
                let status = runtime.status();
                status.events_sent == 2 && status.spool_pending == 0
            }),
            "network events were not uploaded: {:?}",
            runtime.status()
        );

        let status = runtime.status();
        assert_eq!(status.events_queued, 2);
        assert_eq!(status.events_sent, 2);
        assert_eq!(status.recent_events.len(), 2);
        assert_eq!(status.recent_events[0].kind, EventKind::Network);
        assert_eq!(
            status.recent_events[0].domain.as_deref(),
            Some("example.com")
        );
        assert_eq!(
            status.recent_events[0].url.as_deref(),
            Some("https://example.com/a")
        );
        assert!(
            status.recent_events[0]
                .summary
                .contains("GET example.com (200)")
        );
        assert_eq!(status.recent_events[0].details["activityKind"], "request");
        assert_eq!(status.recent_events[0].details["method"], "GET");
        assert_eq!(status.recent_events[0].details["status"], 200);
        assert_eq!(status.recent_events[0].details["elapsedMs"], 5.5);
        assert_eq!(status.recent_events[1].details["activityKind"], "dns");
        assert_eq!(status.recent_events[1].details["ok"], false);
        assert!(
            status.last_error.is_none(),
            "unexpected error: {:?}",
            status.last_error
        );

        {
            let mock_state = server.state();
            assert_eq!(mock_state.events.len(), 2);
            assert_eq!(mock_state.event_batches.len(), 1);
            let batch = &mock_state.event_batches[0];
            assert_eq!(batch.len(), 2);
            assert_eq!(batch[0]["domain"], "example.org");
            assert_eq!(batch[1]["domain"], "example.com");
            assert_eq!(batch[0]["kind"], "network");
            assert_eq!(batch[1]["details"]["activityKind"], "request");
        }

        runtime.stop().expect("stop worker");
        runtime.stop().expect("stop is idempotent");
        assert!(!runtime.is_running());
        assert!(dir.join("endpoint-config.json").is_file());
        assert!(dir.join("endpoint-registration.json").is_file());

        let reopened = EndpointRuntime::new(dir.clone());
        let reloaded = reopened.status();
        assert!(reloaded.registered);
        assert!(!reloaded.connected);
        assert!(!reloaded.running);
        assert_eq!(reloaded.device_code, "SB-AB12CD");
        assert_eq!(reloaded.policy_revision, 7);
        assert_eq!(reloaded.binding.kind, BindingKind::Employee);
        assert_eq!(reloaded.policy, disabled_policy());
        assert_eq!(reloaded.server_url, server.url());
        assert_eq!(reopened.config().device_uid, saved.device_uid);
        assert_eq!(reopened.config().enrollment_token, "enroll-secret");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_processes_commands_and_uploads_recording_frame() {
        let dir = temp_config_dir();
        let mut policy = disabled_policy();
        policy.screen_recording_enabled = true;
        let mock = MockState {
            commands: vec![
                json!({
                    "id": "cmd-message",
                    "commandType": "message",
                    "payload": {"text": "请查看远程协助"},
                    "createdAt": "2026-12-30T09:00:00Z"
                }),
                json!({
                    "id": "cmd-capture",
                    "commandType": "capture_snapshot",
                    "payload": {},
                    "createdAt": "2026-12-30T09:00:00Z"
                }),
                json!({
                    "id": "cmd-unknown",
                    "commandType": "unknown_command",
                    "payload": {},
                    "createdAt": "2026-12-30T09:00:00Z"
                }),
            ],
            policy: serde_json::to_value(&policy).unwrap(),
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);
        let runtime = EndpointRuntime::new(dir.clone());
        runtime.set_capture_for_test(Arc::new(|| {
            Ok(CapturedFrame {
                width: 640,
                height: 480,
                bytes: vec![0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3, 4, 5],
                visual_hash: "0123456789abcdef".to_string(),
                mime_type: "image/jpeg".to_string(),
                captured_at: "2026-12-30T09:00:05.000Z".to_string(),
            })
        }));
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(
            wait_until(Duration::from_secs(5), || {
                let status = runtime.status();
                let state = server.state();
                status.screenshots_sent == 1
                    && status.spool_pending == 0
                    && state.command_results.len() >= 3
                    && !state.screenshots.is_empty()
                    && state.events.iter().any(|event| event["kind"] == "system")
            }),
            "commands were not processed: {:?}",
            server.state().command_results
        );
        let status = runtime.status();
        let message = status.last_remote_message.as_ref().expect("remote message");
        assert_eq!(message.id, "cmd-message");
        assert_eq!(message.text, "请查看远程协助");
        assert!(status.recent_events.iter().any(|event| {
            event.kind == EventKind::System && event.summary == "收到远程协助消息"
        }));
        assert!(status.recording);
        assert!(status.recording_id.is_some());
        assert_eq!(status.permissions.screen, "granted");
        assert_eq!(status.screenshots_sent, 1);
        assert_eq!(status.spool_pending, 0);
        assert!(
            status.last_error.is_none(),
            "unexpected error: {:?}",
            status.last_error
        );

        {
            let mock_state = server.state();
            assert_eq!(mock_state.screenshots.len(), 1);
            let shot = &mock_state.screenshots[0];
            assert_eq!(shot["kind"], "recording_frame");
            assert_eq!(shot["recordingId"].as_str(), status.recording_id.as_deref());
            assert_eq!(shot["monitor"], "primary");
            assert_eq!(shot["width"], 640);
            assert_eq!(shot["height"], 480);
            assert_eq!(shot["mimeType"], "image/jpeg");
            assert_eq!(shot["visualHash"], "0123456789abcdef");
            assert_eq!(
                BASE64_STANDARD
                    .decode(shot["dataBase64"].as_str().expect("dataBase64"))
                    .unwrap(),
                vec![0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3, 4, 5]
            );
            let message_result = mock_state
                .command_results
                .iter()
                .find(|(id, _)| id == "cmd-message")
                .expect("message result");
            assert_eq!(message_result.1["status"], "succeeded");
            let capture_result = mock_state
                .command_results
                .iter()
                .find(|(id, _)| id == "cmd-capture")
                .expect("capture result");
            assert_eq!(capture_result.1["status"], "failed");
            assert_eq!(capture_result.1["result"]["error"], "unsupported command");
            let unknown_result = mock_state
                .command_results
                .iter()
                .find(|(id, _)| id == "cmd-unknown")
                .expect("unknown result");
            assert_eq!(unknown_result.1["status"], "failed");
            assert_eq!(unknown_result.1["result"]["error"], "unsupported command");
            assert!(mock_state.events.iter().any(|event| {
                event["summary"] == "收到远程协助消息"
                    && event["details"]["text"] == "请查看远程协助"
            }));
        }

        runtime.stop().unwrap();
        let reopened = EndpointRuntime::new(dir.clone());
        assert_eq!(
            reopened
                .status()
                .last_remote_message
                .map(|message| message.text),
            Some("请查看远程协助".to_string())
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_reports_failed_capture_and_marks_permission_missing() {
        let dir = temp_config_dir();
        let mut policy = disabled_policy();
        policy.screen_recording_enabled = true;
        let mock = MockState {
            policy: serde_json::to_value(&policy).unwrap(),
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);
        let runtime = EndpointRuntime::new(dir.clone());
        runtime.set_capture_for_test(Arc::new(|| {
            Err(EndpointError::Capture(
                "screen recording permission is missing".to_string(),
            ))
        }));
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(
            wait_until(Duration::from_secs(5), || {
                runtime.status().permissions.screen == "missing"
            }),
            "permission failure was not recorded: {:?}",
            runtime.status()
        );
        let status = runtime.status();
        assert_eq!(status.permissions.screen, "missing");
        assert!(
            status
                .last_error
                .as_deref()
                .is_some_and(|message| message.contains("recording frame")),
            "unexpected last_error: {:?}",
            status
        );
        assert_eq!(status.screenshots_sent, 0);
        assert!(server.state().screenshots.is_empty());
        runtime.stop().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn offline_spooled_events_upload_after_server_starts() {
        let dir = temp_config_dir();
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve port");
        let addr = listener.local_addr().expect("reserved addr");
        drop(listener);

        let policy = disabled_policy();
        let config = EndpointConfig {
            server_url: format!("http://{addr}"),
            enrollment_token: String::new(),
            policy,
            ..EndpointConfig::default()
        };
        let setup = EndpointRuntime::new(dir.clone());
        setup.update_config(config).unwrap();
        let token = "b".repeat(64);
        persist_registration(
            &dir,
            &RegistrationState {
                device_id: "device-offline".to_string(),
                device_code: "SB-OFFLIN".to_string(),
                device_token: token.clone(),
                device_number: None,
                binding: EndpointBinding::default(),
                policy: None,
                policy_revision: 0,
                last_remote_message: None,
            },
        )
        .unwrap();

        let runtime = EndpointRuntime::new(dir.clone());
        assert!(runtime.status().registered);
        runtime.start().unwrap();
        runtime.ingest_network_activity(vec![NetworkActivity {
            occurred_at_ms: 1_700_000_000_000,
            kind: NetworkActivityKind::Request,
            method: Some("GET".to_string()),
            url: Some("https://offline.example/data".to_string()),
            domain: "offline.example".to_string(),
            status: Some(200),
            bytes_sent: 5,
            bytes_received: 7,
            elapsed_ms: 2.0,
            ok: true,
            error: None,
        }]);
        assert!(wait_until(Duration::from_secs(3), || {
            let status = runtime.status();
            status.events_queued == 1 && status.spool_pending == 1
        }));
        assert_eq!(runtime.status().events_sent, 0);

        let mock = MockState {
            device_token: token.clone(),
            ..MockState::default()
        };
        let server = MockServer::start(addr, mock).expect("bind mock server on reserved port");
        assert!(
            wait_until(Duration::from_secs(12), || {
                let status = runtime.status();
                status.events_sent == 1 && status.spool_pending == 0
            }),
            "offline spool did not flush: {:?}",
            runtime.status()
        );
        let status = runtime.status();
        assert_eq!(status.events_queued, 1);
        assert_eq!(status.events_sent, 1);
        assert_eq!(status.spool_pending, 0);
        assert!(status.last_sync_at.is_some());
        {
            let mock_state = server.state();
            assert_eq!(mock_state.events.len(), 1);
            assert_eq!(mock_state.events[0]["domain"], "offline.example");
            assert_eq!(mock_state.events[0]["url"], "https://offline.example/data");
            assert!(
                mock_state
                    .requests
                    .iter()
                    .any(|(method, path)| method == "POST" && path == "/agent/events")
            );
        }
        runtime.stop().unwrap();
        drop(server);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_quarantines_rejected_event_batch_and_continues() {
        let dir = temp_config_dir();
        let mock = MockState {
            events_status: 400,
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);
        let runtime = EndpointRuntime::new(dir.clone());
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy: disabled_policy(),
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(wait_until(Duration::from_secs(5), || runtime
            .status()
            .connected));

        runtime.ingest_network_activity(vec![NetworkActivity {
            occurred_at_ms: 1_700_000_003_000,
            kind: NetworkActivityKind::Request,
            method: Some("GET".to_string()),
            url: Some("https://rejected.example/a".to_string()),
            domain: "rejected.example".to_string(),
            status: Some(200),
            bytes_sent: 1,
            bytes_received: 2,
            elapsed_ms: 1.0,
            ok: true,
            error: None,
        }]);
        assert!(
            wait_until(Duration::from_secs(5), || {
                let status = runtime.status();
                status.events_queued == 1
                    && status.events_sent == 0
                    && status.spool_pending == 0
                    && status
                        .last_error
                        .as_deref()
                        .is_some_and(|message| message.contains("INVALID_AGENT_EVENTS"))
            }),
            "rejected batch was not quarantined: {:?}",
            runtime.status()
        );
        let quarantine = dir.join("spool").join("quarantine");
        assert!(
            fs::read_dir(&quarantine)
                .map(|mut entries| entries.next().is_some())
                .unwrap_or(false),
            "quarantine directory is empty"
        );

        server.state().events_status = 200;
        runtime.ingest_network_activity(vec![NetworkActivity {
            occurred_at_ms: 1_700_000_004_000,
            kind: NetworkActivityKind::Request,
            method: Some("POST".to_string()),
            url: Some("https://accepted.example/b".to_string()),
            domain: "accepted.example".to_string(),
            status: Some(201),
            bytes_sent: 3,
            bytes_received: 4,
            elapsed_ms: 2.0,
            ok: true,
            error: None,
        }]);
        assert!(
            wait_until(Duration::from_secs(5), || {
                let status = runtime.status();
                status.events_queued == 2
                    && status.events_sent == 1
                    && status.spool_pending == 0
                    && status.last_error.is_none()
            }),
            "accepted event was blocked by rejected batch: {:?}",
            runtime.status()
        );
        {
            let mock_state = server.state();
            assert_eq!(mock_state.events.len(), 1);
            assert_eq!(mock_state.events[0]["domain"], "accepted.example");
        }
        runtime.stop().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn network_ingest_honors_policy_and_orders_events_newest_first() {
        let dir = temp_config_dir();
        let runtime = EndpointRuntime::new(dir.clone());
        let mut policy = disabled_policy();
        policy.internet_tracking_enabled = false;
        let config = EndpointConfig {
            server_url: String::new(),
            enrollment_token: String::new(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.ingest_network_activity(vec![NetworkActivity {
            occurred_at_ms: 1_700_000_001_000,
            kind: NetworkActivityKind::Dns,
            method: None,
            url: None,
            domain: "ignored.example".to_string(),
            status: None,
            bytes_sent: 0,
            bytes_received: 0,
            elapsed_ms: 1.0,
            ok: true,
            error: None,
        }]);
        assert!(runtime.recent_events().is_empty());

        let mut config = runtime.config();
        config.policy.internet_tracking_enabled = true;
        runtime.update_config(config).unwrap();
        runtime.ingest_network_activity(vec![
            NetworkActivity {
                occurred_at_ms: 1_700_000_002_000,
                kind: NetworkActivityKind::Request,
                method: Some("POST".to_string()),
                url: Some("https://api.example/v1".to_string()),
                domain: "api.example".to_string(),
                status: Some(201),
                bytes_sent: 12,
                bytes_received: 34,
                elapsed_ms: 8.0,
                ok: true,
                error: None,
            },
            NetworkActivity {
                occurred_at_ms: 1_700_000_001_000,
                kind: NetworkActivityKind::Dns,
                method: None,
                url: None,
                domain: "api.example".to_string(),
                status: None,
                bytes_sent: 0,
                bytes_received: 0,
                elapsed_ms: 1.0,
                ok: true,
                error: None,
            },
        ]);
        let events = runtime.recent_events();
        assert_eq!(events.len(), 2);
        assert_eq!(
            events[0].occurred_at,
            clock::from_unix_millis(1_700_000_002_000).unwrap()
        );
        assert_eq!(
            events[1].occurred_at,
            clock::from_unix_millis(1_700_000_001_000).unwrap()
        );
        assert_eq!(events[0].kind, EventKind::Network);
        assert!(events[0].summary.contains("POST api.example (201)"));
        assert_eq!(events[1].summary, "DNS 查询：api.example");
        let status = runtime.status();
        assert_eq!(status.events_queued, 0);
        assert_eq!(status.spool_pending, 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_config_normalizes_validates_and_persists() {
        let dir = temp_config_dir();
        let runtime = EndpointRuntime::new(dir.clone());
        let initial_uid = runtime.config().device_uid;
        assert!(runtime.status().last_error.is_none());

        let invalid = EndpointConfig {
            device_uid: " ".to_string(),
            server_url: "ftp://bad".to_string(),
            ..EndpointConfig::default()
        };
        assert!(matches!(
            runtime.update_config(invalid),
            Err(EndpointError::InvalidConfig(_))
        ));
        assert_eq!(runtime.config().device_uid, initial_uid);
        assert!(!dir.join("endpoint-config.json").exists());

        let messy = EndpointConfig {
            device_uid: String::new(),
            device_name: "  办公室终端  ".to_string(),
            server_url: "  http://127.0.0.1:9999/  ".to_string(),
            enrollment_token: "  token  ".to_string(),
            enabled: true,
            auto_launch: false,
            silent_start: true,
            background_mode: false,
            policy: EndpointPolicy {
                activity_interval_secs: 1,
                recording_frame_interval_secs: 999,
                domain_policy_enabled: true,
                blocked_domains: vec![
                    " HTTPS://Example.COM:8443/path ".to_string(),
                    "example.com".to_string(),
                    "bad domain".to_string(),
                ],
                allowed_domains: vec!["*.Allowed.Example.".to_string()],
                sensitive_extensions: vec![
                    ".DOCX".to_string(),
                    " docx ".to_string(),
                    String::new(),
                ],
                ..EndpointPolicy::default()
            },
        };
        let saved = runtime.update_config(messy).unwrap();
        assert_eq!(saved.device_uid, initial_uid);
        assert_eq!(saved.device_name, "办公室终端");
        assert_eq!(saved.server_url, "http://127.0.0.1:9999");
        assert_eq!(saved.enrollment_token, "token");
        assert_eq!(saved.policy.activity_interval_secs, 5);
        assert_eq!(saved.policy.recording_frame_interval_secs, 120);
        assert_eq!(
            saved.policy.blocked_domains,
            vec!["example.com".to_string()]
        );
        assert_eq!(
            saved.policy.allowed_domains,
            vec!["*.allowed.example".to_string()]
        );
        assert_eq!(saved.policy.sensitive_extensions, vec!["docx".to_string()]);

        let reopened = EndpointRuntime::new(dir.clone());
        assert_eq!(reopened.config(), saved);
        assert!(reopened.status().last_error.is_none());

        fs::write(dir.join("endpoint-config.json"), b"{not-json").unwrap();
        let broken = EndpointRuntime::new(dir.clone());
        let status = broken.status();
        assert!(
            status
                .last_error
                .as_deref()
                .is_some_and(|message| message.contains("failed to load endpoint config"))
        );
        assert!(!broken.config().device_uid.is_empty());
        assert!(broken.config().validate().is_ok());

        let bad = EndpointConfig {
            server_url: "ftp://example.com".to_string(),
            ..EndpointConfig::default()
        };
        let bytes = serde_json::to_vec(&bad).unwrap();
        fs::write(dir.join("endpoint-config.json"), bytes).unwrap();
        let invalid_loaded = EndpointRuntime::new(dir.clone());
        assert!(
            invalid_loaded
                .status()
                .last_error
                .as_deref()
                .is_some_and(|message| message.contains("invalid endpoint config"))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_config_restarts_running_worker() {
        let dir = temp_config_dir();
        let server = MockServer::start_ephemeral(MockState::default());
        let runtime = EndpointRuntime::new(dir.clone());
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy: disabled_policy(),
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(wait_until(Duration::from_secs(5), || {
            let state = server.state();
            !state.heartbeat_requests.is_empty() && runtime.status().connected
        }));
        let heartbeats_before = server.state().heartbeat_requests.len();
        let current = runtime.config();
        runtime.update_config(current).unwrap();
        assert!(runtime.is_running());
        assert!(
            wait_until(Duration::from_secs(5), || {
                server.state().heartbeat_requests.len() > heartbeats_before
                    && runtime.status().connected
            }),
            "worker was not restarted after config update"
        );
        runtime.start().unwrap();
        assert!(runtime.is_running());
        runtime.stop().unwrap();
        assert!(!runtime.is_running());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_domain_access_records_events_and_respects_allowlist() {
        let dir = temp_config_dir();
        let runtime = EndpointRuntime::new(dir.clone());
        let policy = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["blocked.example".to_string()],
            ..EndpointPolicy::default()
        }
        .normalize();
        let config = EndpointConfig {
            server_url: String::new(),
            enrollment_token: String::new(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        assert!(!runtime.is_running());

        assert!(
            runtime
                .check_domain_access("allowed.example", "request", None)
                .is_ok()
        );
        assert!(runtime.recent_events().is_empty());

        let blocked = runtime
            .check_domain_access(
                "Sub.Blocked.Example.",
                "request",
                Some("https://sub.blocked.example/path"),
            )
            .unwrap_err();
        assert_eq!(blocked.host, "sub.blocked.example");
        assert_eq!(blocked.rule.as_deref(), Some("blocked.example"));
        assert_eq!(blocked.reason, "blocked");
        assert_eq!(
            blocked.message,
            "已阻断域名访问：sub.blocked.example（规则：blocked.example）"
        );
        assert_eq!(blocked.to_string(), blocked.message);
        let events = runtime.recent_events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].kind, EventKind::Network);
        assert_eq!(events[0].severity, Some(Severity::Warning));
        assert_eq!(events[0].app_name, None);
        assert_eq!(events[0].window_title, None);
        assert_eq!(events[0].domain.as_deref(), Some("sub.blocked.example"));
        assert_eq!(
            events[0].url.as_deref(),
            Some("https://sub.blocked.example/path")
        );
        assert_eq!(events[0].summary, blocked.message);
        assert_eq!(events[0].details["action"], "blocked");
        assert_eq!(events[0].details["source"], "request");
        assert_eq!(events[0].details["host"], "sub.blocked.example");
        assert_eq!(events[0].details["rule"], "blocked.example");
        assert_eq!(events[0].details["reason"], "blocked");
        assert_eq!(events[0].details["url"], "https://sub.blocked.example/path");
        assert_eq!(runtime.status().spool_pending, 0);

        let mut config = runtime.config();
        config.policy.blocked_domains.clear();
        config.policy.allowed_domains = vec!["allowed.example".to_string()];
        runtime.update_config(config).unwrap();
        assert!(
            runtime
                .check_domain_access("api.allowed.example", "dns", None)
                .is_ok()
        );
        let not_allowed = runtime
            .check_domain_access("other.example", "dialer", Some("https://other.example/"))
            .unwrap_err();
        assert_eq!(not_allowed.host, "other.example");
        assert_eq!(not_allowed.rule, None);
        assert_eq!(not_allowed.reason, "not_allowed");
        assert_eq!(not_allowed.message, "访问域名不在允许列表内：other.example");
        let events = runtime.recent_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].summary, not_allowed.message);
        assert_eq!(events[0].details["action"], "blocked");
        assert_eq!(events[0].details["source"], "dialer");
        assert_eq!(events[0].details["rule"], serde_json::Value::Null);
        assert_eq!(events[0].details["reason"], "not_allowed");
        assert_eq!(events[0].details["url"], "https://other.example/");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_domain_access_prefers_registration_policy_and_spools_offline() {
        let dir = temp_config_dir();
        let runtime = EndpointRuntime::new(dir.clone());
        let config_policy = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["config-blocked.example".to_string()],
            ..EndpointPolicy::default()
        }
        .normalize();
        let config = EndpointConfig {
            server_url: String::new(),
            enrollment_token: String::new(),
            policy: config_policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        drop(runtime);

        let server_policy = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["server-blocked.example".to_string()],
            ..EndpointPolicy::default()
        }
        .normalize();
        persist_registration(
            &dir,
            &RegistrationState {
                device_id: "device-offline".to_string(),
                device_code: "SB-OFFLIN".to_string(),
                device_token: "c".repeat(64),
                device_number: None,
                binding: EndpointBinding::default(),
                policy: Some(server_policy),
                policy_revision: 2,
                last_remote_message: None,
            },
        )
        .unwrap();

        let runtime = EndpointRuntime::new(dir.clone());
        assert!(runtime.status().registered);
        assert!(!runtime.is_running());
        assert!(
            runtime
                .check_domain_access("config-blocked.example", "request", None)
                .is_ok()
        );
        let blocked = runtime
            .check_domain_access("server-blocked.example", "dns", None)
            .unwrap_err();
        assert_eq!(blocked.reason, "blocked");
        let status = runtime.status();
        assert_eq!(status.events_queued, 1);
        assert_eq!(status.spool_pending, 1);
        assert_eq!(status.recent_events.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_domain_access_uploads_event_through_running_worker() {
        let dir = temp_config_dir();
        let policy = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["blocked.example".to_string()],
            ..disabled_policy()
        }
        .normalize();
        let mock = MockState {
            policy: serde_json::to_value(&policy).unwrap(),
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);
        let runtime = EndpointRuntime::new(dir.clone());
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(
            wait_until(Duration::from_secs(5), || runtime.status().connected),
            "worker did not connect: {:?}",
            runtime.status()
        );
        let blocked = runtime
            .check_domain_access(
                "blocked.example",
                "http",
                Some("https://blocked.example/data"),
            )
            .unwrap_err();
        assert_eq!(blocked.reason, "blocked");
        assert!(
            wait_until(Duration::from_secs(5), || {
                let status = runtime.status();
                status.events_sent == 1 && status.spool_pending == 0
            }),
            "blocked event was not uploaded: {:?}",
            runtime.status()
        );
        let status = runtime.status();
        assert_eq!(status.events_queued, 1);
        {
            let mock_state = server.state();
            assert_eq!(mock_state.events.len(), 1);
            let event = &mock_state.events[0];
            assert_eq!(event["kind"], "network");
            assert_eq!(event["severity"], "warning");
            assert_eq!(event["domain"], "blocked.example");
            assert_eq!(
                event["summary"],
                "已阻断域名访问：blocked.example（规则：blocked.example）"
            );
            assert_eq!(event["details"]["action"], "blocked");
            assert_eq!(event["details"]["source"], "http");
            assert_eq!(event["details"]["rule"], "blocked.example");
            assert_eq!(event["details"]["reason"], "blocked");
            assert_eq!(event["details"]["url"], "https://blocked.example/data");
        }
        runtime.stop().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_reports_blocked_browser_domain_from_foreground() {
        let dir = temp_config_dir();
        let policy = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["bank.example".to_string()],
            ..disabled_policy()
        }
        .normalize();
        let mock = MockState {
            policy: serde_json::to_value(&policy).unwrap(),
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);
        let runtime = EndpointRuntime::new(dir.clone());
        runtime.set_foreground_for_test(Arc::new(|| {
            Ok(crate::activity::ForegroundActivity {
                app_name: "Google Chrome".to_string(),
                window_title: "https://login.bank.example/signin".to_string(),
                pid: Some(77),
                process_name: Some("Google Chrome".to_string()),
            })
        }));
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(
            wait_until(Duration::from_secs(6), || {
                let mock_state = server.state();
                mock_state
                    .events
                    .iter()
                    .any(|event| event["details"]["action"] == "blocked_domain_detected")
            }),
            "blocked browser event was not uploaded: {:?}",
            server.state().events
        );
        let events = server.state().events.clone();
        let event = events
            .iter()
            .find(|event| event["details"]["action"] == "blocked_domain_detected")
            .expect("blocked browser event");
        assert_eq!(event["kind"], "network");
        assert_eq!(event["severity"], "warning");
        assert_eq!(event["domain"], "login.bank.example");
        assert_eq!(
            event["summary"],
            "浏览器访问命中域名阻断策略：login.bank.example"
        );
        assert_eq!(event["details"]["source"], "browser");
        assert_eq!(event["details"]["rule"], "bank.example");
        assert_eq!(event["details"]["app"], "Google Chrome");
        runtime.stop().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_uploads_injected_browser_history_events_and_persists_cursor() {
        let dir = temp_config_dir();
        let history_db = dir.join("history-source").join("Default").join("History");
        fs::create_dir_all(history_db.parent().unwrap()).unwrap();
        {
            let connection = rusqlite::Connection::open(&history_db).unwrap();
            connection
                .execute_batch(
                    "CREATE TABLE urls (id INTEGER PRIMARY KEY, url TEXT NOT NULL, title TEXT);\
                     CREATE TABLE visits (id INTEGER PRIMARY KEY, url INTEGER NOT NULL, \
                     visit_time INTEGER NOT NULL, transition INTEGER, visit_duration INTEGER);",
                )
                .unwrap();
            connection
                .execute(
                    "INSERT INTO urls (id, url, title) \
                     VALUES (1, 'https://Example.com/from-history', 'History Title')",
                    [],
                )
                .unwrap();
            let visit_time = 1_700_000_000_000_i64 * 1_000 + 11_644_473_600_000_000;
            connection
                .execute(
                    "INSERT INTO visits (id, url, visit_time, transition, visit_duration) \
                     VALUES (42, 1, ?1, 0, ?2)",
                    rusqlite::params![visit_time, 3_000_000_i64],
                )
                .unwrap();
        }
        let policy = disabled_policy();
        let mock = MockState {
            policy: serde_json::to_value(&policy).unwrap(),
            ..MockState::default()
        };
        let server = MockServer::start_ephemeral(mock);
        let runtime = EndpointRuntime::new(dir.clone());
        runtime.set_browser_history_sources_for_test(vec![BrowserDatabase {
            browser: "Google Chrome".to_string(),
            profile: "Default".to_string(),
            path: history_db,
            kind: BrowserDatabaseKind::Chromium,
        }]);
        let config = EndpointConfig {
            server_url: server.url(),
            enrollment_token: "enroll".to_string(),
            policy,
            ..EndpointConfig::default()
        };
        runtime.update_config(config).unwrap();
        runtime.start().unwrap();
        assert!(
            wait_until(Duration::from_secs(6), || {
                let status = runtime.status();
                let state = server.state();
                status.events_sent >= 1
                    && state
                        .events
                        .iter()
                        .any(|event| event["details"]["source"] == "browser_history")
            }),
            "browser history events were not uploaded: {:?}",
            server.state().events
        );
        let events = server.state().events.clone();
        let history_events: Vec<&serde_json::Value> = events
            .iter()
            .filter(|event| event["details"]["source"] == "browser_history")
            .collect();
        assert_eq!(history_events.len(), 1);
        let event = history_events[0];
        assert_eq!(event["kind"], "network");
        assert_eq!(event["severity"], "info");
        assert_eq!(event["appName"], "Google Chrome");
        assert_eq!(event["windowTitle"], "History Title");
        assert_eq!(event["url"], "https://Example.com/from-history");
        assert_eq!(event["domain"], "example.com");
        assert_eq!(event["summary"], "浏览网站：example.com - History Title");
        assert_eq!(event["details"]["source"], "browser_history");
        assert_eq!(event["details"]["browser"], "Google Chrome");
        assert_eq!(event["details"]["profile"], "Default");
        assert_eq!(event["details"]["visitId"], 42);
        assert_eq!(event["details"]["visitedAtMs"], 1_700_000_000_000_i64);
        assert_eq!(event["details"]["durationSecs"], 3);
        assert_eq!(event["details"]["transition"], "link");
        assert_eq!(event["eventId"].as_str().unwrap().len(), 64);
        let status = runtime.status();
        assert_eq!(status.permissions.browser_history, "granted");
        assert!(
            status.last_error.is_none(),
            "unexpected error: {:?}",
            status.last_error
        );
        assert!(dir.join("browser-history-cursor.json").is_file());
        assert!(
            server
                .state()
                .heartbeat_requests
                .iter()
                .all(|heartbeat| heartbeat["permissions"]["browserHistory"].is_string())
        );
        runtime.stop().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }
}
