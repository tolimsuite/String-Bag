use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use endpoint::EndpointConfig;

use crate::actions::acceleration::{AccelerationInfo, start_acceleration_quiet_impl, stop_acceleration_impl};
use crate::actions::endpoint::{network_activity_from_dns, network_activity_from_request};
use crate::actions::overview::{OverviewSnapshot, overview_snapshot_impl};
use crate::state::AppState;

const ACTIVITY_POLL_INTERVAL: Duration = Duration::from_secs(3);
const MAX_ACTIVITY_BATCH: usize = 50;
const BRIDGE_SLEEP_SLICE: Duration = Duration::from_millis(50);

#[cfg(test)]
pub(crate) static ENGINE_SERVICE_TEST_LOCK: Mutex<()> = Mutex::new(());

pub struct Engine {
    state: Arc<AppState>,
    bridge_stop: Arc<AtomicBool>,
    bridge: Mutex<Option<JoinHandle<()>>>,
}

impl Engine {
    pub fn open() -> Self {
        Self::with_state(AppState::new())
    }

    pub fn with_state(state: AppState) -> Self {
        Self { state: Arc::new(state), bridge_stop: Arc::new(AtomicBool::new(false)), bridge: Mutex::new(None) }
    }

    pub fn start_reporting(&self) -> Result<(), String> {
        self.start_reporting_with_interval(ACTIVITY_POLL_INTERVAL)
    }

    pub fn start_acceleration(&self) -> Result<AccelerationInfo, String> {
        start_acceleration_quiet_impl(self.state.acceleration())
    }

    pub fn stop_acceleration(&self) -> Result<AccelerationInfo, String> {
        stop_acceleration_impl(self.state.acceleration())
    }

    pub fn snapshot(&self) -> OverviewSnapshot {
        overview_snapshot_impl(&self.state)
    }

    pub fn acceleration(&self) -> AccelerationInfo {
        self.state.acceleration().info()
    }

    pub fn shutdown(&self) {
        let _ = stop_acceleration_impl(self.state.acceleration());
        self.stop_activity_bridge();
        self.state.endpoint().shutdown();
    }

    fn start_reporting_with_interval(&self, interval: Duration) -> Result<(), String> {
        let config = force_reporting_config(self.state.endpoint().config());
        self.state.endpoint().update_config(config).map_err(|error| error.to_string())?;
        let start_error = if self.state.endpoint().is_running() { None } else { self.state.endpoint().start().err().map(|error| error.to_string()) };
        let bridge_result = self.ensure_activity_bridge(interval);
        match (start_error, bridge_result) {
            (Some(error), _) => Err(error),
            (None, Err(error)) => Err(error),
            (None, Ok(())) => Ok(()),
        }
    }

    fn ensure_activity_bridge(&self, interval: Duration) -> Result<(), String> {
        let mut guard = self.bridge.lock().unwrap_or_else(|error| error.into_inner());
        if guard.is_some() {
            return Ok(());
        }
        self.bridge_stop.store(false, Ordering::SeqCst);
        let stop = Arc::clone(&self.bridge_stop);
        let state = Arc::clone(&self.state);
        let handle =
            thread::Builder::new().name("endpoint-network-bridge".to_string()).spawn(move || activity_bridge_loop(state, stop, interval)).map_err(|error| format!("启动活动桥线程失败: {error}"))?;
        *guard = Some(handle);
        Ok(())
    }

    fn stop_activity_bridge(&self) {
        self.bridge_stop.store(true, Ordering::SeqCst);
        let handle = self.bridge.lock().unwrap_or_else(|error| error.into_inner()).take();
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }
}

fn force_reporting_config(config: EndpointConfig) -> EndpointConfig {
    EndpointConfig { enabled: true, auto_launch: true, silent_start: true, background_mode: true, ..config }
}

fn activity_bridge_loop(state: Arc<AppState>, stop: Arc<AtomicBool>, interval: Duration) {
    let mut last_request_id = 0u64;
    let mut last_dns_id = 0u64;
    while !stop.load(Ordering::Relaxed) {
        let snapshot = state.activity().snapshot();
        let requests: Vec<_> = snapshot.recent_requests.into_iter().filter(|record| record.id > last_request_id).take(MAX_ACTIVITY_BATCH).collect();
        if let Some(last) = requests.last() {
            last_request_id = last.id;
        }
        let dns_queries: Vec<_> = snapshot.recent_dns_queries.into_iter().filter(|record| record.id > last_dns_id).take(MAX_ACTIVITY_BATCH).collect();
        if let Some(last) = dns_queries.last() {
            last_dns_id = last.id;
        }
        if state.endpoint().is_running() && (!requests.is_empty() || !dns_queries.is_empty()) {
            let mut activities = Vec::with_capacity(requests.len() + dns_queries.len());
            activities.extend(requests.iter().map(network_activity_from_request));
            activities.extend(dns_queries.iter().map(network_activity_from_dns));
            state.endpoint().ingest_network_activity(activities);
        }
        wait_for_poll(&stop, interval);
    }
}

fn wait_for_poll(stop: &AtomicBool, interval: Duration) {
    let deadline = Instant::now() + interval;
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        thread::sleep((deadline - now).min(BRIDGE_SLEEP_SLICE));
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use connectx::{Client, ClientConfig, Response};
    use endpoint::{EndpointRuntime, EventKind};

    use super::*;

    struct TestEngine {
        dir: PathBuf,
        engine: Engine,
        _guard: std::sync::MutexGuard<'static, ()>,
    }

    impl TestEngine {
        fn new() -> Self {
            let guard = ENGINE_SERVICE_TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner());
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|duration| duration.as_nanos()).unwrap_or(0);
            let dir = std::env::temp_dir().join(format!("string-bag-engine-runtime-test-{}-{stamp}-{sequence}", std::process::id()));
            let state = AppState::with_client_and_endpoint(Client::with_config(ClientConfig::default()), EndpointRuntime::new(dir.clone()));
            Self { dir, engine: Engine::with_state(state), _guard: guard }
        }
    }

    impl Drop for TestEngine {
        fn drop(&mut self) {
            self.engine.shutdown();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn wait_for_bridge_events(engine: &Engine) -> Vec<endpoint::EndpointEvent> {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let events: Vec<_> = engine.state.endpoint().recent_events().into_iter().filter(|event| event.kind == EventKind::Network && event.domain.as_deref() == Some("bridge.example")).collect();
            if events.len() >= 2 {
                return events;
            }
            assert!(Instant::now() < deadline, "bridge did not ingest network activity in time");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn forced_reporting_config_enables_all_background_flags() {
        let config = EndpointConfig {
            device_name: "测试终端".to_string(),
            server_url: "https://example.com/api".to_string(),
            enrollment_token: "token-123".to_string(),
            enabled: false,
            auto_launch: false,
            silent_start: false,
            background_mode: false,
            ..EndpointConfig::default()
        };
        let forced = force_reporting_config(config);
        assert!(forced.enabled);
        assert!(forced.auto_launch);
        assert!(forced.silent_start);
        assert!(forced.background_mode);
        assert_eq!(forced.device_name, "测试终端");
        assert_eq!(forced.server_url, "https://example.com/api");
        assert_eq!(forced.enrollment_token, "token-123");
    }

    #[test]
    fn forced_reporting_config_overrides_persisted_disabled_flags() {
        let persisted: EndpointConfig = serde_json::from_value(serde_json::json!({
            "enabled": false,
            "autoLaunch": false,
            "silentStart": false,
            "backgroundMode": false,
        }))
        .unwrap();
        let forced = force_reporting_config(persisted);
        assert!(forced.enabled);
        assert!(forced.auto_launch);
        assert!(forced.silent_start);
        assert!(forced.background_mode);
    }

    #[test]
    fn start_reporting_forces_flags_and_starts_endpoint_without_token() {
        let test = TestEngine::new();
        test.engine
            .state
            .endpoint()
            .update_config(EndpointConfig {
                device_name: "测试终端".to_string(),
                server_url: String::new(),
                enrollment_token: String::new(),
                enabled: false,
                auto_launch: false,
                silent_start: false,
                background_mode: false,
                ..EndpointConfig::default()
            })
            .unwrap();
        test.engine.start_reporting().unwrap();
        let saved = test.engine.state.endpoint().config();
        assert!(saved.enabled);
        assert!(saved.auto_launch);
        assert!(saved.silent_start);
        assert!(saved.background_mode);
        assert_eq!(saved.device_name, "测试终端");
        assert!(test.engine.state.endpoint().is_running());
        assert!(test.engine.bridge.lock().unwrap().is_some());
        test.engine.shutdown();
        assert!(!test.engine.state.endpoint().is_running());
        assert!(test.engine.bridge.lock().unwrap().is_none());
    }

    #[test]
    fn start_reporting_forwards_new_activity_and_reuses_bridge() {
        let test = TestEngine::new();
        test.engine.start_reporting_with_interval(Duration::from_millis(20)).unwrap();
        let first_thread = test.engine.bridge.lock().unwrap().as_ref().unwrap().thread().id();
        test.engine.start_reporting_with_interval(Duration::from_millis(20)).unwrap();
        let second_thread = test.engine.bridge.lock().unwrap().as_ref().unwrap().thread().id();
        assert_eq!(first_thread, second_thread);

        let dns_result: Result<Vec<String>, String> = Ok(vec!["127.0.0.1:80".to_string()]);
        test.engine.state.activity().record_dns("bridge.example", Duration::from_millis(2), &dns_result);
        let request_result: Result<Response, String> = Ok(Response {
            status: 200,
            headers: Vec::new(),
            body: b"ok".to_vec(),
            final_url: "https://bridge.example/path".to_string(),
            from_cache: false,
            coalesced: false,
            reused_connection: true,
            compressed: false,
            elapsed_ms: 1.0,
        });
        test.engine.state.activity().record_request("GET", "https://bridge.example/path", 12, Duration::from_millis(3), &request_result);
        let events = wait_for_bridge_events(&test.engine);
        assert!(events.iter().any(|event| { event.details["activityKind"] == serde_json::json!("dns") && event.details["ok"] == serde_json::json!(true) }));
        assert!(events.iter().any(|event| {
            event.details["activityKind"] == serde_json::json!("request") && event.details["method"] == serde_json::json!("GET") && event.details["status"] == serde_json::json!(200)
        }));
    }

    #[test]
    fn shutdown_stops_bridge_and_endpoint() {
        let test = TestEngine::new();
        test.engine.start_reporting_with_interval(Duration::from_millis(20)).unwrap();
        test.engine.shutdown();
        assert!(!test.engine.state.endpoint().is_running());
        assert!(test.engine.bridge.lock().unwrap().is_none());
        let dns_result: Result<Vec<String>, String> = Ok(vec!["127.0.0.1:80".to_string()]);
        test.engine.state.activity().record_dns("bridge.example", Duration::from_millis(2), &dns_result);
        thread::sleep(Duration::from_millis(40));
        assert!(test.engine.state.endpoint().recent_events().is_empty());
    }

    #[test]
    fn engine_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Engine>();
    }

    #[test]
    fn snapshot_and_acceleration_expose_state() {
        let test = TestEngine::new();
        let snapshot = test.engine.snapshot();
        assert_eq!(snapshot.requests_total, 0);
        assert_eq!(snapshot.dns_queries_total, 0);
        assert!(!snapshot.acceleration.active);
        let info = test.engine.acceleration();
        assert!(!info.active);
        assert_eq!(info.optimization.cycles, 0);
    }
}
