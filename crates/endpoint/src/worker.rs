use std::collections::{BTreeMap, HashMap};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::activity::{self, ActivityKey};
use crate::api::{
    AGENT_VERSION, AgentApi, CommandResultRequest, HeartbeatRequest, RegisterRequest,
    RemoteCommand, ScreenshotRecord,
};
use crate::browser_history::{self, BrowserHistoryMonitor, BrowserHistoryScan};
use crate::clock::now_rfc3339;
use crate::config::EndpointPolicy;
use crate::connections::{self, ConnectionTracker};
use crate::dlp;
use crate::domain;
use crate::error::EndpointError;
use crate::model::{EndpointEvent, EventKind, RemoteMessage, Severity};
use crate::processes;
use crate::runtime::{
    ErrorSource, RegistrationState, RuntimeState, effective_policy, lock_state,
    persist_registration, record_event, record_events,
};
use crate::screen::{CaptureFn, CapturedFrame, MAX_SCREENSHOT_BYTES};
use crate::spool::{EVENT_BATCH_LIMIT, Spool};
use crate::storage::truncate_text;
use crate::watchers::{self, Debouncer, MonitorWatcher};

const CLIPBOARD_BLOCK_TEXT: &str = "[String-Bag 已阻止敏感内容]";
const BROWSER_BLOCK_THROTTLE: Duration = Duration::from_secs(30);
const BROWSER_HISTORY_BATCH_PER_DATABASE: usize = 500;
const BROWSER_HISTORY_GLOBAL_BATCH: usize = 1_000;
const BROWSER_HISTORY_INTERVAL: Duration = Duration::from_secs(20);
const BROWSER_HISTORY_CATCHUP_INTERVAL: Duration = Duration::from_secs(2);
const BROWSER_HISTORY_WARNING_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const COLLECTOR_ERROR_THROTTLE: Duration = Duration::from_secs(60);
const CONNECTION_POLL_INTERVAL: Duration = Duration::from_secs(20);

pub(crate) struct WaitSignal {
    pending: Mutex<bool>,
    condvar: Condvar,
}

impl WaitSignal {
    pub(crate) fn new() -> Self {
        Self {
            pending: Mutex::new(false),
            condvar: Condvar::new(),
        }
    }

    pub(crate) fn notify(&self) {
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *pending = true;
        self.condvar.notify_all();
    }

    pub(crate) fn wait(&self, duration: Duration, stop: &AtomicBool) -> bool {
        let deadline = Instant::now() + duration;
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        loop {
            if *pending {
                *pending = false;
                return true;
            }
            if stop.load(Ordering::Acquire) {
                return false;
            }
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            let remaining = deadline.saturating_duration_since(now);
            let (guard, timeout) = self
                .condvar
                .wait_timeout(pending, remaining)
                .unwrap_or_else(|error| error.into_inner());
            pending = guard;
            if timeout.timed_out() && !*pending {
                return false;
            }
        }
    }
}

pub(crate) struct WorkerContext {
    pub(crate) state: Arc<Mutex<RuntimeState>>,
    pub(crate) config_dir: PathBuf,
    pub(crate) spool: Arc<Spool>,
    pub(crate) capture: CaptureFn,
}

struct HostInfo {
    hostname: String,
    os: String,
    os_version: String,
    arch: String,
    agent_version: String,
}

impl HostInfo {
    fn collect() -> Self {
        let hostname = sysinfo::System::host_name()
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "localhost".to_string());
        let os_version = sysinfo::System::long_os_version()
            .ok()
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        Self {
            hostname: truncate_text(&hostname, 255),
            os: std::env::consts::OS.to_string(),
            os_version: truncate_text(&os_version, 128),
            arch: std::env::consts::ARCH.to_string(),
            agent_version: AGENT_VERSION.to_string(),
        }
    }
}

pub(crate) fn run_worker(context: WorkerContext, stop: Arc<AtomicBool>, wake: Arc<WaitSignal>) {
    let mut worker = Worker::new(context, stop, wake);
    worker.run();
}

struct Worker {
    state: Arc<Mutex<RuntimeState>>,
    config_dir: PathBuf,
    spool: Arc<Spool>,
    capture: CaptureFn,
    stop: Arc<AtomicBool>,
    wake: Arc<WaitSignal>,
    host: HostInfo,
    api: Option<AgentApi>,
    next_register: Instant,
    register_backoff: Duration,
    next_heartbeat: Instant,
    next_control: Instant,
    next_upload: Instant,
    upload_backoff: Duration,
    last_activity_key: Option<ActivityKey>,
    last_activity_at: Option<Instant>,
    activity_error_at: Option<Instant>,
    next_activity: Instant,
    next_process: Instant,
    next_browser_history: Instant,
    browser_history: BrowserHistoryMonitor,
    browser_history_error_at: Option<Instant>,
    browser_history_warning_at: HashMap<PathBuf, Instant>,
    next_connections: Instant,
    connections: ConnectionTracker,
    connection_error_at: Option<Instant>,
    browser_block_emitted: HashMap<(String, String), Instant>,
    browser_probe_key: Option<ActivityKey>,
    browser_probe_url: Option<(String, Option<String>)>,
    next_recording: Instant,
    was_recording: bool,
    auto_recording_id: Option<String>,
    policy_recording_seen: Option<bool>,
    policy_recording_suppressed: bool,
    next_clipboard: Instant,
    clipboard: Option<arboard::Clipboard>,
    clipboard_last_hash: Option<String>,
    clipboard_error_at: Option<Instant>,
    file_watch: MonitorWatcher,
    file_watch_retry: Instant,
    removable_watch: MonitorWatcher,
    removable_roots_desired: Vec<PathBuf>,
    removable_scan_next: Instant,
    removable_watch_retry: Instant,
    debouncer: Debouncer,
    capture_error_at: Option<Instant>,
    watcher_error_at: Option<Instant>,
}

impl Worker {
    fn new(context: WorkerContext, stop: Arc<AtomicBool>, wake: Arc<WaitSignal>) -> Self {
        let server_url = {
            let state = lock_state(&context.state);
            state.config.server_url.clone()
        };
        let api = if server_url.is_empty() {
            None
        } else {
            match AgentApi::new(&server_url) {
                Ok(api) => Some(api),
                Err(error) => {
                    let mut state = lock_state(&context.state);
                    state.set_error(ErrorSource::Network, error.message("HTTP client"));
                    None
                }
            }
        };
        let now = Instant::now();
        let browser_history = BrowserHistoryMonitor::new(context.config_dir.clone());
        Self {
            state: context.state,
            config_dir: context.config_dir,
            spool: context.spool,
            capture: context.capture,
            stop,
            wake,
            host: HostInfo::collect(),
            api,
            next_register: now,
            register_backoff: Duration::from_secs(1),
            next_heartbeat: now,
            next_control: now,
            next_upload: now,
            upload_backoff: Duration::from_secs(1),
            last_activity_key: None,
            last_activity_at: None,
            activity_error_at: None,
            next_activity: now,
            next_process: now,
            next_browser_history: now,
            browser_history,
            browser_history_error_at: None,
            browser_history_warning_at: HashMap::new(),
            next_connections: now,
            connections: ConnectionTracker::new(),
            connection_error_at: None,
            browser_block_emitted: HashMap::new(),
            browser_probe_key: None,
            browser_probe_url: None,
            next_recording: now,
            was_recording: false,
            auto_recording_id: None,
            policy_recording_seen: None,
            policy_recording_suppressed: false,
            next_clipboard: now,
            clipboard: None,
            clipboard_last_hash: None,
            clipboard_error_at: None,
            file_watch: MonitorWatcher::new(),
            file_watch_retry: now,
            removable_watch: MonitorWatcher::new(),
            removable_roots_desired: Vec::new(),
            removable_scan_next: now,
            removable_watch_retry: now,
            debouncer: Debouncer::new(Duration::from_secs(30)),
            capture_error_at: None,
            watcher_error_at: None,
        }
    }

    fn run(&mut self) {
        while !self.stop.load(Ordering::Acquire) {
            let now = Instant::now();
            self.tick_network(now);
            if self.stop.load(Ordering::Acquire) {
                break;
            }
            let collector_result =
                std::panic::catch_unwind(AssertUnwindSafe(|| self.tick_collectors(now)));
            if collector_result.is_err() {
                let mut state = lock_state(&self.state);
                state.set_error(ErrorSource::Collector, "collector task panicked");
            }
            if self.stop.load(Ordering::Acquire) {
                break;
            }
            let deadline = self.next_deadline();
            let wait = deadline.saturating_duration_since(Instant::now());
            let notified = self.wake.wait(wait, &self.stop);
            if self.stop.load(Ordering::Acquire) {
                break;
            }
            if notified {
                self.next_upload = Instant::now();
            }
        }
    }

    fn next_deadline(&self) -> Instant {
        let (config, registered, policy, recording) = {
            let state = lock_state(&self.state);
            (
                state.config.clone(),
                state.registration.is_registered(),
                effective_policy(&state),
                state.recording,
            )
        };
        let mut deadline = Instant::now() + Duration::from_millis(500);
        if self.api.is_some() && !config.server_url.is_empty() {
            if registered {
                deadline = deadline
                    .min(self.next_heartbeat)
                    .min(self.next_control)
                    .min(self.next_upload);
            } else if !config.enrollment_token.is_empty() {
                deadline = deadline.min(self.next_register);
            }
        }
        if config.enabled && policy.capture_enabled {
            if policy.activity_enabled
                || policy.communication_tracking_enabled
                || policy.internet_tracking_enabled
                || policy.domain_policy_enabled
            {
                deadline = deadline.min(self.next_activity);
            }
            if policy.process_tracking_enabled {
                deadline = deadline.min(self.next_process);
            }
            if policy.internet_tracking_enabled {
                deadline = deadline
                    .min(self.next_browser_history)
                    .min(self.next_connections);
            }
            if recording {
                deadline = deadline.min(self.next_recording);
            }
            if policy.dlp_enabled {
                if policy.clipboard_dlp_enabled {
                    deadline = deadline.min(self.next_clipboard);
                }
                deadline = deadline.min(self.removable_scan_next);
            }
        }
        deadline
    }

    fn tick_network(&mut self, now: Instant) {
        if self.api.is_none() {
            return;
        }
        if self.stop.load(Ordering::Acquire) {
            return;
        }
        self.tick_register(now);
        if self.stop.load(Ordering::Acquire) {
            return;
        }
        self.tick_heartbeat(now);
        if self.stop.load(Ordering::Acquire) {
            return;
        }
        self.tick_control(now);
        if self.stop.load(Ordering::Acquire) {
            return;
        }
        self.tick_upload(now);
    }

    fn tick_register(&mut self, now: Instant) {
        if now < self.next_register {
            return;
        }
        let (config, registered) = {
            let state = lock_state(&self.state);
            (state.config.clone(), state.registration.is_registered())
        };
        if registered || config.server_url.is_empty() || config.enrollment_token.is_empty() {
            return;
        }
        let request = RegisterRequest {
            enrollment_token: config.enrollment_token,
            device_uid: config.device_uid,
            hostname: self.host.hostname.clone(),
            os: self.host.os.clone(),
            os_version: self.host.os_version.clone(),
            arch: self.host.arch.clone(),
            agent_version: self.host.agent_version.clone(),
        };
        let outcome = match &self.api {
            Some(api) => api.register(&request),
            None => return,
        };
        match outcome {
            Ok(response) => {
                let registration = {
                    let mut state = lock_state(&self.state);
                    let message = state.registration.last_remote_message.clone();
                    state.registration = RegistrationState {
                        device_id: response.device_id,
                        device_code: response.device_code,
                        device_token: response.device_token,
                        device_number: response.device_number,
                        binding: response.binding,
                        policy: Some(response.policy),
                        policy_revision: response.policy_revision,
                        last_remote_message: message,
                    };
                    state.clear_error(ErrorSource::Network);
                    state.registration.clone()
                };
                self.save_registration(&registration);
                self.register_backoff = Duration::from_secs(1);
                let current = Instant::now();
                self.next_heartbeat = current;
                self.next_control = current;
                self.next_upload = current;
            }
            Err(error) => {
                let message = error.message("register");
                let delay = self.register_backoff;
                self.register_backoff = (delay * 2).min(Duration::from_secs(30));
                self.next_register = Instant::now() + delay;
                let mut state = lock_state(&self.state);
                state.set_error(ErrorSource::Network, message);
            }
        }
    }

    fn tick_heartbeat(&mut self, now: Instant) {
        if now < self.next_heartbeat {
            return;
        }
        let local_ip = local_ip();
        let prepared = {
            let state = lock_state(&self.state);
            if !state.registration.is_registered() {
                None
            } else {
                let policy = effective_policy(&state);
                let capture_enabled = state.config.enabled && policy.capture_enabled;
                let mut permissions = BTreeMap::new();
                permissions.insert("screen".to_string(), state.permissions.screen.clone());
                permissions.insert("clipboard".to_string(), state.permissions.clipboard.clone());
                permissions.insert(
                    "accessibility".to_string(),
                    state.permissions.accessibility.clone(),
                );
                permissions.insert(
                    "browserHistory".to_string(),
                    state.permissions.browser_history.clone(),
                );
                let request = HeartbeatRequest {
                    agent_version: self.host.agent_version.clone(),
                    hostname: self.host.hostname.clone(),
                    os: self.host.os.clone(),
                    os_version: self.host.os_version.clone(),
                    arch: self.host.arch.clone(),
                    status: if capture_enabled {
                        "active".to_string()
                    } else {
                        "paused".to_string()
                    },
                    local_ip: local_ip.clone(),
                    current_app: state.current_app.clone(),
                    current_window: state.current_window_title.clone(),
                    current_url: state.current_url.clone(),
                    capture_enabled,
                    screen_recording: state.recording,
                    spool_pending: u32::try_from(state.spool_pending).unwrap_or(u32::MAX),
                    permissions,
                };
                Some((state.registration.device_token.clone(), request))
            }
        };
        let Some((token, request)) = prepared else {
            return;
        };
        let outcome = match &self.api {
            Some(api) => api.heartbeat(&token, &request),
            None => return,
        };
        match outcome {
            Ok(()) => {
                let timestamp = now_rfc3339();
                let mut state = lock_state(&self.state);
                state.last_heartbeat_at = Some(timestamp.clone());
                state.last_sync_at = Some(timestamp);
                state.last_connected_at = Some(Instant::now());
                state.clear_error(ErrorSource::Network);
            }
            Err(error) if error.is_unauthorized() => {
                self.handle_unauthorized("heartbeat");
            }
            Err(error) => {
                let mut state = lock_state(&self.state);
                state.set_error(ErrorSource::Network, error.message("heartbeat"));
            }
        }
        self.next_heartbeat = Instant::now() + Duration::from_secs(15);
    }

    fn tick_control(&mut self, now: Instant) {
        if now < self.next_control {
            return;
        }
        let token = {
            let state = lock_state(&self.state);
            if state.registration.is_registered() {
                Some(state.registration.device_token.clone())
            } else {
                None
            }
        };
        let Some(token) = token else {
            return;
        };
        let outcome = match &self.api {
            Some(api) => api.control(&token),
            None => return,
        };
        match outcome {
            Ok(response) => {
                let timestamp = now_rfc3339();
                let commands = response.commands;
                let (registration, changed) = {
                    let mut state = lock_state(&self.state);
                    let previous = state.registration.clone();
                    let updated = RegistrationState {
                        device_id: response.device.id,
                        device_code: response.device.device_code,
                        device_token: previous.device_token.clone(),
                        device_number: response.device.device_number,
                        binding: response.binding,
                        policy: Some(response.policy),
                        policy_revision: response.policy_revision,
                        last_remote_message: previous.last_remote_message.clone(),
                    };
                    let changed = updated != previous;
                    state.registration = updated;
                    state.last_sync_at = Some(timestamp);
                    state.last_connected_at = Some(Instant::now());
                    state.clear_error(ErrorSource::Network);
                    (state.registration.clone(), changed)
                };
                if changed {
                    self.save_registration(&registration);
                }
                for command in commands {
                    if self.stop.load(Ordering::Acquire) {
                        break;
                    }
                    self.handle_command(command);
                }
            }
            Err(error) if error.is_unauthorized() => {
                self.handle_unauthorized("control");
            }
            Err(error) => {
                let mut state = lock_state(&self.state);
                state.set_error(ErrorSource::Network, error.message("control"));
            }
        }
        self.next_control = Instant::now() + Duration::from_secs(10);
    }

    fn handle_unauthorized(&mut self, context: &str) {
        let registration = {
            let mut state = lock_state(&self.state);
            let message = state.registration.last_remote_message.clone();
            state.registration = RegistrationState {
                last_remote_message: message,
                ..RegistrationState::default()
            };
            state.last_connected_at = None;
            state.set_error(
                ErrorSource::Network,
                format!("{context}: device token rejected (HTTP 401); registration cleared"),
            );
            state.registration.clone()
        };
        self.save_registration(&registration);
        self.next_register = Instant::now();
        self.register_backoff = Duration::from_secs(1);
    }

    fn save_registration(&self, registration: &RegistrationState) {
        match persist_registration(&self.config_dir, registration) {
            Ok(()) => {
                let mut state = lock_state(&self.state);
                state.clear_error(ErrorSource::Storage);
            }
            Err(error) => {
                let mut state = lock_state(&self.state);
                state.set_error(
                    ErrorSource::Storage,
                    format!("persist registration: {error}"),
                );
            }
        }
    }

    fn tick_upload(&mut self, now: Instant) {
        if now < self.next_upload {
            return;
        }
        let token = {
            let state = lock_state(&self.state);
            if state.registration.is_registered() {
                Some(state.registration.device_token.clone())
            } else {
                None
            }
        };
        if self.api.is_none() {
            self.next_upload = Instant::now() + Duration::from_secs(5);
            return;
        }
        let Some(token) = token else {
            self.next_upload = Instant::now() + Duration::from_secs(5);
            return;
        };
        let mut requests = 0_usize;
        let mut made_progress = false;
        loop {
            if self.stop.load(Ordering::Acquire) || requests >= 20 {
                break;
            }
            let batch = match self.spool.create_event_batch(EVENT_BATCH_LIMIT) {
                Ok(Some(batch)) => batch,
                Ok(None) => break,
                Err(error) => {
                    let mut state = lock_state(&self.state);
                    state.set_error(ErrorSource::Storage, format!("spool events: {error}"));
                    self.next_upload = Instant::now() + Duration::from_secs(5);
                    return;
                }
            };
            let count = batch.batch.events.len();
            let outcome = match &self.api {
                Some(api) => api.post_events(&token, &batch.batch),
                None => break,
            };
            requests += 1;
            match outcome {
                Ok(()) => {
                    let remove_result = self.spool.remove_batch(&batch.path);
                    let pending = self.spool.pending_count();
                    {
                        let mut state = lock_state(&self.state);
                        state.events_sent = state.events_sent.saturating_add(count as u64);
                        state.last_sync_at = Some(now_rfc3339());
                        state.clear_error(ErrorSource::Network);
                        match pending {
                            Ok(pending) => state.spool_pending = pending,
                            Err(error) => {
                                state.set_error(ErrorSource::Storage, error.to_string());
                            }
                        }
                        if let Err(error) = remove_result {
                            state.set_error(
                                ErrorSource::Storage,
                                format!("remove uploaded event batch: {error}"),
                            );
                        }
                    }
                    self.upload_backoff = Duration::from_secs(1);
                    made_progress = true;
                }
                Err(error) if error.is_unauthorized() => {
                    self.handle_unauthorized("events upload");
                    return;
                }
                Err(error) if error.is_rejected() => {
                    let quarantine_result = self.spool.quarantine_batch(&batch.path);
                    self.refresh_spool_after_reject("events upload", &error, quarantine_result);
                    made_progress = true;
                }
                Err(error) => {
                    let mut state = lock_state(&self.state);
                    state.set_error(ErrorSource::Network, error.message("events upload"));
                    let delay = self.upload_backoff;
                    self.upload_backoff = (delay * 2).min(Duration::from_secs(5));
                    self.next_upload = Instant::now() + delay;
                    return;
                }
            }
        }
        loop {
            if self.stop.load(Ordering::Acquire) || requests >= 40 {
                break;
            }
            let item = match self.spool.next_screenshot() {
                Ok(Some(item)) => item,
                Ok(None) => break,
                Err(error) => {
                    let mut state = lock_state(&self.state);
                    state.set_error(ErrorSource::Storage, format!("spool screenshots: {error}"));
                    self.next_upload = Instant::now() + Duration::from_secs(5);
                    return;
                }
            };
            let bytes = match self.spool.read_screenshot_bytes(&item) {
                Ok(bytes) => bytes,
                Err(error) => {
                    let quarantine_result = self.spool.quarantine_screenshot(&item);
                    let mut state = lock_state(&self.state);
                    state.set_error(ErrorSource::Storage, error.to_string());
                    if let Err(quarantine_error) = quarantine_result {
                        state.set_error(ErrorSource::Storage, quarantine_error.to_string());
                    }
                    self.refresh_spool_pending_locked(&mut state);
                    continue;
                }
            };
            if bytes.len() > MAX_SCREENSHOT_BYTES {
                let quarantine_result = self.spool.quarantine_screenshot(&item);
                let mut state = lock_state(&self.state);
                state.set_error(
                    ErrorSource::Storage,
                    format!(
                        "screenshot {} exceeds {MAX_SCREENSHOT_BYTES} bytes and was dropped",
                        item.meta.frame_id
                    ),
                );
                if let Err(error) = quarantine_result {
                    state.set_error(ErrorSource::Storage, error.to_string());
                }
                self.refresh_spool_pending_locked(&mut state);
                continue;
            }
            let mut upload = item.meta.clone();
            upload.data_base64 = Some(BASE64_STANDARD.encode(&bytes));
            let outcome = match &self.api {
                Some(api) => api.post_screenshot(&token, &upload),
                None => break,
            };
            requests += 1;
            match outcome {
                Ok(()) => {
                    let remove_result = self.spool.remove_screenshot(&item);
                    let pending = self.spool.pending_count();
                    {
                        let mut state = lock_state(&self.state);
                        state.screenshots_sent = state.screenshots_sent.saturating_add(1);
                        state.last_sync_at = Some(now_rfc3339());
                        state.clear_error(ErrorSource::Network);
                        match pending {
                            Ok(pending) => state.spool_pending = pending,
                            Err(error) => {
                                state.set_error(ErrorSource::Storage, error.to_string());
                            }
                        }
                        if let Err(error) = remove_result {
                            state.set_error(
                                ErrorSource::Storage,
                                format!("remove uploaded screenshot: {error}"),
                            );
                        }
                    }
                    self.upload_backoff = Duration::from_secs(1);
                    made_progress = true;
                }
                Err(error) if error.is_unauthorized() => {
                    self.handle_unauthorized("screenshot upload");
                    return;
                }
                Err(error) if error.is_rejected() => {
                    let quarantine_result = self.spool.quarantine_screenshot(&item);
                    self.refresh_spool_after_reject("screenshot upload", &error, quarantine_result);
                    made_progress = true;
                }
                Err(error) => {
                    let mut state = lock_state(&self.state);
                    state.set_error(ErrorSource::Network, error.message("screenshot upload"));
                    let delay = self.upload_backoff;
                    self.upload_backoff = (delay * 2).min(Duration::from_secs(5));
                    self.next_upload = Instant::now() + delay;
                    return;
                }
            }
        }
        if made_progress {
            self.upload_backoff = Duration::from_secs(1);
        }
        let pending = self.spool.pending_count();
        {
            let mut state = lock_state(&self.state);
            match pending {
                Ok(pending) => state.spool_pending = pending,
                Err(error) => state.set_error(ErrorSource::Storage, error.to_string()),
            }
        }
        if requests >= 20 && !self.stop.load(Ordering::Acquire) {
            self.next_upload = Instant::now();
        } else {
            self.next_upload = Instant::now() + Duration::from_secs(5);
        }
    }

    fn refresh_spool_after_reject(
        &self,
        context: &str,
        error: &crate::api::ApiError,
        quarantine_result: Result<(), EndpointError>,
    ) {
        let pending = self.spool.pending_count();
        let mut state = lock_state(&self.state);
        state.set_error(ErrorSource::Network, error.message(context));
        match pending {
            Ok(pending) => state.spool_pending = pending,
            Err(pending_error) => {
                state.set_error(ErrorSource::Storage, pending_error.to_string());
            }
        }
        if let Err(quarantine_error) = quarantine_result {
            state.set_error(ErrorSource::Storage, quarantine_error.to_string());
        }
    }

    fn refresh_spool_pending_locked(&self, state: &mut RuntimeState) {
        match self.spool.pending_count() {
            Ok(pending) => state.spool_pending = pending,
            Err(error) => state.set_error(ErrorSource::Storage, error.to_string()),
        }
    }

    fn tick_collectors(&mut self, now: Instant) {
        let policy = {
            let state = lock_state(&self.state);
            if state.config.enabled {
                Some(effective_policy(&state))
            } else {
                None
            }
        };
        let Some(policy) = policy.filter(|policy| policy.capture_enabled) else {
            self.pause_collectors(now);
            return;
        };

        self.sync_recording_state(&policy);

        if policy.activity_enabled
            || policy.communication_tracking_enabled
            || policy.internet_tracking_enabled
            || policy.domain_policy_enabled
        {
            if now >= self.next_activity {
                self.poll_foreground(&policy, now);
                self.next_activity = Instant::now() + Duration::from_millis(1500);
            }
        } else {
            self.next_activity = now;
        }

        if policy.process_tracking_enabled {
            if now >= self.next_process {
                self.poll_processes();
                let interval = policy
                    .activity_interval_secs
                    .saturating_mul(6)
                    .clamp(30, 600);
                self.next_process = Instant::now() + Duration::from_secs(interval);
            }
        } else {
            self.next_process = now;
        }

        if policy.internet_tracking_enabled {
            self.tick_browser_history(now);
            self.tick_connections(now);
        } else {
            self.next_browser_history = now;
            self.next_connections = now;
        }

        self.tick_recording(now, &policy);

        if policy.dlp_enabled {
            if policy.clipboard_dlp_enabled {
                if now >= self.next_clipboard {
                    self.poll_clipboard(&policy);
                    self.next_clipboard = Instant::now() + Duration::from_secs(1);
                }
            } else {
                self.next_clipboard = now;
            }
            self.tick_file_watcher(&policy, now);
            self.tick_removable(&policy, now);
        } else {
            self.next_clipboard = now;
            self.file_watch.clear();
            self.removable_watch.clear();
            self.removable_roots_desired.clear();
            self.removable_scan_next = now;
        }
    }

    fn pause_collectors(&mut self, now: Instant) {
        self.file_watch.clear();
        self.removable_watch.clear();
        self.removable_roots_desired.clear();
        self.next_activity = now;
        self.next_process = now;
        self.next_browser_history = now;
        self.next_connections = now;
        self.next_recording = now;
        self.next_clipboard = now;
        self.removable_scan_next = now;
        self.was_recording = false;
        if let Some(auto_id) = self.auto_recording_id.take() {
            let mut state = lock_state(&self.state);
            if state.recording_id.as_deref() == Some(auto_id.as_str()) {
                state.recording = false;
                state.recording_id = None;
            }
        }
    }

    fn sync_recording_state(&mut self, policy: &EndpointPolicy) {
        let policy_enabled = policy.screen_recording_enabled;
        let previous = self.policy_recording_seen.replace(policy_enabled);
        if policy_enabled && previous == Some(false) {
            self.policy_recording_suppressed = false;
        }
        if policy_enabled && !self.policy_recording_suppressed {
            let needs_start = {
                let state = lock_state(&self.state);
                !state.recording || state.recording_id.is_none()
            };
            if needs_start {
                let recording_id = Uuid::new_v4().to_string();
                {
                    let mut state = lock_state(&self.state);
                    state.recording = true;
                    state.recording_id = Some(recording_id.clone());
                }
                self.auto_recording_id = Some(recording_id);
                self.was_recording = false;
            }
        } else if !policy_enabled && let Some(auto_id) = self.auto_recording_id.take() {
            let mut state = lock_state(&self.state);
            if state.recording_id.as_deref() == Some(auto_id.as_str()) {
                state.recording = false;
                state.recording_id = None;
            }
            self.was_recording = false;
        }
    }

    fn poll_foreground(&mut self, policy: &EndpointPolicy, now: Instant) {
        let foreground = { lock_state(&self.state).foreground.clone() };
        let current = match foreground
            .map(|provider| provider())
            .unwrap_or_else(activity::current_foreground)
        {
            Ok(current) => current,
            Err(error) => {
                let should_record = policy.activity_enabled
                    && self
                        .activity_error_at
                        .map(|at| now.saturating_duration_since(at) >= Duration::from_secs(60))
                        .unwrap_or(true);
                if should_record {
                    let mut state = lock_state(&self.state);
                    state.set_error(
                        ErrorSource::Activity,
                        format!("foreground activity unavailable: {error}"),
                    );
                    self.activity_error_at = Some(now);
                }
                return;
            }
        };
        let key = current.key();
        let window_changed = self.last_activity_key.as_ref() != Some(&key);
        let browser = activity::is_browser_app(&current.app_name);
        let mut url_info = activity::extract_http_url(&current.window_title);
        if browser && policy.domain_policy_enabled && url_info.is_none() {
            if self.browser_probe_key.as_ref() == Some(&key) {
                url_info = self.browser_probe_url.clone();
            } else {
                let probed = browser_app_url(&current.app_name);
                self.browser_probe_key = Some(key.clone());
                self.browser_probe_url = probed.clone();
                url_info = probed;
            }
        }
        let title_option = (!current.window_title.is_empty()).then(|| current.window_title.clone());
        let url_option = url_info.as_ref().map(|(url, _)| url.clone());
        {
            let mut state = lock_state(&self.state);
            state.current_app = Some(current.app_name.clone());
            state.current_window_title = title_option;
            state.current_url = url_option;
            state.clear_error(ErrorSource::Activity);
        }
        if browser
            && policy.domain_policy_enabled
            && let Some((url, Some(host))) = url_info.as_ref()
            && let Err(block) = domain::evaluate_domain_access(policy, host)
        {
            self.record_blocked_browser_domain(&current, url, &block, now);
        }
        if !window_changed {
            return;
        }
        let duration_secs = self
            .last_activity_at
            .map(|at| now.saturating_duration_since(at).as_secs())
            .filter(|secs| *secs > 0);
        self.last_activity_key = Some(key);
        self.last_activity_at = Some(now);
        let summary = current.summary();
        let details = match duration_secs {
            Some(secs) => json!({ "durationSecs": secs }),
            None => json!({}),
        };
        if policy.activity_enabled {
            let event = activity_event(
                EventKind::Activity,
                &current,
                &summary,
                details.clone(),
                None,
                None,
            );
            self.record(event);
        }
        if policy.communication_tracking_enabled
            && activity::is_communication_app(&current.app_name)
        {
            let event = activity_event(
                EventKind::Communication,
                &current,
                &summary,
                json!({}),
                None,
                None,
            );
            self.record(event);
        }
        if policy.internet_tracking_enabled && browser {
            let (url, domain) = match url_info {
                Some((url, domain)) => (Some(url), domain),
                None => (None, None),
            };
            let event = activity_event(
                EventKind::Network,
                &current,
                &summary,
                json!({ "browser": true }),
                url,
                domain,
            );
            self.record(event);
        }
    }

    fn poll_processes(&mut self) {
        match processes::collect_process_snapshot() {
            Ok((summary, details)) => {
                let event = EndpointEvent {
                    event_id: Uuid::new_v4().to_string(),
                    kind: EventKind::Process,
                    occurred_at: now_rfc3339(),
                    app_name: None,
                    window_title: None,
                    url: None,
                    domain: None,
                    pid: None,
                    process_name: None,
                    file_path: None,
                    severity: Some(Severity::Info),
                    summary: truncate_text(&summary, 512),
                    details,
                };
                self.record(event);
                let mut state = lock_state(&self.state);
                state.clear_error(ErrorSource::Collector);
            }
            Err(error) => {
                let mut state = lock_state(&self.state);
                state.set_error(ErrorSource::Collector, format!("process snapshot: {error}"));
            }
        }
    }

    fn tick_browser_history(&mut self, now: Instant) {
        if now < self.next_browser_history {
            return;
        }
        let (registered, sources) = {
            let state = lock_state(&self.state);
            (
                state.registration.is_registered(),
                state.browser_history_sources.clone(),
            )
        };
        if !registered {
            self.next_browser_history = Instant::now() + Duration::from_secs(5);
            return;
        }
        let databases = sources.unwrap_or_else(browser_history::discover_browser_databases);
        let scan = self.browser_history.scan(
            &databases,
            BROWSER_HISTORY_BATCH_PER_DATABASE,
            BROWSER_HISTORY_GLOBAL_BATCH,
        );
        match scan {
            Ok(scan) => {
                let BrowserHistoryScan {
                    events,
                    has_more,
                    permission_status,
                    permission_denied,
                    errors,
                } = scan;
                {
                    let mut state = lock_state(&self.state);
                    state.permissions.browser_history = permission_status;
                }
                if !events.is_empty() {
                    record_events(&self.state, &self.spool, events);
                    self.next_upload = Instant::now();
                }
                for denied in permission_denied {
                    if should_emit_history_warning(
                        &mut self.browser_history_warning_at,
                        &denied.path,
                        now,
                        BROWSER_HISTORY_WARNING_INTERVAL,
                    ) {
                        let event = denied.warning_event(now_rfc3339());
                        self.record(event);
                    }
                }
                if errors.is_empty() {
                    if self.browser_history_error_at.take().is_some() {
                        let mut state = lock_state(&self.state);
                        if state.last_error_source == Some(ErrorSource::Collector)
                            && state
                                .last_error
                                .as_deref()
                                .is_some_and(|message| message.starts_with("browser history:"))
                        {
                            state.clear_error(ErrorSource::Collector);
                        }
                    }
                } else {
                    self.record_browser_history_error(errors.join("; "), now);
                }
                if let Err(error) = self.browser_history.persist_cursors() {
                    let mut state = lock_state(&self.state);
                    state.set_error(
                        ErrorSource::Storage,
                        format!("persist browser history cursor: {error}"),
                    );
                }
                self.next_browser_history = Instant::now()
                    + if has_more {
                        BROWSER_HISTORY_CATCHUP_INTERVAL
                    } else {
                        BROWSER_HISTORY_INTERVAL
                    };
            }
            Err(error) => {
                self.record_browser_history_error(error.to_string(), now);
                self.next_browser_history = Instant::now() + BROWSER_HISTORY_INTERVAL;
            }
        }
    }

    fn record_browser_history_error(&mut self, message: String, now: Instant) {
        let should_record = self
            .browser_history_error_at
            .map(|at| now.saturating_duration_since(at) >= COLLECTOR_ERROR_THROTTLE)
            .unwrap_or(true);
        if should_record {
            let mut state = lock_state(&self.state);
            state.set_error(
                ErrorSource::Collector,
                format!("browser history: {message}"),
            );
            self.browser_history_error_at = Some(now);
        }
    }

    fn tick_connections(&mut self, now: Instant) {
        if now < self.next_connections {
            return;
        }
        let (registered, enabled) = {
            let state = lock_state(&self.state);
            (
                state.registration.is_registered(),
                state.system_connections_enabled,
            )
        };
        if !enabled {
            self.next_connections = Instant::now() + CONNECTION_POLL_INTERVAL;
            return;
        }
        if !registered {
            self.next_connections = Instant::now() + Duration::from_secs(5);
            return;
        }
        match connections::collect_connections() {
            Ok(current) => {
                let new_connections = self.connections.update(current);
                if !new_connections.is_empty() {
                    let events: Vec<EndpointEvent> = new_connections
                        .iter()
                        .map(connections::connection_event)
                        .collect();
                    record_events(&self.state, &self.spool, events);
                    self.next_upload = Instant::now();
                }
                self.connection_error_at = None;
                let mut state = lock_state(&self.state);
                if state.last_error_source == Some(ErrorSource::Collector)
                    && state
                        .last_error
                        .as_deref()
                        .is_some_and(|message| message.starts_with("network connections:"))
                {
                    state.clear_error(ErrorSource::Collector);
                }
            }
            Err(error) => {
                let should_record = self
                    .connection_error_at
                    .map(|at| now.saturating_duration_since(at) >= COLLECTOR_ERROR_THROTTLE)
                    .unwrap_or(true);
                if should_record {
                    let mut state = lock_state(&self.state);
                    state.set_error(
                        ErrorSource::Collector,
                        format!("network connections: {error}"),
                    );
                    self.connection_error_at = Some(now);
                }
            }
        }
        self.next_connections = Instant::now() + CONNECTION_POLL_INTERVAL;
    }

    fn tick_recording(&mut self, now: Instant, policy: &EndpointPolicy) {
        let recording_id = {
            let state = lock_state(&self.state);
            if state.recording {
                state.recording_id.clone()
            } else {
                None
            }
        };
        let Some(recording_id) = recording_id else {
            self.was_recording = false;
            return;
        };
        if !self.was_recording || now >= self.next_recording {
            match self.capture_frame() {
                Ok(frame) => self.accept_recording_frame(&frame, recording_id),
                Err(error) => self.record_capture_error(&error, "recording frame"),
            }
            let interval = policy.recording_frame_interval_secs.clamp(2, 120);
            self.next_recording = Instant::now() + Duration::from_secs(interval);
            self.was_recording = true;
        }
    }

    fn capture_frame(&self) -> Result<CapturedFrame, EndpointError> {
        let capture = Arc::clone(&self.capture);
        match std::panic::catch_unwind(AssertUnwindSafe(|| capture())) {
            Ok(result) => result,
            Err(_) => Err(EndpointError::Capture(
                "screen capture panicked".to_string(),
            )),
        }
    }

    fn accept_recording_frame(&mut self, frame: &CapturedFrame, recording_id: String) {
        let registered = {
            let mut state = lock_state(&self.state);
            state.permissions.screen = "granted".to_string();
            state.clear_error(ErrorSource::Capture);
            state.registration.is_registered()
        };
        self.capture_error_at = None;
        if registered {
            let meta = ScreenshotRecord {
                frame_id: Uuid::new_v4().to_string(),
                captured_at: frame.captured_at.clone(),
                kind: "recording_frame".to_string(),
                recording_id: Some(recording_id),
                monitor: "primary".to_string(),
                width: frame.width,
                height: frame.height,
                mime_type: frame.mime_type.clone(),
                visual_hash: frame.visual_hash.clone(),
                data_base64: None,
            };
            match self.spool.persist_screenshot(&meta, &frame.bytes) {
                Ok(()) => {
                    let pending = self.spool.pending_count();
                    let mut state = lock_state(&self.state);
                    match pending {
                        Ok(pending) => {
                            state.spool_pending = pending;
                            state.clear_error(ErrorSource::Storage);
                        }
                        Err(error) => {
                            state.set_error(ErrorSource::Storage, error.to_string());
                        }
                    }
                }
                Err(error) => {
                    let mut state = lock_state(&self.state);
                    state.set_error(ErrorSource::Storage, format!("persist screenshot: {error}"));
                }
            }
            self.next_upload = Instant::now();
        }
    }

    fn record_capture_error(&mut self, error: &EndpointError, context: &str) {
        let detail = error.to_string();
        let permission_issue = is_permission_error(&detail) || cfg!(target_os = "macos");
        let should_record = self
            .capture_error_at
            .map(|at| at.elapsed() >= Duration::from_secs(30))
            .unwrap_or(true);
        let message = format!("{context}: {detail}");
        {
            let mut state = lock_state(&self.state);
            if permission_issue {
                state.permissions.screen = "missing".to_string();
            }
            if should_record {
                state.set_error(ErrorSource::Capture, message);
            }
        }
        if should_record {
            self.capture_error_at = Some(Instant::now());
        }
    }

    fn poll_clipboard(&mut self, policy: &EndpointPolicy) {
        if self.clipboard.is_none() {
            match arboard::Clipboard::new() {
                Ok(clipboard) => {
                    self.clipboard = Some(clipboard);
                    let mut state = lock_state(&self.state);
                    state.permissions.clipboard = "granted".to_string();
                }
                Err(error) => {
                    self.record_clipboard_error(format!("create clipboard handle: {error}"));
                    return;
                }
            }
        }
        let text_result = match self.clipboard.as_mut() {
            Some(clipboard) => clipboard.get_text(),
            None => return,
        };
        match text_result {
            Ok(text) => {
                {
                    let mut state = lock_state(&self.state);
                    state.permissions.clipboard = "granted".to_string();
                }
                self.process_clipboard_text(&text, policy);
            }
            Err(arboard::Error::ContentNotAvailable) => {
                let mut state = lock_state(&self.state);
                state.permissions.clipboard = "granted".to_string();
            }
            Err(error) => {
                self.record_clipboard_error(format!("read clipboard: {error}"));
            }
        }
    }

    fn record_clipboard_error(&mut self, message: String) {
        let should_record = self
            .clipboard_error_at
            .map(|at| at.elapsed() >= Duration::from_secs(60))
            .unwrap_or(true);
        if should_record {
            let mut state = lock_state(&self.state);
            state.set_error(ErrorSource::Collector, message);
            self.clipboard_error_at = Some(Instant::now());
        }
    }

    fn process_clipboard_text(&mut self, text: &str, policy: &EndpointPolicy) {
        let content_hash = sha256_hex(text.as_bytes());
        if self.clipboard_last_hash.as_deref() == Some(content_hash.as_str()) {
            return;
        }
        if text.trim().is_empty() {
            self.clipboard_last_hash = Some(content_hash);
            return;
        }
        let matches = dlp::detect_sensitive(text, &policy.sensitive_keywords);
        if matches.is_empty() {
            self.clipboard_last_hash = Some(content_hash);
            return;
        }
        let mut blocked = false;
        let mut block_error = None;
        if policy.block_sensitive_clipboard
            && let Some(clipboard) = self.clipboard.as_mut()
        {
            match clipboard.set_text(CLIPBOARD_BLOCK_TEXT) {
                Ok(()) => blocked = true,
                Err(error) => block_error = Some(error.to_string()),
            }
        }
        for item in matches {
            let mut details = serde_json::Map::new();
            details.insert("rule".to_string(), json!(item.rule));
            details.insert("source".to_string(), json!("clipboard"));
            details.insert("preview".to_string(), json!(item.preview));
            details.insert("blocked".to_string(), json!(blocked));
            if let Some(keyword) = &item.keyword {
                details.insert("keyword".to_string(), json!(keyword));
            }
            if let Some(token_type) = &item.token_type {
                details.insert("tokenType".to_string(), json!(token_type));
            }
            let event = EndpointEvent {
                event_id: Uuid::new_v4().to_string(),
                kind: EventKind::Dlp,
                occurred_at: now_rfc3339(),
                app_name: None,
                window_title: None,
                url: None,
                domain: None,
                pid: None,
                process_name: None,
                file_path: None,
                severity: Some(item.severity),
                summary: truncate_text(&format!("剪贴板检测到敏感内容：{}", item.rule), 512),
                details: Value::Object(details),
            };
            self.record(event);
        }
        self.clipboard_last_hash = Some(content_hash);
        if let Some(error) = block_error {
            let mut state = lock_state(&self.state);
            state.set_error(
                ErrorSource::Collector,
                format!("clipboard block failed: {error}"),
            );
        }
    }

    fn tick_file_watcher(&mut self, policy: &EndpointPolicy, now: Instant) {
        let roots = watchers::watched_roots(&policy.watched_directories);
        let roots_changed = roots.as_slice() != self.file_watch.requested_roots();
        if roots_changed {
            match self.file_watch.ensure(&roots) {
                Ok(()) => {
                    if !roots.is_empty() {
                        let mut state = lock_state(&self.state);
                        state.clear_error(ErrorSource::Watcher);
                    }
                }
                Err(error) => {
                    self.file_watch_retry = now + Duration::from_secs(30);
                    self.record_watcher_error(format!("file watcher unavailable: {error}"), now);
                }
            }
        } else if !self.file_watch.requested_roots().is_empty()
            && !self.file_watch.is_active()
            && now >= self.file_watch_retry
        {
            let requested = self.file_watch.requested_roots().to_vec();
            match self.file_watch.ensure(&requested) {
                Ok(()) => {
                    let mut state = lock_state(&self.state);
                    state.clear_error(ErrorSource::Watcher);
                }
                Err(error) => {
                    self.file_watch_retry = now + Duration::from_secs(30);
                    self.record_watcher_error(format!("file watcher unavailable: {error}"), now);
                }
            }
        }
        for result in self.file_watch.drain() {
            match result {
                Ok(event) => {
                    let Some(change) = watchers::classify_change(&event.kind) else {
                        continue;
                    };
                    let paths: Vec<PathBuf> = watchers::event_paths(&event, change)
                        .into_iter()
                        .map(PathBuf::from)
                        .collect();
                    for path in paths {
                        let Some(extension) = watchers::sensitive_extension_for_path(
                            &path,
                            &policy.sensitive_extensions,
                        ) else {
                            continue;
                        };
                        if !self.debouncer.should_emit(&path, now) {
                            continue;
                        }
                        let path_string = truncate_text(&path.to_string_lossy(), 2048);
                        let file_name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path_string.clone());
                        let event = EndpointEvent {
                            event_id: Uuid::new_v4().to_string(),
                            kind: EventKind::File,
                            occurred_at: now_rfc3339(),
                            app_name: None,
                            window_title: None,
                            url: None,
                            domain: None,
                            pid: None,
                            process_name: None,
                            file_path: Some(path_string),
                            severity: Some(Severity::Warning),
                            summary: truncate_text(
                                &format!("敏感文件变动：{}", truncate_text(&file_name, 200)),
                                512,
                            ),
                            details: json!({
                                "extension": extension,
                                "change": change,
                            }),
                        };
                        self.record(event);
                    }
                }
                Err(error) => {
                    self.record_watcher_error(format!("file watcher error: {error}"), now);
                }
            }
        }
    }

    fn tick_removable(&mut self, policy: &EndpointPolicy, now: Instant) {
        if now >= self.removable_scan_next {
            let roots = watchers::removable_mount_roots();
            self.removable_scan_next = now + Duration::from_secs(5);
            let roots_changed = roots != self.removable_roots_desired;
            if roots_changed {
                self.removable_roots_desired = roots;
                match self.removable_watch.ensure(&self.removable_roots_desired) {
                    Ok(()) => {
                        if !self.removable_roots_desired.is_empty() {
                            let mut state = lock_state(&self.state);
                            state.clear_error(ErrorSource::Watcher);
                        }
                    }
                    Err(error) => {
                        self.removable_watch_retry = now + Duration::from_secs(30);
                        self.record_watcher_error(
                            format!("removable storage watcher unavailable: {error}"),
                            now,
                        );
                    }
                }
            } else if !self.removable_roots_desired.is_empty()
                && !self.removable_watch.is_active()
                && now >= self.removable_watch_retry
            {
                let desired = self.removable_roots_desired.clone();
                match self.removable_watch.ensure(&desired) {
                    Ok(()) => {
                        let mut state = lock_state(&self.state);
                        state.clear_error(ErrorSource::Watcher);
                    }
                    Err(error) => {
                        self.removable_watch_retry = now + Duration::from_secs(30);
                        self.record_watcher_error(
                            format!("removable storage watcher unavailable: {error}"),
                            now,
                        );
                    }
                }
            }
        }
        for result in self.removable_watch.drain() {
            match result {
                Ok(event) => {
                    let Some(change) = watchers::classify_change(&event.kind) else {
                        continue;
                    };
                    if !matches!(change, "create" | "modify" | "rename") {
                        continue;
                    }
                    let paths: Vec<PathBuf> = watchers::event_paths(&event, change)
                        .into_iter()
                        .map(PathBuf::from)
                        .collect();
                    for path in paths {
                        let Some(extension) = watchers::sensitive_extension_for_path(
                            &path,
                            &policy.sensitive_extensions,
                        ) else {
                            continue;
                        };
                        if !self.debouncer.should_emit(&path, now) {
                            continue;
                        }
                        let path_string = truncate_text(&path.to_string_lossy(), 2048);
                        let file_name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path_string.clone());
                        let event = EndpointEvent {
                            event_id: Uuid::new_v4().to_string(),
                            kind: EventKind::Dlp,
                            occurred_at: now_rfc3339(),
                            app_name: None,
                            window_title: None,
                            url: None,
                            domain: None,
                            pid: None,
                            process_name: None,
                            file_path: Some(path_string.clone()),
                            severity: Some(Severity::Critical),
                            summary: truncate_text(
                                &format!(
                                    "检测到敏感文件写入可移动存储：{}",
                                    truncate_text(&file_name, 200)
                                ),
                                512,
                            ),
                            details: json!({
                                "rule": "removable_storage",
                                "path": path_string,
                                "extension": extension,
                            }),
                        };
                        self.record(event);
                    }
                }
                Err(error) => {
                    self.record_watcher_error(
                        format!("removable storage watcher error: {error}"),
                        now,
                    );
                }
            }
        }
    }

    fn record_watcher_error(&mut self, message: String, now: Instant) {
        let should_record = self
            .watcher_error_at
            .map(|at| now.saturating_duration_since(at) >= Duration::from_secs(30))
            .unwrap_or(true);
        if should_record {
            let mut state = lock_state(&self.state);
            state.set_error(ErrorSource::Watcher, message);
            self.watcher_error_at = Some(now);
        }
    }

    fn record(&mut self, event: EndpointEvent) {
        record_event(&self.state, &self.spool, event);
        self.next_upload = Instant::now();
    }

    fn record_blocked_browser_domain(
        &mut self,
        current: &activity::ForegroundActivity,
        url: &str,
        block: &domain::DomainBlock,
        now: Instant,
    ) {
        if !should_emit_browser_block(
            &mut self.browser_block_emitted,
            &current.app_name,
            &block.host,
            now,
        ) {
            return;
        }
        let event = blocked_browser_event(current, url, block);
        self.record(event);
    }

    fn handle_command(&mut self, command: RemoteCommand) {
        let command_id = command.id;
        match command.command_type.as_str() {
            "message" => {
                let text = command
                    .payload
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(|value| truncate_text(value, 1000));
                let Some(text) = text else {
                    self.report_command_result(
                        &command_id,
                        false,
                        json!({ "error": "message text is missing" }),
                    );
                    return;
                };
                let message = RemoteMessage {
                    id: command_id.clone(),
                    text: text.clone(),
                    received_at: now_rfc3339(),
                };
                let registration = {
                    let mut state = lock_state(&self.state);
                    state.registration.last_remote_message = Some(message);
                    state.registration.clone()
                };
                self.save_registration(&registration);
                let event = EndpointEvent {
                    event_id: Uuid::new_v4().to_string(),
                    kind: EventKind::System,
                    occurred_at: now_rfc3339(),
                    app_name: None,
                    window_title: None,
                    url: None,
                    domain: None,
                    pid: None,
                    process_name: None,
                    file_path: None,
                    severity: Some(Severity::Info),
                    summary: "收到远程协助消息".to_string(),
                    details: json!({
                        "messageId": command_id,
                        "text": text,
                    }),
                };
                self.record(event);
                self.report_command_result(&command_id, true, json!({ "messageId": command_id }));
            }
            "start_recording" => {
                let recording_id = Uuid::new_v4().to_string();
                {
                    let mut state = lock_state(&self.state);
                    state.recording = true;
                    state.recording_id = Some(recording_id.clone());
                }
                self.auto_recording_id = None;
                self.policy_recording_suppressed = false;
                self.was_recording = false;
                self.next_recording = Instant::now();
                self.report_command_result(
                    &command_id,
                    true,
                    json!({ "recordingId": recording_id }),
                );
            }
            "stop_recording" => {
                {
                    let mut state = lock_state(&self.state);
                    state.recording = false;
                    state.recording_id = None;
                }
                self.auto_recording_id = None;
                self.policy_recording_suppressed = true;
                self.was_recording = false;
                self.report_command_result(&command_id, true, json!({}));
            }
            _ => {
                self.report_command_result(
                    &command_id,
                    false,
                    json!({ "error": "unsupported command" }),
                );
            }
        }
    }

    fn report_command_result(&mut self, command_id: &str, succeeded: bool, result: Value) {
        let token = {
            let state = lock_state(&self.state);
            if state.registration.is_registered() {
                Some(state.registration.device_token.clone())
            } else {
                None
            }
        };
        let Some(token) = token else {
            return;
        };
        let request = CommandResultRequest {
            status: if succeeded {
                "succeeded".to_string()
            } else {
                "failed".to_string()
            },
            result,
        };
        let outcome = match &self.api {
            Some(api) => api.send_command_result(&token, command_id, &request),
            None => return,
        };
        match outcome {
            Ok(()) => {}
            Err(error) if error.is_unauthorized() => {
                self.handle_unauthorized("command result");
            }
            Err(error) => {
                let mut state = lock_state(&self.state);
                state.set_error(ErrorSource::Network, error.message("command result"));
            }
        }
    }
}

fn activity_event(
    kind: EventKind,
    current: &activity::ForegroundActivity,
    summary: &str,
    details: Value,
    url: Option<String>,
    domain: Option<String>,
) -> EndpointEvent {
    EndpointEvent {
        event_id: Uuid::new_v4().to_string(),
        kind,
        occurred_at: now_rfc3339(),
        app_name: Some(current.app_name.clone()),
        window_title: (!current.window_title.is_empty()).then(|| current.window_title.clone()),
        url,
        domain,
        pid: current.pid,
        process_name: current.process_name.clone(),
        file_path: None,
        severity: Some(Severity::Info),
        summary: truncate_text(summary, 512),
        details,
    }
}

fn browser_app_url(app: &str) -> Option<(String, Option<String>)> {
    parse_browser_url_output(&active_browser_url(app)?)
}

fn parse_browser_url_output(output: &str) -> Option<(String, Option<String>)> {
    activity::extract_http_url(output)
}

#[cfg(all(target_os = "macos", not(test)))]
const BROWSER_PROBE_TIMEOUT: Duration = Duration::from_millis(800);

#[cfg(all(target_os = "macos", not(test)))]
fn active_browser_url(app: &str) -> Option<String> {
    let script = macos_browser_script(app)?;
    run_osascript(script)
}

#[cfg(not(all(target_os = "macos", not(test))))]
fn active_browser_url(_app: &str) -> Option<String> {
    None
}

#[cfg(any(test, all(target_os = "macos", not(test))))]
fn macos_browser_script(app: &str) -> Option<&'static str> {
    let lower = app.trim().to_ascii_lowercase();
    if lower.contains("safari") {
        Some("tell application \"Safari\" to return URL of front document")
    } else if lower.contains("google chrome") || lower == "chrome" {
        Some("tell application \"Google Chrome\" to return URL of active tab of front window")
    } else if lower.contains("chromium") {
        Some("tell application \"Chromium\" to return URL of active tab of front window")
    } else if lower.contains("brave") {
        Some("tell application \"Brave Browser\" to return URL of active tab of front window")
    } else if lower.contains("microsoft edge") || lower == "edge" {
        Some("tell application \"Microsoft Edge\" to return URL of active tab of front window")
    } else if lower == "arc" || lower.starts_with("arc ") {
        Some("tell application \"Arc\" to return URL of active tab of front window")
    } else {
        None
    }
}

#[cfg(all(target_os = "macos", not(test)))]
fn run_osascript(script: &str) -> Option<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut child = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + BROWSER_PROBE_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let mut stdout = child.stdout.take()?;
                let mut output = Vec::new();
                stdout.read_to_end(&mut output).ok()?;
                let text = String::from_utf8_lossy(&output).trim().to_string();
                return (!text.is_empty()).then_some(text);
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn should_emit_history_warning(
    emitted: &mut HashMap<PathBuf, Instant>,
    path: &std::path::Path,
    now: Instant,
    interval: Duration,
) -> bool {
    emitted.retain(|_, at| now.saturating_duration_since(*at) < interval);
    if emitted.contains_key(path) {
        return false;
    }
    emitted.insert(path.to_path_buf(), now);
    true
}

fn should_emit_browser_block(
    emitted: &mut HashMap<(String, String), Instant>,
    app: &str,
    host: &str,
    now: Instant,
) -> bool {
    emitted.retain(|_, at| now.saturating_duration_since(*at) < BROWSER_BLOCK_THROTTLE);
    match emitted.entry((app.to_string(), host.to_string())) {
        std::collections::hash_map::Entry::Occupied(_) => false,
        std::collections::hash_map::Entry::Vacant(entry) => {
            entry.insert(now);
            true
        }
    }
}

fn blocked_browser_event(
    current: &activity::ForegroundActivity,
    url: &str,
    block: &domain::DomainBlock,
) -> EndpointEvent {
    let url = truncate_text(url.trim(), 1024);
    let summary = truncate_text(&format!("浏览器访问命中域名阻断策略：{}", block.host), 512);
    let details = json!({
        "action": "blocked_domain_detected",
        "source": "browser",
        "host": &block.host,
        "rule": block.rule.as_deref(),
        "reason": block.reason,
        "url": &url,
        "app": &current.app_name,
        "windowTitle": &current.window_title,
    });
    EndpointEvent {
        event_id: Uuid::new_v4().to_string(),
        kind: EventKind::Network,
        occurred_at: now_rfc3339(),
        app_name: Some(current.app_name.clone()),
        window_title: (!current.window_title.is_empty()).then(|| current.window_title.clone()),
        url: Some(url),
        domain: Some(block.host.clone()),
        pid: current.pid,
        process_name: current.process_name.clone(),
        file_path: None,
        severity: Some(Severity::Warning),
        summary,
        details,
    }
}

fn local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
}

fn is_permission_error(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    [
        "permission",
        "denied",
        "not authorized",
        "screen recording",
        "not allowed",
        "no access",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        output.push(HEX[usize::from(byte >> 4)] as char);
        output.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_http_urls_from_browser_probe_output() {
        let (url, domain) =
            parse_browser_url_output("https://example.com/path?q=1\n").expect("http url");
        assert_eq!(url, "https://example.com/path?q=1");
        assert_eq!(domain.as_deref(), Some("example.com"));
        let (url, domain) =
            parse_browser_url_output("http://LOCALHOST:8080/home").expect("localhost url");
        assert_eq!(url, "http://localhost:8080/home");
        assert_eq!(domain.as_deref(), Some("localhost"));
        assert!(parse_browser_url_output("").is_none());
        assert!(parse_browser_url_output("javascript:alert(1)").is_none());
        assert!(parse_browser_url_output("ftp://example.com/file").is_none());
        assert!(parse_browser_url_output("missing value").is_none());
    }

    #[test]
    fn maps_supported_browser_apps_to_apple_script() {
        for (app, expected) in [
            ("Safari", "Safari"),
            ("Google Chrome", "Google Chrome"),
            ("Chromium", "Chromium"),
            ("Brave Browser", "Brave Browser"),
            ("Microsoft Edge", "Microsoft Edge"),
            ("Arc", "Arc"),
        ] {
            let script = macos_browser_script(app).expect(app);
            assert!(script.contains(expected), "{app}: {script}");
        }
        assert!(macos_browser_script("Firefox").is_none());
        assert!(macos_browser_script("Finder").is_none());
    }

    #[test]
    fn browser_block_event_reports_blocked_domain_with_warning_details() {
        let policy = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["bank.example".to_string()],
            ..EndpointPolicy::default()
        }
        .normalize();
        let block = domain::evaluate_domain_access(&policy, "Login.Bank.Example.").unwrap_err();
        assert_eq!(block.reason, "blocked");
        let current = activity::ForegroundActivity {
            app_name: "Google Chrome".to_string(),
            window_title: "https://login.bank.example/signin - Google Chrome".to_string(),
            pid: Some(99),
            process_name: Some("Google Chrome".to_string()),
        };
        let event = blocked_browser_event(&current, "https://login.bank.example/signin", &block);
        assert_eq!(event.kind, EventKind::Network);
        assert_eq!(event.severity, Some(Severity::Warning));
        assert_eq!(event.app_name.as_deref(), Some("Google Chrome"));
        assert_eq!(
            event.window_title.as_deref(),
            Some("https://login.bank.example/signin - Google Chrome")
        );
        assert_eq!(
            event.url.as_deref(),
            Some("https://login.bank.example/signin")
        );
        assert_eq!(event.domain.as_deref(), Some("login.bank.example"));
        assert_eq!(event.pid, Some(99));
        assert_eq!(
            event.summary,
            "浏览器访问命中域名阻断策略：login.bank.example"
        );
        assert_eq!(event.details["action"], "blocked_domain_detected");
        assert_eq!(event.details["source"], "browser");
        assert_eq!(event.details["host"], "login.bank.example");
        assert_eq!(event.details["rule"], "bank.example");
        assert_eq!(event.details["reason"], "blocked");
        assert_eq!(event.details["url"], "https://login.bank.example/signin");
        assert_eq!(event.details["app"], "Google Chrome");
        assert_eq!(
            event.details["windowTitle"],
            "https://login.bank.example/signin - Google Chrome"
        );
    }

    #[test]
    fn browser_block_event_reports_not_allowed_domain_with_null_rule() {
        let policy = EndpointPolicy {
            domain_policy_enabled: true,
            allowed_domains: vec!["allowed.example".to_string()],
            ..EndpointPolicy::default()
        }
        .normalize();
        let block = domain::evaluate_domain_access(&policy, "other.example").unwrap_err();
        assert_eq!(block.reason, "not_allowed");
        let current = activity::ForegroundActivity {
            app_name: "Safari".to_string(),
            window_title: "https://other.example/".to_string(),
            pid: None,
            process_name: None,
        };
        let event = blocked_browser_event(&current, "https://other.example/", &block);
        assert_eq!(event.summary, "浏览器访问命中域名阻断策略：other.example");
        assert_eq!(event.details["rule"], Value::Null);
        assert_eq!(event.details["reason"], "not_allowed");
    }

    #[test]
    fn history_warning_throttle_limits_each_database_path_for_six_hours() {
        let mut emitted = HashMap::new();
        let now = Instant::now();
        let first_path = PathBuf::from("/tmp/history-a");
        let second_path = PathBuf::from("/tmp/history-b");
        let interval = Duration::from_secs(6 * 60 * 60);
        assert!(should_emit_history_warning(
            &mut emitted,
            &first_path,
            now,
            interval
        ));
        assert!(!should_emit_history_warning(
            &mut emitted,
            &first_path,
            now + Duration::from_secs(6 * 60 * 60 - 1),
            interval
        ));
        assert!(should_emit_history_warning(
            &mut emitted,
            &second_path,
            now + Duration::from_secs(10),
            interval
        ));
        assert!(should_emit_history_warning(
            &mut emitted,
            &first_path,
            now + Duration::from_secs(6 * 60 * 60),
            interval
        ));
    }

    #[test]
    fn browser_block_throttle_limits_same_app_and_host_for_30_seconds() {
        let mut emitted = HashMap::new();
        let now = Instant::now();
        assert!(should_emit_browser_block(
            &mut emitted,
            "Chrome",
            "blocked.example",
            now
        ));
        assert!(!should_emit_browser_block(
            &mut emitted,
            "Chrome",
            "blocked.example",
            now + Duration::from_secs(29)
        ));
        assert!(should_emit_browser_block(
            &mut emitted,
            "Safari",
            "blocked.example",
            now + Duration::from_secs(10)
        ));
        assert!(!should_emit_browser_block(
            &mut emitted,
            "Chrome",
            "blocked.example",
            now + Duration::from_secs(29)
        ));
        assert!(should_emit_browser_block(
            &mut emitted,
            "Chrome",
            "blocked.example",
            now + Duration::from_secs(30)
        ));
        assert!(should_emit_browser_block(
            &mut emitted,
            "Chrome",
            "other.example",
            now + Duration::from_secs(30)
        ));
    }
}
