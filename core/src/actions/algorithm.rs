use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use connectx::algo::{AdaptiveWindow, AdaptiveWindowConfig, WindowState, WindowStats};
use hive::algorithm::{
    AdaptiveConfig, AdaptiveController, BandwidthEstimator, ControlState, DeficitRoundRobin,
    DeliverySample, RttEstimator,
};
use hive::memory::{BufferPool, BufferPoolStats};
use hive::telemetry::stats::{jitter_ms, percentile_sorted};
use hive::telemetry::{
    Counter, Histogram, HistogramSnapshot, LatencySummary, Metrics, MetricsSnapshot,
};

fn duration_ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn state_name(state: ControlState) -> &'static str {
    match state {
        ControlState::Startup => "startup",
        ControlState::Steady => "steady",
        ControlState::Probe => "probe",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RttReport {
    pub input_samples: usize,
    pub samples: u64,
    pub srtt_ms: Option<f64>,
    pub rttvar_ms: f64,
    pub jitter_ms: f64,
    pub latest_ms: Option<f64>,
    pub min_rtt_ms: Option<f64>,
    pub queue_delay_ms: f64,
    pub queue_ratio: f64,
    pub rto_ms: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BandwidthSample {
    pub bytes: u64,
    pub interval_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BandwidthReport {
    pub window_ms: u64,
    pub bucket_count: usize,
    pub samples: u64,
    pub ignored: usize,
    pub sample_rates_bps: Vec<f64>,
    pub max_bps: f64,
    pub after_reset_bps: f64,
    pub samples_after_reset: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeliverySampleInput {
    pub delivered_bytes: u64,
    pub interval_ms: u64,
    pub rtt_ms: f64,
    pub lost: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveReport {
    pub initial_rate: f64,
    pub final_rate: f64,
    pub pacing_rate: f64,
    pub pacing_gain: f64,
    pub state: String,
    pub estimated_bandwidth_bps: f64,
    pub loss_streak: u32,
    pub inflight_budget_bytes: u64,
    pub samples_applied: usize,
    pub state_history: Vec<String>,
    pub min_rate: f64,
    pub max_rate: f64,
    pub queue_target: f64,
    pub srtt_ms: Option<f64>,
    pub min_rtt_ms: Option<f64>,
    pub rtt_samples: u64,
    pub bandwidth_samples: u64,
    pub bandwidth_max_bps: f64,
    pub next_probe_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrrReport {
    pub schedule: Vec<String>,
    pub counts: BTreeMap<String, usize>,
    pub interactive_count: usize,
    pub bulk_count: usize,
    pub total: usize,
    pub flow_names: Vec<String>,
    pub removed_count: usize,
    pub removed_first: Option<String>,
    pub remaining_interactive: usize,
    pub duplicate_added: bool,
    pub quantum_updated: bool,
    pub missing_quantum_updated: bool,
    pub flow_len_before: usize,
    pub deficit_interactive_final: isize,
    pub empty_after: bool,
    pub default_queue_empty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferPoolReport {
    pub standard_capacity: usize,
    pub first_capacity: usize,
    pub first_len_after_write: usize,
    pub first_is_empty_after_write: bool,
    pub stats_first: BufferPoolStats,
    pub idle_after_drop: usize,
    pub reused_len: usize,
    pub reused_capacity: usize,
    pub stats_reused: BufferPoolStats,
    pub detached_len: usize,
    pub idle_after_detach: usize,
    pub stats_final: BufferPoolStats,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetryReport {
    pub counter_value: u64,
    pub histogram_total: u64,
    pub histogram_sample_len: usize,
    pub histogram_snapshot: HistogramSnapshot,
    pub metrics_before_reset: MetricsSnapshot,
    pub metrics_after_reset: MetricsSnapshot,
    pub summary: LatencySummary,
    pub jitter_ms: f64,
    pub p50_percentile: f64,
    pub standalone_counter_reset: u64,
    pub standalone_histogram_total_after_reset: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlgorithmSelfTest {
    pub rtt: RttReport,
    pub bandwidth: BandwidthReport,
    pub adaptive: AdaptiveReport,
    pub drr: DrrReport,
    pub buffer_pool: BufferPoolReport,
    pub telemetry: TelemetryReport,
    pub ready: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveWindowDemo {
    pub initial_window: usize,
    pub window_after_first: usize,
    pub window_after_second: usize,
    pub window_after_failure: usize,
    pub state: WindowState,
    pub successes: u64,
    pub failures: u64,
    pub min_rtt_ms: Option<f64>,
    pub stats: WindowStats,
    pub config_initial_window: usize,
    pub config_max_window: usize,
    pub config_additive_increase: usize,
}

fn validated_ms(value_ms: f64) -> Result<Duration, String> {
    if !value_ms.is_finite() || value_ms < 0.0 || value_ms > 86_400_000.0 {
        return Err(format!("非法毫秒值: {value_ms}"));
    }
    Ok(Duration::from_secs_f64(value_ms / 1000.0))
}

pub fn rtt_estimate_impl(samples_ms: &[f64]) -> Result<RttReport, String> {
    let mut est = RttEstimator::default();
    let t0 = Instant::now();
    for (index, value) in samples_ms.iter().enumerate() {
        let duration = validated_ms(*value)?;
        est.sample(duration, t0 + Duration::from_millis(index as u64 * 10));
    }
    Ok(RttReport {
        input_samples: samples_ms.len(),
        samples: est.samples(),
        srtt_ms: est.srtt().map(duration_ms),
        rttvar_ms: duration_ms(est.rttvar()),
        jitter_ms: duration_ms(est.jitter()),
        latest_ms: est.latest().map(duration_ms),
        min_rtt_ms: est.min_rtt().map(duration_ms),
        queue_delay_ms: duration_ms(est.queue_delay()),
        queue_ratio: est.queue_ratio(),
        rto_ms: est.rto().map(duration_ms),
    })
}

pub fn bandwidth_estimate_impl(samples: &[BandwidthSample]) -> BandwidthReport {
    let window = Duration::from_millis(1000);
    let mut bw = BandwidthEstimator::new(window, 10);
    let t0 = Instant::now();
    let mut rates = Vec::new();
    let mut ignored = 0usize;
    for (index, sample) in samples.iter().enumerate() {
        let interval = Duration::from_millis(sample.interval_ms);
        match bw.add_sample(
            sample.bytes,
            interval,
            t0 + Duration::from_millis(index as u64 * 5),
        ) {
            Some(rate) => rates.push(rate),
            None => ignored += 1,
        }
    }
    let max_bps = bw.max_bps();
    let sample_count = bw.samples();
    let bucket_count = bw.bucket_count();
    let window_ms = bw.window().as_millis() as u64;
    bw.reset();
    BandwidthReport {
        window_ms,
        bucket_count,
        samples: sample_count,
        ignored,
        sample_rates_bps: rates,
        max_bps,
        after_reset_bps: bw.max_bps(),
        samples_after_reset: bw.samples(),
    }
}

pub fn adaptive_control_report_impl(
    initial_rate: f64,
    samples: &[DeliverySampleInput],
) -> Result<AdaptiveReport, String> {
    let config = AdaptiveConfig::new(initial_rate);
    let mut controller =
        AdaptiveController::new(config.clone()).map_err(|e| format!("创建控制器失败: {e}"))?;
    let t0 = Instant::now();
    let mut history = Vec::with_capacity(samples.len());
    for (index, input) in samples.iter().enumerate() {
        let rtt = validated_ms(input.rtt_ms)?;
        let sample = if input.lost {
            DeliverySample::loss_signal(rtt)
        } else {
            DeliverySample::new(
                input.delivered_bytes,
                Duration::from_millis(input.interval_ms),
                rtt,
            )
            .with_loss(false)
        };
        let now = t0 + Duration::from_millis(index as u64 * 20);
        controller.on_sample(sample, now);
        history.push(state_name(controller.state()).to_string());
    }
    let now = t0 + Duration::from_millis(samples.len() as u64 * 20);
    let rtt = controller.rtt();
    let bandwidth_estimator = controller.bandwidth_estimator();
    Ok(AdaptiveReport {
        initial_rate,
        final_rate: controller.rate(),
        pacing_rate: controller.pacing_rate(),
        pacing_gain: controller.pacing_gain(),
        state: state_name(controller.state()).to_string(),
        estimated_bandwidth_bps: controller.estimated_bandwidth(),
        loss_streak: controller.loss_streak(),
        inflight_budget_bytes: controller.inflight_budget_bytes(),
        samples_applied: samples.len(),
        state_history: history,
        min_rate: controller.config().min_rate,
        max_rate: controller.config().max_rate,
        queue_target: controller.config().queue_target,
        srtt_ms: rtt.srtt().map(duration_ms),
        min_rtt_ms: rtt.min_rtt().map(duration_ms),
        rtt_samples: rtt.samples(),
        bandwidth_samples: bandwidth_estimator.samples(),
        bandwidth_max_bps: bandwidth_estimator.max_bps(),
        next_probe_ms: controller.next_probe_in(now).map(duration_ms),
    })
}

pub fn drr_demo_impl() -> DrrReport {
    let mut queue: DeficitRoundRobin<String> = DeficitRoundRobin::new();
    queue.add_flow("interactive", 300);
    queue.add_flow("bulk", 150);
    let duplicate_added = queue.add_flow("interactive", 100);
    let quantum_updated = queue.set_quantum("bulk", 100);
    let missing_quantum_updated = queue.set_quantum("missing", 100);

    for index in 0..60usize {
        queue.enqueue("interactive", format!("i-{index}"), 100);
        queue.enqueue("bulk", format!("b-{index}"), 100);
    }
    let flow_len_before = queue.flow_len("interactive");

    let mut schedule = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..40 {
        let Some((flow, _item)) = queue.dequeue() else {
            break;
        };
        *counts.entry(flow.clone()).or_insert(0) += 1;
        schedule.push(flow);
    }

    let flow_names = queue.flow_names().to_vec();
    let deficit_interactive_final = queue.deficit("interactive");
    let remaining_interactive = queue.flow_len("interactive");
    let removed = queue.remove_flow("interactive");
    let removed_count = removed.len();
    let removed_first = removed.into_iter().next();
    let _ = queue.remove_flow("bulk");
    let empty_after = queue.is_empty();
    let mut default_queue: DeficitRoundRobin<u8> = DeficitRoundRobin::default();
    let default_queue_empty = default_queue.is_empty() && default_queue.dequeue().is_none();

    let interactive_count = counts.get("interactive").copied().unwrap_or(0);
    let bulk_count = counts.get("bulk").copied().unwrap_or(0);
    let total = schedule.len();
    DrrReport {
        schedule,
        counts,
        interactive_count,
        bulk_count,
        total,
        flow_names,
        removed_count,
        removed_first,
        remaining_interactive,
        duplicate_added,
        quantum_updated,
        missing_quantum_updated,
        flow_len_before,
        deficit_interactive_final,
        empty_after,
        default_queue_empty,
    }
}

pub fn buffer_pool_demo_impl() -> BufferPoolReport {
    let pool = BufferPool::new(4096, 2);
    let mut first = pool.acquire();
    let standard_capacity = first.standard_capacity();
    let first_capacity = first.capacity();
    first.extend_from_slice(b"hello");
    let first_len_after_write = first.len();
    let first_is_empty_after_write = first.is_empty();
    let stats_first = pool.stats();
    drop(first);
    let idle_after_drop = pool.idle_len();

    let mut second = pool.acquire();
    let reused_len = second.len();
    let reused_capacity = second.capacity();
    let stats_reused = pool.stats();
    second.extend_from_slice(b"detach-me");
    let detached = second.into_vec();
    let detached_len = detached.len();
    let idle_after_detach = pool.idle_len();
    let stats_final = pool.stats();

    BufferPoolReport {
        standard_capacity,
        first_capacity,
        first_len_after_write,
        first_is_empty_after_write,
        stats_first,
        idle_after_drop,
        reused_len,
        reused_capacity,
        stats_reused,
        detached_len,
        idle_after_detach,
        stats_final,
    }
}

pub fn telemetry_demo_impl() -> TelemetryReport {
    let counter = Counter::new();
    counter.inc();
    counter.add(2);
    counter.reset();
    let standalone_counter_reset = counter.get();

    let histogram = Histogram::new(3);
    histogram.record(1.0);
    histogram.record(2.0);
    histogram.reset();
    let standalone_histogram_total_after_reset = histogram.total();

    let metrics = Metrics::new();
    let hits = metrics.counter("hits");
    hits.inc();
    hits.add(2);
    let latency = metrics.histogram("latency");
    latency.record(10.0);
    latency.record(20.0);
    let small = metrics.histogram_with_capacity("small", 3);
    for value in [5.0, 10.0, 15.0, 20.0, 25.0] {
        small.record(value);
    }
    let histogram_total = small.total();
    let histogram_sample_len = small.sample_len();
    let histogram_snapshot = small.snapshot();
    let metrics_before_reset = metrics.snapshot();
    metrics.reset();
    let metrics_after_reset = metrics.snapshot();

    let samples = [10.0, 20.0, 10.0, 30.0];
    let summary = LatencySummary::from_samples(&samples);
    let jitter = jitter_ms(&samples);
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50_percentile = percentile_sorted(&sorted, 0.5);

    TelemetryReport {
        counter_value: metrics_before_reset
            .counters
            .get("hits")
            .copied()
            .unwrap_or(0),
        histogram_total,
        histogram_sample_len,
        histogram_snapshot,
        metrics_before_reset,
        metrics_after_reset,
        summary,
        jitter_ms: jitter,
        p50_percentile,
        standalone_counter_reset,
        standalone_histogram_total_after_reset,
    }
}

pub fn algorithm_self_test_impl() -> Result<AlgorithmSelfTest, String> {
    let rtt = rtt_estimate_impl(&[10.0, 12.0, 11.0, 30.0])?;
    let bandwidth = bandwidth_estimate_impl(&[
        BandwidthSample {
            bytes: 100_000,
            interval_ms: 100,
        },
        BandwidthSample {
            bytes: 200_000,
            interval_ms: 100,
        },
        BandwidthSample {
            bytes: 50_000,
            interval_ms: 100,
        },
    ]);
    let adaptive = adaptive_control_report_impl(
        100_000.0,
        &[
            DeliverySampleInput {
                delivered_bytes: 100_000,
                interval_ms: 100,
                rtt_ms: 10.0,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes: 200_000,
                interval_ms: 100,
                rtt_ms: 10.0,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes: 200_000,
                interval_ms: 100,
                rtt_ms: 10.0,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes: 0,
                interval_ms: 0,
                rtt_ms: 10.0,
                lost: true,
            },
            DeliverySampleInput {
                delivered_bytes: 150_000,
                interval_ms: 100,
                rtt_ms: 12.0,
                lost: false,
            },
        ],
    )?;
    let drr = drr_demo_impl();
    let buffer_pool = buffer_pool_demo_impl();
    let telemetry = telemetry_demo_impl();

    let ready = rtt.samples == 4
        && bandwidth.max_bps > 0.0
        && adaptive.final_rate > 0.0
        && adaptive.state_history.iter().any(|s| s == "startup")
        && adaptive.state_history.iter().any(|s| s == "steady")
        && drr.interactive_count > drr.bulk_count
        && buffer_pool.stats_reused.reused >= 1
        && telemetry
            .metrics_before_reset
            .counters
            .get("hits")
            .is_some_and(|v| *v == 3);

    Ok(AlgorithmSelfTest {
        rtt,
        bandwidth,
        adaptive,
        drr,
        buffer_pool,
        telemetry,
        ready,
    })
}

pub fn adaptive_window_demo_impl() -> Result<AdaptiveWindowDemo, String> {
    let config = AdaptiveWindowConfig {
        initial_window: 4,
        max_window: 16,
        ..AdaptiveWindowConfig::new(4)
    };
    let mut window =
        AdaptiveWindow::new(config).map_err(|e| format!("创建自适应并发窗口失败: {e}"))?;
    let t0 = Instant::now();
    let initial_window = window.window();
    let window_after_first = window.on_success(Duration::from_millis(10), t0);
    let window_after_second =
        window.on_success(Duration::from_millis(10), t0 + Duration::from_millis(20));
    let window_after_failure = window.on_failure(true, t0 + Duration::from_millis(30));
    let stats = window.stats();
    Ok(AdaptiveWindowDemo {
        initial_window,
        window_after_first,
        window_after_second,
        window_after_failure,
        state: stats.state,
        successes: window.successes(),
        failures: window.failures(),
        min_rtt_ms: window.rtt().min_rtt().map(duration_ms),
        stats,
        config_initial_window: window.config().initial_window,
        config_max_window: window.config().max_window,
        config_additive_increase: window.config().additive_increase,
    })
}

#[tauri::command]
pub fn adaptive_window_demo() -> Result<AdaptiveWindowDemo, String> {
    adaptive_window_demo_impl()
}

#[tauri::command]
pub fn rtt_estimate(samples_ms: Vec<f64>) -> Result<RttReport, String> {
    rtt_estimate_impl(&samples_ms)
}

#[tauri::command]
pub fn bandwidth_estimate(samples: Vec<BandwidthSample>) -> BandwidthReport {
    bandwidth_estimate_impl(&samples)
}

#[tauri::command]
pub fn adaptive_control_report(
    samples: Vec<DeliverySampleInput>,
    initial_rate: Option<f64>,
) -> Result<AdaptiveReport, String> {
    adaptive_control_report_impl(initial_rate.unwrap_or(100_000.0), &samples)
}

#[tauri::command]
pub fn drr_demo() -> DrrReport {
    drr_demo_impl()
}

#[tauri::command]
pub fn buffer_pool_demo() -> BufferPoolReport {
    buffer_pool_demo_impl()
}

#[tauri::command]
pub fn telemetry_demo() -> TelemetryReport {
    telemetry_demo_impl()
}

#[tauri::command]
pub fn algorithm_self_test() -> Result<AlgorithmSelfTest, String> {
    algorithm_self_test_impl()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtt_estimate_tracks_srtt_min_and_queue_delay() {
        let report = rtt_estimate_impl(&[100.0, 200.0]).unwrap();
        assert_eq!(report.samples, 2);
        assert_eq!(report.input_samples, 2);
        assert!((report.srtt_ms.unwrap() - 112.5).abs() < 1e-6);
        assert_eq!(report.min_rtt_ms, Some(100.0));
        assert_eq!(report.latest_ms, Some(200.0));
        assert_eq!(report.queue_delay_ms, 100.0);
        assert!((report.queue_ratio - 1.0).abs() < 1e-9);
        assert!(report.rto_ms.unwrap() > 0.0);
        assert!(serde_json::to_value(&report).is_ok());

        let empty = rtt_estimate_impl(&[]).unwrap();
        assert_eq!(empty.samples, 0);
        assert_eq!(empty.srtt_ms, None);
        assert!(rtt_estimate_impl(&[-1.0]).is_err());
        assert!(rtt_estimate_impl(&[f64::NAN]).is_err());
    }

    #[test]
    fn bandwidth_estimate_uses_window_max_and_resets() {
        let report = bandwidth_estimate_impl(&[
            BandwidthSample {
                bytes: 1000,
                interval_ms: 1000,
            },
            BandwidthSample {
                bytes: 2000,
                interval_ms: 1000,
            },
            BandwidthSample {
                bytes: 0,
                interval_ms: 1000,
            },
        ]);
        assert_eq!(report.samples, 2);
        assert_eq!(report.ignored, 1);
        assert!((report.max_bps - 2000.0).abs() < 1e-9);
        assert_eq!(report.sample_rates_bps.len(), 2);
        assert_eq!(report.bucket_count, 10);
        assert_eq!(report.window_ms, 1000);
        assert_eq!(report.after_reset_bps, 0.0);
        assert_eq!(report.samples_after_reset, 0);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn adaptive_control_report_runs_startup_steady_and_loss() {
        let samples = [
            DeliverySampleInput {
                delivered_bytes: 100_000,
                interval_ms: 100,
                rtt_ms: 10.0,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes: 200_000,
                interval_ms: 100,
                rtt_ms: 10.0,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes: 200_000,
                interval_ms: 100,
                rtt_ms: 10.0,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes: 0,
                interval_ms: 0,
                rtt_ms: 10.0,
                lost: true,
            },
        ];
        let report = adaptive_control_report_impl(100_000.0, &samples).unwrap();
        assert_eq!(report.initial_rate, 100_000.0);
        assert!(report.final_rate > 0.0);
        assert!(report.pacing_rate >= report.final_rate);
        assert_eq!(report.samples_applied, 4);
        assert_eq!(report.loss_streak, 1);
        assert_eq!(report.state, "steady");
        assert!(report.state_history.iter().any(|s| s == "startup"));
        assert!(report.estimated_bandwidth_bps > 0.0);
        assert!(report.inflight_budget_bytes > 0);
        assert!(report.min_rtt_ms.is_some());
        assert!(report.srtt_ms.is_some());
        assert_eq!(report.rtt_samples, 4);
        assert!(serde_json::to_value(&report).is_ok());

        assert!(adaptive_control_report_impl(0.0, &[]).is_err());
        assert!(
            adaptive_control_report_impl(
                100_000.0,
                &[DeliverySampleInput {
                    delivered_bytes: 1,
                    interval_ms: 1,
                    rtt_ms: -1.0,
                    lost: false,
                }],
            )
            .is_err()
        );
    }

    #[test]
    fn drr_demo_respects_quantum_and_removal() {
        let report = drr_demo_impl();
        assert_eq!(report.total, 40);
        assert_eq!(report.interactive_count, 30);
        assert_eq!(report.bulk_count, 10);
        assert_eq!(report.flow_len_before, 60);
        assert_eq!(report.remaining_interactive, 30);
        assert_eq!(report.removed_count, 30);
        assert_eq!(report.removed_first.as_deref(), Some("i-30"));
        assert!(!report.duplicate_added);
        assert!(report.quantum_updated);
        assert!(!report.missing_quantum_updated);
        assert_eq!(report.flow_names, vec!["interactive", "bulk"]);
        assert!(report.empty_after);
        assert!(report.default_queue_empty);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn buffer_pool_demo_reuses_and_detaches() {
        let report = buffer_pool_demo_impl();
        assert_eq!(report.standard_capacity, 4096);
        assert_eq!(report.first_capacity, 4096);
        assert_eq!(report.first_len_after_write, 5);
        assert!(!report.first_is_empty_after_write);
        assert_eq!(report.stats_first.acquired, 1);
        assert_eq!(report.stats_first.allocated, 1);
        assert_eq!(report.idle_after_drop, 1);
        assert_eq!(report.reused_len, 0);
        assert_eq!(report.reused_capacity, 4096);
        assert_eq!(report.stats_reused.reused, 1);
        assert_eq!(report.detached_len, 9);
        assert_eq!(report.idle_after_detach, 0);
        assert_eq!(report.stats_final.reused, 1);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn telemetry_demo_builds_counters_histograms_and_summaries() {
        let report = telemetry_demo_impl();
        assert_eq!(report.counter_value, 3);
        assert_eq!(report.histogram_total, 5);
        assert_eq!(report.histogram_sample_len, 3);
        assert_eq!(report.histogram_snapshot.summary.min_ms, 15.0);
        assert_eq!(report.metrics_before_reset.histograms["latency"].total, 2);
        assert_eq!(report.metrics_after_reset.counters["hits"], 0);
        assert_eq!(report.summary.count, 4);
        assert_eq!(report.summary.min_ms, 10.0);
        assert_eq!(report.summary.max_ms, 30.0);
        assert!((report.jitter_ms - 13.333333333).abs() < 1e-6);
        assert_eq!(report.p50_percentile, 10.0);
        assert_eq!(report.standalone_counter_reset, 0);
        assert_eq!(report.standalone_histogram_total_after_reset, 0);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn adaptive_window_demo_grows_and_backs_off() {
        let report = adaptive_window_demo_impl().unwrap();
        assert_eq!(report.initial_window, 4);
        assert_eq!(report.window_after_first, 6);
        assert_eq!(report.window_after_second, 9);
        assert_eq!(report.window_after_failure, 6);
        assert_eq!(report.state, WindowState::Steady);
        assert_eq!(report.successes, 2);
        assert_eq!(report.failures, 1);
        assert_eq!(report.min_rtt_ms, Some(10.0));
        assert_eq!(report.stats.window, 6);
        assert_eq!(report.config_initial_window, 4);
        assert_eq!(report.config_max_window, 16);
        assert!(report.config_additive_increase >= 1);
        assert!(serde_json::to_value(&report).is_ok());
        let bad = AdaptiveWindow::new(AdaptiveWindowConfig {
            initial_window: 0,
            ..AdaptiveWindowConfig::default()
        });
        assert!(bad.is_err());
    }

    #[test]
    fn algorithm_self_test_passes() {
        let report = algorithm_self_test_impl().unwrap();
        assert!(report.ready);
        assert_eq!(report.rtt.samples, 4);
        assert!(raises_bandwidth(&report.bandwidth));
        assert!(serde_json::to_value(&report).is_ok());
    }

    fn raises_bandwidth(report: &BandwidthReport) -> bool {
        report.max_bps > 1_000_000.0
    }
}
