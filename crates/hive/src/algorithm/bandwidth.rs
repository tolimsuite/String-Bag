use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, Default)]
struct Bucket {
    start: Option<Instant>,
    max_bps: f64,
}

#[derive(Debug, Clone)]
pub struct BandwidthEstimator {
    window: Duration,
    buckets: Vec<Bucket>,
    cursor: usize,
    samples: u64,
}

impl BandwidthEstimator {
    pub fn new(window: Duration, bucket_count: usize) -> Self {
        let buckets = bucket_count.max(1);
        Self {
            window,
            buckets: vec![Bucket::default(); buckets],
            cursor: 0,
            samples: 0,
        }
    }

    pub fn window(&self) -> Duration {
        self.window
    }

    pub fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    fn slot_duration(&self) -> Duration {
        self.window / self.buckets.len() as u32
    }

    fn advance(&mut self, now: Instant) {
        let slot = self.slot_duration();
        let start = match self.buckets[self.cursor].start {
            Some(start) => start,
            None => {
                self.buckets[self.cursor].start = Some(now);
                return;
            }
        };
        if slot.is_zero() {
            return;
        }
        let elapsed = now.saturating_duration_since(start);
        let steps = (elapsed.as_nanos() / slot.as_nanos().max(1)) as usize;
        if steps == 0 {
            return;
        }

        let steps = steps.min(self.buckets.len());
        for _ in 0..steps {
            self.cursor = (self.cursor + 1) % self.buckets.len();
            self.buckets[self.cursor] = Bucket {
                start: Some(now),
                max_bps: 0.0,
            };
        }
    }

    pub fn add_sample(&mut self, bytes: u64, interval: Duration, now: Instant) -> Option<f64> {
        let secs = interval.as_secs_f64();
        if bytes == 0 || secs <= 0.0 {
            return None;
        }
        let bps = bytes as f64 / secs;
        if !bps.is_finite() {
            return None;
        }
        self.advance(now);
        let bucket = &mut self.buckets[self.cursor];
        if bucket.start.is_none() {
            bucket.start = Some(now);
        }
        if bps > bucket.max_bps {
            bucket.max_bps = bps;
        }
        self.samples += 1;
        Some(bps)
    }

    pub fn max_bps(&self) -> f64 {
        self.buckets
            .iter()
            .map(|b| b.max_bps)
            .fold(0.0_f64, f64::max)
    }

    pub fn samples(&self) -> u64 {
        self.samples
    }

    pub fn reset(&mut self) {
        for bucket in &mut self.buckets {
            *bucket = Bucket::default();
        }
        self.cursor = 0;
        self.samples = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    #[test]
    fn follows_bandwidth_increases_immediately() {
        let t0 = Instant::now();
        let mut bw = BandwidthEstimator::new(ms(100), 10);
        assert_eq!(bw.max_bps(), 0.0);
        let s1 = bw.add_sample(1000, ms(1000), t0).unwrap();
        assert!((s1 - 1000.0).abs() < 1e-9);
        assert!((bw.max_bps() - 1000.0).abs() < 1e-9);

        bw.add_sample(2000, ms(1000), t0 + ms(1)).unwrap();
        assert!((bw.max_bps() - 2000.0).abs() < 1e-9);
        assert_eq!(bw.samples(), 2);
    }

    #[test]
    fn does_not_collapse_on_single_low_sample() {
        let t0 = Instant::now();
        let mut bw = BandwidthEstimator::new(ms(100), 10);
        bw.add_sample(10_000, ms(1000), t0).unwrap();
        bw.add_sample(1_000, ms(1000), t0 + ms(5)).unwrap();

        assert!((bw.max_bps() - 10_000.0).abs() < 1e-9);
    }

    #[test]
    fn old_high_sample_expires_after_window() {
        let t0 = Instant::now();
        let mut bw = BandwidthEstimator::new(ms(100), 10);
        bw.add_sample(10_000, ms(1000), t0).unwrap();
        assert!((bw.max_bps() - 10_000.0).abs() < 1e-9);

        bw.add_sample(500, ms(1000), t0 + ms(11)).unwrap();
        assert!((bw.max_bps() - 10_000.0).abs() < 1e-9);

        bw.add_sample(500, ms(1000), t0 + ms(150)).unwrap();
        assert!((bw.max_bps() - 500.0).abs() < 1e-9);
    }

    #[test]
    fn zero_bytes_or_zero_interval_are_ignored() {
        let t0 = Instant::now();
        let mut bw = BandwidthEstimator::new(ms(100), 4);
        assert_eq!(bw.add_sample(0, ms(10), t0), None);
        assert_eq!(bw.add_sample(100, Duration::ZERO, t0), None);
        assert_eq!(bw.samples(), 0);
        assert_eq!(bw.max_bps(), 0.0);
    }

    #[test]
    fn reset_clears_everything() {
        let t0 = Instant::now();
        let mut bw = BandwidthEstimator::new(ms(100), 4);
        bw.add_sample(5000, ms(1000), t0).unwrap();
        assert!(bw.max_bps() > 0.0);
        bw.reset();
        assert_eq!(bw.max_bps(), 0.0);
        assert_eq!(bw.samples(), 0);
    }

    #[test]
    fn small_window_keeps_window_and_bucket_metadata() {
        let bw = BandwidthEstimator::new(ms(250), 0);
        assert_eq!(bw.bucket_count(), 1);
        assert_eq!(bw.window(), ms(250));
    }
}
