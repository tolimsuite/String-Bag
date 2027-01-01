use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::Engine;
use crate::actions::overview::TrafficCounters;

pub const BOOST_SAMPLE_INTERVAL: Duration = Duration::from_millis(500);
pub const BOOST_HISTORY_POINTS: usize = 72;

const RATE_EMA_ALPHA: f64 = 0.25;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoostTelemetry {
    pub traffic_rate_bps: f64,
    pub download_rate_bps: f64,
    pub upload_rate_bps: f64,
    pub history: Vec<f64>,
    pub download_history: Vec<f64>,
    pub upload_history: Vec<f64>,
    pub rtt_ms: Option<f64>,
    pub cycles: u64,
    pub healthy: bool,
    pub pending_authorization: bool,
    pub benchmark_speedup_percent: Option<f64>,
    pub profile: Option<String>,
    pub optimization_start_failed: bool,
    pub reporting_failed: bool,
}

impl Default for BoostTelemetry {
    fn default() -> Self {
        Self {
            traffic_rate_bps: 0.0,
            download_rate_bps: 0.0,
            upload_rate_bps: 0.0,
            history: Vec::new(),
            download_history: Vec::new(),
            upload_history: Vec::new(),
            rtt_ms: None,
            cycles: 0,
            healthy: false,
            pending_authorization: false,
            benchmark_speedup_percent: None,
            profile: None,
            optimization_start_failed: false,
            reporting_failed: false,
        }
    }
}

struct BoostState {
    last_poll: Option<Instant>,
    last_traffic: Option<TrafficCounters>,
    ema_download_bps: Option<f64>,
    ema_upload_bps: Option<f64>,
    history: VecDeque<f64>,
    download_history: VecDeque<f64>,
    upload_history: VecDeque<f64>,
    telemetry: BoostTelemetry,
    stopped: bool,
}

pub struct BoostMonitor {
    engine: Arc<Engine>,
    state: Mutex<BoostState>,
}

impl BoostMonitor {
    pub fn start() -> Self {
        Self::with_engine(Engine::open())
    }

    pub fn with_engine(engine: Engine) -> Self {
        let engine = Arc::new(engine);
        let reporting_failed = engine.start_reporting().is_err();
        let optimization_start_failed = engine.start_acceleration().is_err();
        let acceleration = engine.acceleration();
        let optimization = &acceleration.optimization;
        let telemetry = BoostTelemetry {
            rtt_ms: optimization.rtt_ms,
            cycles: optimization.cycles,
            healthy: optimization.healthy,
            pending_authorization: acceleration.pending_authorization,
            benchmark_speedup_percent: optimization.benchmark.as_ref().map(|benchmark| benchmark.speedup_percent),
            profile: acceleration.profile,
            optimization_start_failed,
            reporting_failed,
            ..BoostTelemetry::default()
        };
        Self {
            engine,
            state: Mutex::new(BoostState {
                last_poll: None,
                last_traffic: None,
                ema_download_bps: None,
                ema_upload_bps: None,
                history: VecDeque::new(),
                download_history: VecDeque::new(),
                upload_history: VecDeque::new(),
                telemetry,
                stopped: false,
            }),
        }
    }

    pub fn poll(&self, now: Instant) {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if state.stopped {
            return;
        }
        if let Some(last) = state.last_poll
            && now.saturating_duration_since(last) < BOOST_SAMPLE_INTERVAL
        {
            return;
        }
        let elapsed = state.last_poll.map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        let snapshot = self.engine.snapshot();
        let rates = traffic_rates(state.last_traffic.as_ref(), snapshot.traffic.as_ref(), elapsed);
        let download = smooth_rate(state.ema_download_bps, rates.download_bps);
        let upload = smooth_rate(state.ema_upload_bps, rates.upload_bps);
        state.ema_download_bps = Some(download);
        state.ema_upload_bps = Some(upload);
        let total = download + upload;
        push_history(&mut state.download_history, download);
        push_history(&mut state.upload_history, upload);
        push_history(&mut state.history, total);
        state.last_poll = Some(now);
        let optimization_start_failed = state.telemetry.optimization_start_failed;
        let reporting_failed = state.telemetry.reporting_failed;
        let acceleration = &snapshot.acceleration;
        let optimization = &acceleration.optimization;
        state.telemetry = BoostTelemetry {
            traffic_rate_bps: total,
            download_rate_bps: download,
            upload_rate_bps: upload,
            history: state.history.iter().copied().collect(),
            download_history: state.download_history.iter().copied().collect(),
            upload_history: state.upload_history.iter().copied().collect(),
            rtt_ms: optimization.rtt_ms,
            cycles: optimization.cycles,
            healthy: optimization.healthy,
            pending_authorization: acceleration.pending_authorization,
            benchmark_speedup_percent: optimization.benchmark.as_ref().map(|benchmark| benchmark.speedup_percent),
            profile: acceleration.profile.clone(),
            optimization_start_failed,
            reporting_failed,
        };
        state.last_traffic = snapshot.traffic;
    }

    pub fn telemetry(&self) -> BoostTelemetry {
        let state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        state.telemetry.clone()
    }

    pub fn shutdown(&self) {
        {
            let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
            state.stopped = true;
        }
        self.engine.shutdown();
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TrafficRates {
    download_bps: f64,
    upload_bps: f64,
}

fn traffic_rates(previous: Option<&TrafficCounters>, current: Option<&TrafficCounters>, elapsed: Duration) -> TrafficRates {
    let zero = TrafficRates { download_bps: 0.0, upload_bps: 0.0 };
    let seconds = elapsed.as_secs_f64();
    let (Some(previous), Some(current)) = (previous, current) else {
        return zero;
    };
    if seconds <= 0.0 {
        return zero;
    }
    TrafficRates {
        download_bps: current.received_bytes.saturating_sub(previous.received_bytes) as f64 / seconds,
        upload_bps: current.transmitted_bytes.saturating_sub(previous.transmitted_bytes) as f64 / seconds,
    }
}

fn smooth_rate(previous: Option<f64>, sample: f64) -> f64 {
    match previous {
        Some(value) => value + RATE_EMA_ALPHA * (sample - value),
        None => sample,
    }
}

fn push_history(history: &mut VecDeque<f64>, value: f64) {
    history.push_back(value);
    while history.len() > BOOST_HISTORY_POINTS {
        history.pop_front();
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::MutexGuard;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use connectx::{Client, ClientConfig};
    use endpoint::EndpointRuntime;

    use super::*;
    use crate::runtime::ENGINE_SERVICE_TEST_LOCK;
    use crate::state::AppState;

    fn unique_temp_path(label: &str) -> PathBuf {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|duration| duration.as_nanos()).unwrap_or(0);
        std::env::temp_dir().join(format!("string-bag-boost-{label}-{}-{stamp}-{sequence}", std::process::id()))
    }

    fn temp_engine(dir: PathBuf) -> Engine {
        let state = AppState::with_client_and_endpoint(Client::with_config(ClientConfig::default()), EndpointRuntime::new(dir));
        Engine::with_state(state)
    }

    struct TestMonitor {
        dir: PathBuf,
        monitor: BoostMonitor,
        _guard: MutexGuard<'static, ()>,
    }

    impl TestMonitor {
        fn new() -> Self {
            let guard = ENGINE_SERVICE_TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner());
            let dir = unique_temp_path("monitor");
            let monitor = BoostMonitor::with_engine(temp_engine(dir.clone()));
            Self { dir, monitor, _guard: guard }
        }
    }

    impl Drop for TestMonitor {
        fn drop(&mut self) {
            self.monitor.shutdown();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn counters(received_bytes: u64, transmitted_bytes: u64) -> TrafficCounters {
        TrafficCounters { received_bytes, transmitted_bytes }
    }

    #[test]
    fn traffic_rates_follow_counter_deltas_over_elapsed_time() {
        let previous = counters(1_000, 500);
        let current = counters(3_000, 1_500);
        let rates = traffic_rates(Some(&previous), Some(&current), Duration::from_secs(2));
        assert_eq!(rates, TrafficRates { download_bps: 1_000.0, upload_bps: 500.0 });
    }

    #[test]
    fn traffic_rates_are_zero_without_baseline_or_elapsed_time() {
        let previous = counters(1_000, 500);
        let current = counters(3_000, 1_500);
        let zero = TrafficRates { download_bps: 0.0, upload_bps: 0.0 };
        assert_eq!(traffic_rates(None, Some(&current), Duration::from_secs(1)), zero);
        assert_eq!(traffic_rates(Some(&previous), None, Duration::from_secs(1)), zero);
        assert_eq!(traffic_rates(Some(&previous), Some(&current), Duration::ZERO), zero);
        assert_eq!(traffic_rates(Some(&previous), Some(&current), Duration::from_secs_f64(0.0)), zero);
    }

    #[test]
    fn traffic_rates_do_not_spike_when_counters_reset() {
        let previous = counters(10_000, 9_000);
        let reset = counters(100, 50);
        let rates = traffic_rates(Some(&previous), Some(&reset), Duration::from_secs(1));
        assert_eq!(rates, TrafficRates { download_bps: 0.0, upload_bps: 0.0 });
    }

    #[test]
    fn smooth_rate_starts_at_first_sample_and_blends_later_samples() {
        assert_eq!(smooth_rate(None, 240.0), 240.0);
        let blended = smooth_rate(Some(100.0), 200.0);
        assert!((blended - 125.0).abs() < 1e-9, "blended: {blended}");
        let next = smooth_rate(Some(blended), 200.0);
        assert!((next - 143.75).abs() < 1e-9, "next: {next}");
        assert_eq!(smooth_rate(Some(50.0), 50.0), 50.0);
    }

    #[test]
    fn history_keeps_only_the_latest_72_points() {
        let mut history = VecDeque::new();
        for index in 0..100 {
            push_history(&mut history, index as f64);
        }
        assert_eq!(history.len(), BOOST_HISTORY_POINTS);
        assert_eq!(history.front().copied(), Some(28.0));
        assert_eq!(history.back().copied(), Some(99.0));
        assert_eq!(BOOST_HISTORY_POINTS, 72);
    }

    #[test]
    fn poll_samples_at_500ms_interval_and_fills_telemetry() {
        let test = TestMonitor::new();
        let initial = test.monitor.telemetry();
        assert!(!initial.optimization_start_failed);
        assert!(!initial.reporting_failed);
        assert_eq!(initial.history.len(), 0);

        let start = Instant::now();
        test.monitor.poll(start);
        let first = test.monitor.telemetry();
        assert_eq!(first.history.len(), 1);
        assert_eq!(first.download_history.len(), 1);
        assert_eq!(first.upload_history.len(), 1);
        assert_eq!(first.traffic_rate_bps, 0.0);
        assert_eq!(first.download_rate_bps, 0.0);
        assert_eq!(first.upload_rate_bps, 0.0);
        assert_eq!(first.profile, test.monitor.engine.acceleration().profile);
        assert_eq!(first.pending_authorization, test.monitor.engine.acceleration().pending_authorization);

        test.monitor.poll(start + Duration::from_millis(100));
        assert_eq!(test.monitor.telemetry().history.len(), 1);
        test.monitor.poll(start + BOOST_SAMPLE_INTERVAL);
        assert_eq!(test.monitor.telemetry().history.len(), 2);
    }

    #[test]
    fn poll_keeps_monitor_history_at_72_samples() {
        let test = TestMonitor::new();
        let start = Instant::now();
        for index in 0..80u32 {
            test.monitor.poll(start + BOOST_SAMPLE_INTERVAL * index);
        }
        let telemetry = test.monitor.telemetry();
        assert_eq!(telemetry.history.len(), BOOST_HISTORY_POINTS);
        assert_eq!(telemetry.download_history.len(), BOOST_HISTORY_POINTS);
        assert_eq!(telemetry.upload_history.len(), BOOST_HISTORY_POINTS);
    }

    #[test]
    fn shutdown_stops_sampling_and_acceleration() {
        let test = TestMonitor::new();
        let start = Instant::now();
        test.monitor.poll(start);
        let before = test.monitor.telemetry();
        test.monitor.shutdown();
        assert!(!test.monitor.engine.acceleration().active);
        test.monitor.poll(start + Duration::from_secs(5));
        assert_eq!(test.monitor.telemetry(), before);
        test.monitor.shutdown();
        assert!(!test.monitor.engine.acceleration().active);
    }

    #[test]
    fn reporting_failure_is_flagged_without_exposing_details() {
        let guard = ENGINE_SERVICE_TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let blocked = unique_temp_path("blocked-config");
        std::fs::write(&blocked, b"not a directory").unwrap();
        let monitor = BoostMonitor::with_engine(temp_engine(blocked.clone()));
        let telemetry = monitor.telemetry();
        assert!(telemetry.reporting_failed);
        assert!(!telemetry.optimization_start_failed);
        monitor.shutdown();
        let _ = std::fs::remove_file(&blocked);
        drop(guard);
    }

    #[test]
    fn monitor_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<BoostMonitor>();
    }
}
