use std::time::{Duration, Instant};

pub const DEFAULT_MIN_RTT_WINDOW: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
struct MinWindow {
    window: Duration,
    current_min: Duration,
    previous_min: Duration,
    current_start: Option<Instant>,
}

impl MinWindow {
    fn new(window: Duration) -> Self {
        Self {
            window,
            current_min: Duration::MAX,
            previous_min: Duration::MAX,
            current_start: None,
        }
    }

    fn update(&mut self, sample: Duration, now: Instant) -> Duration {
        match self.current_start {
            None => {
                self.current_min = sample;
                self.previous_min = sample;
                self.current_start = Some(now);
            }
            Some(start) => {
                if now.saturating_duration_since(start) >= self.window {
                    self.previous_min = self.current_min;
                    self.current_min = sample;
                    self.current_start = Some(now);
                } else if sample < self.current_min {
                    self.current_min = sample;
                }
            }
        }
        self.current_min.min(self.previous_min)
    }

    fn min(&self) -> Option<Duration> {
        let m = self.current_min.min(self.previous_min);
        (m != Duration::MAX).then_some(m)
    }
}

#[derive(Debug, Clone)]
pub struct RttEstimator {
    srtt_ms: Option<f64>,
    rttvar_ms: f64,
    jitter_ms: f64,
    latest_ms: f64,
    samples: u64,
    base: MinWindow,
}

impl Default for RttEstimator {
    fn default() -> Self {
        Self::new(DEFAULT_MIN_RTT_WINDOW)
    }
}

impl RttEstimator {
    pub fn new(min_rtt_window: Duration) -> Self {
        Self {
            srtt_ms: None,
            rttvar_ms: 0.0,
            jitter_ms: 0.0,
            latest_ms: 0.0,
            samples: 0,
            base: MinWindow::new(min_rtt_window),
        }
    }

    pub fn sample(&mut self, rtt: Duration, now: Instant) {
        let ms = rtt.as_secs_f64() * 1000.0;
        if !ms.is_finite() || ms < 0.0 {
            return;
        }
        self.latest_ms = ms;
        self.samples += 1;
        match self.srtt_ms {
            None => {
                self.srtt_ms = Some(ms);
                self.rttvar_ms = ms / 2.0;
                self.jitter_ms = 0.0;
            }
            Some(srtt) => {
                let err = (ms - srtt).abs();

                self.rttvar_ms = 0.75 * self.rttvar_ms + 0.25 * err;
                self.srtt_ms = Some(srtt + 0.125 * (ms - srtt));
                self.jitter_ms = 0.875 * self.jitter_ms + 0.125 * err;
            }
        }
        self.base.update(rtt, now);
    }

    pub fn srtt(&self) -> Option<Duration> {
        self.srtt_ms.map(|v| Duration::from_secs_f64(v / 1000.0))
    }

    pub fn rttvar(&self) -> Duration {
        Duration::from_secs_f64(self.rttvar_ms / 1000.0)
    }

    pub fn jitter(&self) -> Duration {
        Duration::from_secs_f64(self.jitter_ms / 1000.0)
    }

    pub fn latest(&self) -> Option<Duration> {
        (self.samples > 0).then(|| Duration::from_secs_f64(self.latest_ms / 1000.0))
    }

    pub fn min_rtt(&self) -> Option<Duration> {
        self.base.min()
    }

    pub fn queue_delay(&self) -> Duration {
        match (self.latest(), self.min_rtt()) {
            (Some(latest), Some(base)) if latest > base => latest - base,
            _ => Duration::ZERO,
        }
    }

    pub fn queue_ratio(&self) -> f64 {
        let Some(base) = self.min_rtt() else {
            return 0.0;
        };
        let base_ms = base.as_secs_f64() * 1000.0;
        if base_ms <= 0.0 {
            return 0.0;
        }
        ((self.latest_ms - base_ms).max(0.0)) / base_ms
    }

    pub fn rto(&self) -> Option<Duration> {
        let srtt = self.srtt_ms?;
        let raw_ms = srtt + (4.0 * self.rttvar_ms).max(1.0);
        let clamped = raw_ms.clamp(1.0, 60_000.0);
        Some(Duration::from_secs_f64(clamped / 1000.0))
    }

    pub fn samples(&self) -> u64 {
        self.samples
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    #[test]
    fn first_sample_initializes_all_estimates() {
        let now = Instant::now();
        let mut est = RttEstimator::default();
        assert_eq!(est.srtt(), None);
        assert_eq!(est.min_rtt(), None);
        assert_eq!(est.rto(), None);
        assert_eq!(est.queue_ratio(), 0.0);

        est.sample(ms(100), now);
        assert_eq!(est.srtt(), Some(ms(100)));
        assert_eq!(est.min_rtt(), Some(ms(100)));
        assert_eq!(est.latest(), Some(ms(100)));
        assert_eq!(est.queue_delay(), Duration::ZERO);
        assert_eq!(est.jitter(), Duration::ZERO);

        assert!((est.rttvar().as_secs_f64() * 1000.0 - 50.0).abs() < 1e-6);
        assert!((est.rto().unwrap().as_secs_f64() * 1000.0 - 300.0).abs() < 1e-6);
        assert_eq!(est.samples(), 1);
    }

    #[test]
    fn srtt_rttvar_and_jitter_follow_ewma() {
        let now = Instant::now();
        let mut est = RttEstimator::default();
        est.sample(ms(100), now);
        est.sample(ms(200), now + ms(10));

        let srtt = est.srtt().unwrap().as_secs_f64() * 1000.0;
        let rttvar = est.rttvar().as_secs_f64() * 1000.0;
        let jitter = est.jitter().as_secs_f64() * 1000.0;
        assert!((srtt - 112.5).abs() < 1e-3, "srtt={srtt}");
        assert!((rttvar - 62.5).abs() < 1e-3, "rttvar={rttvar}");
        assert!((jitter - 12.5).abs() < 1e-3, "jitter={jitter}");
        assert_eq!(est.latest(), Some(ms(200)));
        assert_eq!(est.min_rtt(), Some(ms(100)));
        assert_eq!(est.queue_delay(), ms(100));
        assert!((est.queue_ratio() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn min_rtt_window_rolls_after_route_change() {
        let t0 = Instant::now();
        let mut est = RttEstimator::new(ms(100));
        est.sample(ms(100), t0);
        assert_eq!(est.min_rtt(), Some(ms(100)));

        est.sample(ms(200), t0 + ms(60));
        assert_eq!(est.min_rtt(), Some(ms(100)));

        est.sample(ms(200), t0 + ms(120));
        assert_eq!(est.min_rtt(), Some(ms(100)));

        est.sample(ms(200), t0 + ms(230));
        est.sample(ms(200), t0 + ms(340));
        assert_eq!(est.min_rtt(), Some(ms(200)));
        assert_eq!(est.queue_delay(), Duration::ZERO);
        assert_eq!(est.queue_ratio(), 0.0);
    }

    #[test]
    fn min_rtt_tracks_new_smaller_sample_within_window() {
        let t0 = Instant::now();
        let mut est = RttEstimator::new(ms(100));
        est.sample(ms(120), t0);
        est.sample(ms(80), t0 + ms(10));
        assert_eq!(est.min_rtt(), Some(ms(80)));
        assert_eq!(est.latest(), Some(ms(80)));
        assert_eq!(est.queue_delay(), Duration::ZERO);

        est.sample(ms(120), t0 + ms(20));
        assert_eq!(est.min_rtt(), Some(ms(80)));
        assert_eq!(est.queue_delay(), ms(40));
        assert!((est.queue_ratio() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn rto_is_clamped_to_sane_bounds() {
        let now = Instant::now();
        let mut est = RttEstimator::default();
        est.sample(Duration::from_micros(100), now);

        let rto_ms = est.rto().unwrap().as_secs_f64() * 1000.0;
        assert!((1.0 - 1e-9..=60_000.0).contains(&rto_ms));

        let mut est = RttEstimator::default();
        est.sample(Duration::from_secs(60), now);
        est.sample(Duration::from_secs(120), now + ms(1));

        let rto = est.rto().unwrap();
        assert!(rto <= Duration::from_secs(60));
    }

    #[test]
    fn non_finite_or_negative_samples_are_ignored() {
        let mut est = RttEstimator::default();
        est.sample(Duration::ZERO, Instant::now());
        assert_eq!(est.samples(), 1);
        assert_eq!(est.srtt(), Some(Duration::ZERO));
    }
}
