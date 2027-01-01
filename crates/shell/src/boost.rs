use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use engine::{BoostMonitor, BoostTelemetry};

const SAMPLE_SLICE: Duration = Duration::from_millis(50);
const POLL_INTERVAL: Duration = Duration::from_millis(350);
const MIN_REAL_RTT_MS: f64 = 1.0;

struct Runtime {
    snapshot: Mutex<BoostTelemetry>,
    stop: AtomicBool,
    join: Mutex<Option<JoinHandle<()>>>,
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| Runtime { snapshot: Mutex::new(BoostTelemetry::default()), stop: AtomicBool::new(false), join: Mutex::new(None) })
}

pub fn start() {
    let state = runtime();
    if state.join.lock().unwrap_or_else(|error| error.into_inner()).is_some() {
        return;
    }
    state.stop.store(false, Ordering::SeqCst);
    let worker = thread::Builder::new().name("string-bag-boost".to_string()).spawn(|| {
        let monitor = BoostMonitor::start();
        store(monitor.telemetry());
        while !runtime().stop.load(Ordering::Relaxed) {
            monitor.poll(Instant::now());
            store(monitor.telemetry());
            sleep_until_stopped(POLL_INTERVAL);
        }
        monitor.shutdown();
    });
    match worker {
        Ok(handle) => *state.join.lock().unwrap_or_else(|error| error.into_inner()) = Some(handle),
        Err(_) => store(BoostTelemetry::default()),
    }
}

pub fn stop() {
    let state = runtime();
    state.stop.store(true, Ordering::SeqCst);
    let handle = state.join.lock().unwrap_or_else(|error| error.into_inner()).take();
    if let Some(handle) = handle {
        let _ = handle.join();
    }
}

pub fn snapshot() -> BoostTelemetry {
    let mut telemetry = runtime().snapshot.lock().unwrap_or_else(|error| error.into_inner()).clone();
    remove_synthetic_measurements(&mut telemetry);
    telemetry
}

fn remove_synthetic_measurements(telemetry: &mut BoostTelemetry) {
    // The engine probes and benchmarks over loopback, so those values are not measurements of the user's connection.
    telemetry.rtt_ms = telemetry.rtt_ms.filter(|value| value.is_finite() && *value >= MIN_REAL_RTT_MS);
    let applied = !telemetry.optimization_start_failed && !telemetry.pending_authorization && telemetry.cycles > 0 && telemetry.profile.is_some();
    telemetry.benchmark_speedup_percent = telemetry.benchmark_speedup_percent.filter(|value| value.is_finite());
    if !applied || telemetry.rtt_ms.is_none() {
        telemetry.benchmark_speedup_percent = None;
    }
}

fn store(telemetry: BoostTelemetry) {
    *runtime().snapshot.lock().unwrap_or_else(|error| error.into_inner()) = telemetry;
}

fn sleep_until_stopped(duration: Duration) {
    let deadline = Instant::now() + duration;
    while !runtime().stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        thread::sleep((deadline - now).min(SAMPLE_SLICE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active_telemetry() -> BoostTelemetry {
        BoostTelemetry { rtt_ms: Some(24.0), cycles: 3, healthy: true, benchmark_speedup_percent: Some(12.5), profile: Some("low_latency".into()), ..BoostTelemetry::default() }
    }

    #[test]
    fn loopback_rtt_and_benchmark_speedup_are_hidden() {
        for rtt in [Some(0.1), Some(0.9), Some(0.0), Some(-2.0), Some(f64::NAN), Some(f64::INFINITY), None] {
            let mut telemetry = active_telemetry();
            telemetry.rtt_ms = rtt;
            remove_synthetic_measurements(&mut telemetry);
            assert_eq!(telemetry.rtt_ms, None, "{rtt:?}");
            assert_eq!(telemetry.benchmark_speedup_percent, None, "{rtt:?}");
        }
    }

    #[test]
    fn speedup_is_hidden_until_optimization_is_applied_and_active() {
        for change in [
            |t: &mut BoostTelemetry| t.pending_authorization = true,
            |t: &mut BoostTelemetry| t.optimization_start_failed = true,
            |t: &mut BoostTelemetry| t.cycles = 0,
            |t: &mut BoostTelemetry| t.profile = None,
        ] {
            let mut telemetry = active_telemetry();
            change(&mut telemetry);
            remove_synthetic_measurements(&mut telemetry);
            assert_eq!(telemetry.rtt_ms, Some(24.0));
            assert_eq!(telemetry.benchmark_speedup_percent, None);
        }
    }

    #[test]
    fn measured_rtt_with_active_applied_optimization_keeps_finite_speedup() {
        let mut telemetry = active_telemetry();
        remove_synthetic_measurements(&mut telemetry);
        assert_eq!(telemetry.rtt_ms, Some(24.0));
        assert_eq!(telemetry.benchmark_speedup_percent, Some(12.5));

        telemetry.benchmark_speedup_percent = Some(f64::NAN);
        remove_synthetic_measurements(&mut telemetry);
        assert_eq!(telemetry.benchmark_speedup_percent, None);
    }
}
