use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::telemetry::stats::LatencySummary;

pub const DEFAULT_HISTOGRAM_SAMPLES: usize = 16_384;

#[derive(Debug, Default)]
pub struct Counter {
    value: AtomicU64,
}

impl Counter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inc(&self) -> u64 {
        self.add(1)
    }

    pub fn add(&self, delta: u64) -> u64 {
        self.value.fetch_add(delta, Ordering::Relaxed) + delta
    }

    pub fn get(&self) -> u64 {
        self.value.load(Ordering::Relaxed)
    }

    pub fn reset(&self) {
        self.value.store(0, Ordering::Relaxed);
    }
}

#[derive(Debug)]
struct HistogramInner {
    samples: VecDeque<f64>,
    total: u64,
}

#[derive(Debug)]
pub struct Histogram {
    max_samples: usize,
    inner: Mutex<HistogramInner>,
}

impl Histogram {
    pub fn new(max_samples: usize) -> Self {
        let max_samples = max_samples.max(1);
        Self {
            max_samples,
            inner: Mutex::new(HistogramInner {
                samples: VecDeque::with_capacity(max_samples.min(DEFAULT_HISTOGRAM_SAMPLES)),
                total: 0,
            }),
        }
    }

    pub fn record(&self, value: f64) {
        if !value.is_finite() {
            return;
        }
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.total += 1;
        guard.samples.push_back(value);
        while guard.samples.len() > self.max_samples {
            guard.samples.pop_front();
        }
    }

    pub fn total(&self) -> u64 {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).total
    }

    pub fn sample_len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .samples
            .len()
    }

    pub fn snapshot(&self) -> HistogramSnapshot {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let samples: Vec<f64> = guard.samples.iter().copied().collect();
        HistogramSnapshot {
            total: guard.total,
            summary: LatencySummary::from_samples(&samples),
        }
    }

    pub fn reset(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.samples.clear();
        guard.total = 0;
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HistogramSnapshot {
    pub total: u64,
    pub summary: LatencySummary,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub counters: BTreeMap<String, u64>,
    pub histograms: BTreeMap<String, HistogramSnapshot>,
}

#[derive(Debug, Default)]
pub struct Metrics {
    counters: Mutex<HashMap<String, Arc<Counter>>>,
    histograms: Mutex<HashMap<String, Arc<Histogram>>>,
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn counter(&self, name: &str) -> Arc<Counter> {
        let mut guard = self.counters.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .entry(name.to_string())
            .or_insert_with(|| Arc::new(Counter::new()))
            .clone()
    }

    pub fn histogram(&self, name: &str) -> Arc<Histogram> {
        self.histogram_with_capacity(name, DEFAULT_HISTOGRAM_SAMPLES)
    }

    pub fn histogram_with_capacity(&self, name: &str, max_samples: usize) -> Arc<Histogram> {
        let mut guard = self.histograms.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .entry(name.to_string())
            .or_insert_with(|| Arc::new(Histogram::new(max_samples)))
            .clone()
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        let mut counters = BTreeMap::new();
        {
            let guard = self.counters.lock().unwrap_or_else(|e| e.into_inner());
            for (name, counter) in guard.iter() {
                counters.insert(name.clone(), counter.get());
            }
        }
        let mut histograms = BTreeMap::new();
        {
            let guard = self.histograms.lock().unwrap_or_else(|e| e.into_inner());
            for (name, hist) in guard.iter() {
                histograms.insert(name.clone(), hist.snapshot());
            }
        }
        MetricsSnapshot {
            counters,
            histograms,
        }
    }

    pub fn reset(&self) {
        let counters = self.counters.lock().unwrap_or_else(|e| e.into_inner());
        for counter in counters.values() {
            counter.reset();
        }
        drop(counters);
        let histograms = self.histograms.lock().unwrap_or_else(|e| e.into_inner());
        for hist in histograms.values() {
            hist.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_add_and_reset() {
        let c = Counter::new();
        assert_eq!(c.get(), 0);
        assert_eq!(c.inc(), 1);
        assert_eq!(c.add(4), 5);
        assert_eq!(c.get(), 5);
        c.reset();
        assert_eq!(c.get(), 0);
    }

    #[test]
    fn histogram_caps_samples_but_tracks_total() {
        let h = Histogram::new(3);
        for v in 1..=10 {
            h.record(v as f64);
        }
        assert_eq!(h.total(), 10);
        assert_eq!(h.sample_len(), 3);
        let snap = h.snapshot();
        assert_eq!(snap.total, 10);

        assert_eq!(snap.summary.count, 3);
        assert_eq!(snap.summary.min_ms, 8.0);
        assert_eq!(snap.summary.max_ms, 10.0);
        assert_eq!(snap.summary.p50_ms, 9.0);
    }

    #[test]
    fn histogram_ignores_non_finite() {
        let h = Histogram::new(4);
        h.record(f64::NAN);
        h.record(f64::INFINITY);
        h.record(12.5);
        assert_eq!(h.total(), 1);
        assert_eq!(h.snapshot().summary.avg_ms, 12.5);
    }

    #[test]
    fn metrics_registry_shares_named_instruments() {
        let m = Metrics::new();
        let a = m.counter("requests");
        let b = m.counter("requests");
        a.inc();
        b.add(2);
        assert_eq!(m.counter("requests").get(), 3);

        let h1 = m.histogram("latency");
        let h2 = m.histogram("latency");
        h1.record(5.0);
        h2.record(15.0);

        let snap = m.snapshot();
        assert_eq!(snap.counters["requests"], 3);
        assert_eq!(snap.histograms["latency"].total, 2);
        assert_eq!(snap.histograms["latency"].summary.avg_ms, 10.0);

        m.reset();
        let snap = m.snapshot();
        assert_eq!(snap.counters["requests"], 0);
        assert_eq!(snap.histograms["latency"].total, 0);
    }

    #[test]
    fn metrics_snapshot_serializes() {
        let m = Metrics::new();
        m.counter("hits").inc();
        m.histogram("rtt").record(3.5);
        let snap = m.snapshot();
        let json = serde_json::to_string(&snap).unwrap();
        let back: MetricsSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(snap, back);
    }
}
