use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct LatencySummary {
    pub count: usize,
    pub min_ms: f64,
    pub max_ms: f64,
    pub avg_ms: f64,
    pub p50_ms: f64,
    pub p90_ms: f64,
    pub p99_ms: f64,
}

impl LatencySummary {
    pub fn from_samples(samples: &[f64]) -> Self {
        let mut sorted: Vec<f64> = samples.iter().copied().filter(|v| v.is_finite()).collect();
        if sorted.is_empty() {
            return Self::default();
        }
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        let n = sorted.len();
        let sum: f64 = sorted.iter().sum();
        Self {
            count: n,
            min_ms: sorted[0],
            max_ms: sorted[n - 1],
            avg_ms: sum / n as f64,
            p50_ms: percentile_sorted(&sorted, 0.50),
            p90_ms: percentile_sorted(&sorted, 0.90),
            p99_ms: percentile_sorted(&sorted, 0.99),
        }
    }
}

pub fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let p = p.clamp(0.0, 1.0);
    let rank = ((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted[rank - 1]
}

pub fn jitter_ms(samples: &[f64]) -> f64 {
    if samples.len() < 2 {
        return 0.0;
    }
    let total: f64 = samples
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .filter(|v| v.is_finite())
        .sum();
    total / (samples.len() - 1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_of_empty_is_default() {
        let s = LatencySummary::from_samples(&[]);
        assert_eq!(s, LatencySummary::default());
        assert_eq!(s.count, 0);
    }

    #[test]
    fn summary_ignores_non_finite_values() {
        let s = LatencySummary::from_samples(&[10.0, f64::NAN, f64::INFINITY, 20.0]);
        assert_eq!(s.count, 2);
        assert_eq!(s.min_ms, 10.0);
        assert_eq!(s.max_ms, 20.0);
        assert_eq!(s.avg_ms, 15.0);
    }

    #[test]
    fn percentiles_use_nearest_rank() {
        let samples: Vec<f64> = (1..=100).map(|v| v as f64).collect();
        let s = LatencySummary::from_samples(&samples);
        assert_eq!(s.p50_ms, 50.0);
        assert_eq!(s.p90_ms, 90.0);
        assert_eq!(s.p99_ms, 99.0);
    }

    #[test]
    fn jitter_is_mean_absolute_consecutive_difference() {
        assert_eq!(jitter_ms(&[10.0, 20.0, 10.0]), 10.0);
        assert_eq!(jitter_ms(&[10.0]), 0.0);
        assert_eq!(jitter_ms(&[]), 0.0);
    }
}
