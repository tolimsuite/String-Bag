use std::time::{Duration, Instant};

use crate::error::{Error, Result};

use super::bandwidth::BandwidthEstimator;
use super::rtt::RttEstimator;

#[derive(Debug, Clone, PartialEq)]
pub struct AdaptiveConfig {
    pub initial_rate: f64,

    pub min_rate: f64,

    pub max_rate: f64,

    pub startup_gain: f64,

    pub probe_gain: f64,

    pub backoff_factor: f64,

    pub delay_backoff_factor: f64,

    pub additive_increase: f64,

    pub queue_target: f64,

    pub rtt_window: Duration,

    pub bandwidth_window: Duration,

    pub bandwidth_buckets: usize,

    pub probe_interval: Duration,

    pub probe_duration: Duration,

    pub plateau_rounds: usize,
}

impl AdaptiveConfig {
    pub fn new(initial_rate: f64) -> Self {
        Self {
            initial_rate,
            min_rate: initial_rate * 0.1,
            max_rate: initial_rate * 1000.0,
            startup_gain: 1.8,
            probe_gain: 1.25,
            backoff_factor: 0.7,
            delay_backoff_factor: 0.85,
            additive_increase: (initial_rate * 0.05).max(1.0),
            queue_target: 0.5,
            rtt_window: Duration::from_secs(10),
            bandwidth_window: Duration::from_secs(10),
            bandwidth_buckets: 10,
            probe_interval: Duration::from_secs(1),
            probe_duration: Duration::from_millis(200),
            plateau_rounds: 3,
        }
    }

    pub fn validate(&self) -> Result<()> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let non_negative = |v: f64| v.is_finite() && v >= 0.0;
        if !positive(self.initial_rate) {
            return Err(Error::InvalidConfig("initial_rate 必须为正数".into()));
        }
        if !positive(self.min_rate) || !positive(self.max_rate) {
            return Err(Error::InvalidConfig("min_rate/max_rate 必须为正数".into()));
        }
        if self.min_rate > self.max_rate {
            return Err(Error::InvalidConfig("min_rate 不能大于 max_rate".into()));
        }
        if !positive(self.startup_gain) || !positive(self.probe_gain) {
            return Err(Error::InvalidConfig("增益必须为正数".into()));
        }
        if !(self.backoff_factor > 0.0 && self.backoff_factor < 1.0) {
            return Err(Error::InvalidConfig(
                "backoff_factor 必须在 (0, 1) 区间".into(),
            ));
        }
        if !(self.delay_backoff_factor > 0.0 && self.delay_backoff_factor < 1.0) {
            return Err(Error::InvalidConfig(
                "delay_backoff_factor 必须在 (0, 1) 区间".into(),
            ));
        }
        if !non_negative(self.additive_increase) {
            return Err(Error::InvalidConfig("additive_increase 不能为负数".into()));
        }
        if !non_negative(self.queue_target) {
            return Err(Error::InvalidConfig("queue_target 不能为负数".into()));
        }
        if self.rtt_window.is_zero() || self.bandwidth_window.is_zero() {
            return Err(Error::InvalidConfig("时间窗必须大于 0".into()));
        }
        if self.bandwidth_buckets == 0 {
            return Err(Error::InvalidConfig("bandwidth_buckets 至少为 1".into()));
        }
        if self.probe_interval.is_zero() || self.probe_duration.is_zero() {
            return Err(Error::InvalidConfig(
                "probe_interval 与 probe_duration 必须大于 0".into(),
            ));
        }
        if self.plateau_rounds == 0 {
            return Err(Error::InvalidConfig("plateau_rounds 至少为 1".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlState {
    Startup,

    Steady,

    Probe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliverySample {
    pub delivered_bytes: u64,

    pub interval: Duration,

    pub rtt: Duration,

    pub lost: bool,
}

impl DeliverySample {
    pub fn new(delivered_bytes: u64, interval: Duration, rtt: Duration) -> Self {
        Self {
            delivered_bytes,
            interval,
            rtt,
            lost: false,
        }
    }

    pub fn with_loss(mut self, lost: bool) -> Self {
        self.lost = lost;
        self
    }

    pub fn loss_signal(rtt: Duration) -> Self {
        Self {
            delivered_bytes: 0,
            interval: Duration::ZERO,
            rtt,
            lost: true,
        }
    }
}

#[derive(Debug)]
pub struct AdaptiveController {
    config: AdaptiveConfig,
    rtt: RttEstimator,
    bw: BandwidthEstimator,
    rate: f64,
    state: ControlState,
    last_bw: f64,
    plateau_rounds: usize,
    loss_streak: u32,
    last_adjust: Option<Instant>,
    next_probe: Option<Instant>,
    probe_deadline: Option<Instant>,
}

impl AdaptiveController {
    pub fn new(config: AdaptiveConfig) -> Result<Self> {
        config.validate()?;
        let rtt = RttEstimator::new(config.rtt_window);
        let bw = BandwidthEstimator::new(config.bandwidth_window, config.bandwidth_buckets);
        let rate = config.initial_rate;
        Ok(Self {
            config,
            rtt,
            bw,
            rate,
            state: ControlState::Startup,
            last_bw: 0.0,
            plateau_rounds: 0,
            loss_streak: 0,
            last_adjust: None,
            next_probe: None,
            probe_deadline: None,
        })
    }

    pub fn config(&self) -> &AdaptiveConfig {
        &self.config
    }

    pub fn state(&self) -> ControlState {
        self.state
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn pacing_gain(&self) -> f64 {
        match self.state {
            ControlState::Startup => self.config.startup_gain,
            ControlState::Steady => 1.0,
            ControlState::Probe => self.config.probe_gain,
        }
    }

    pub fn pacing_rate(&self) -> f64 {
        (self.rate * self.pacing_gain()).clamp(self.config.min_rate, self.config.max_rate)
    }

    pub fn estimated_bandwidth(&self) -> f64 {
        self.bw.max_bps()
    }

    pub fn rtt(&self) -> &RttEstimator {
        &self.rtt
    }

    pub fn bandwidth_estimator(&self) -> &BandwidthEstimator {
        &self.bw
    }

    pub fn loss_streak(&self) -> u32 {
        self.loss_streak
    }

    pub fn inflight_budget_bytes(&self) -> u64 {
        let base = self
            .rtt
            .min_rtt()
            .or_else(|| self.rtt.srtt())
            .unwrap_or(Duration::ZERO);
        (self.pacing_rate() * base.as_secs_f64()).round().max(0.0) as u64
    }

    pub fn next_probe_in(&self, now: Instant) -> Option<Duration> {
        self.next_probe
            .map(|deadline| deadline.saturating_duration_since(now))
    }

    pub fn on_sample(&mut self, sample: DeliverySample, now: Instant) -> f64 {
        self.rtt.sample(sample.rtt, now);
        if sample.delivered_bytes > 0 && !sample.interval.is_zero() {
            self.bw
                .add_sample(sample.delivered_bytes, sample.interval, now);
        }
        let est_bw = self.bw.max_bps();
        let queue_ratio = self.rtt.queue_ratio();

        if sample.lost {
            self.loss_streak = self.loss_streak.saturating_add(1);
            self.rate = (self.rate * self.config.backoff_factor).max(self.config.min_rate);
            self.state = ControlState::Steady;
            self.probe_deadline = None;
            self.next_probe = Some(now + self.config.probe_interval);
            self.plateau_rounds = 0;
            self.last_adjust = Some(now);
            return self.rate;
        }
        self.loss_streak = 0;

        let round = self
            .rtt
            .srtt()
            .filter(|d| !d.is_zero())
            .unwrap_or(Duration::from_millis(1));
        let round_ready = self
            .last_adjust
            .is_none_or(|t| now.saturating_duration_since(t) >= round);

        match self.state {
            ControlState::Startup => {
                if queue_ratio > self.config.queue_target {
                    self.state = ControlState::Steady;
                    self.rate =
                        (self.rate * self.config.delay_backoff_factor).max(self.config.min_rate);
                    self.next_probe = Some(now + self.config.probe_interval);
                    self.probe_deadline = None;
                    self.plateau_rounds = 0;
                    self.last_adjust = Some(now);
                } else if round_ready {
                    let growing = self.last_bw <= 0.0 || est_bw > self.last_bw * 1.25;
                    if growing {
                        let multiplied = self.rate * 1.5;
                        let target = if est_bw > 0.0 {
                            est_bw * self.config.startup_gain
                        } else {
                            0.0
                        };
                        self.rate = multiplied
                            .max(target)
                            .clamp(self.config.min_rate, self.config.max_rate);
                        self.plateau_rounds = 0;
                    } else if est_bw > 0.0 {
                        self.plateau_rounds += 1;
                        if self.plateau_rounds >= self.config.plateau_rounds {
                            let floor = est_bw.min(self.config.max_rate).max(self.config.min_rate);
                            self.rate = self.rate.max(floor).min(self.config.max_rate);
                            self.state = ControlState::Steady;
                            self.next_probe = Some(now + self.config.probe_interval);
                            self.last_bw = est_bw;
                            self.last_adjust = Some(now);
                            return self.rate;
                        }
                    }
                    if est_bw > 0.0 {
                        self.last_bw = est_bw;
                    }
                    self.last_adjust = Some(now);
                }
            }
            ControlState::Steady => {
                if round_ready {
                    if queue_ratio > self.config.queue_target {
                        self.rate = (self.rate * self.config.delay_backoff_factor)
                            .max(self.config.min_rate);
                    } else {
                        self.rate =
                            (self.rate + self.config.additive_increase).min(self.config.max_rate);
                    }
                    self.last_adjust = Some(now);
                }
                if self.next_probe.is_some_and(|deadline| now >= deadline) {
                    self.state = ControlState::Probe;
                    self.probe_deadline = Some(now + self.config.probe_duration);
                }
            }
            ControlState::Probe => {
                if queue_ratio > self.config.queue_target * 1.5 {
                    self.state = ControlState::Steady;
                    self.probe_deadline = None;
                    self.next_probe = Some(now + self.config.probe_interval);
                    self.rate =
                        (self.rate * self.config.delay_backoff_factor).max(self.config.min_rate);
                    self.last_adjust = Some(now);
                } else if self.probe_deadline.is_some_and(|deadline| now >= deadline) {
                    if est_bw > self.rate {
                        self.rate = est_bw.min(self.config.max_rate).max(self.config.min_rate);
                    }
                    self.state = ControlState::Steady;
                    self.probe_deadline = None;
                    self.next_probe = Some(now + self.config.probe_interval);
                    self.last_adjust = Some(now);
                }
            }
        }

        self.rate = self.rate.clamp(self.config.min_rate, self.config.max_rate);
        self.rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    fn sample(bytes: u64, interval_ms: u64, rtt_ms: u64) -> DeliverySample {
        DeliverySample::new(bytes, ms(interval_ms), ms(rtt_ms))
    }

    fn test_config(initial: f64) -> AdaptiveConfig {
        AdaptiveConfig {
            probe_interval: ms(100),
            probe_duration: ms(40),
            additive_increase: 10_000.0,
            plateau_rounds: 1,
            ..AdaptiveConfig::new(initial)
        }
    }

    #[test]
    fn invalid_configs_are_rejected() {
        let base = AdaptiveConfig::new(1_000_000.0);
        assert!(AdaptiveController::new(base.clone()).is_ok());

        let bad_min = AdaptiveConfig {
            min_rate: -1.0,
            ..base.clone()
        };
        assert!(matches!(
            AdaptiveController::new(bad_min).unwrap_err(),
            Error::InvalidConfig(_)
        ));
        let bad_bounds = AdaptiveConfig {
            min_rate: 10.0,
            max_rate: 5.0,
            ..base.clone()
        };
        assert!(AdaptiveController::new(bad_bounds).is_err());
        let bad_backoff = AdaptiveConfig {
            backoff_factor: 1.5,
            ..base.clone()
        };
        assert!(AdaptiveController::new(bad_backoff).is_err());
        let bad_window = AdaptiveConfig {
            bandwidth_window: Duration::ZERO,
            ..base.clone()
        };
        assert!(AdaptiveController::new(bad_window).is_err());
        let bad_plateau = AdaptiveConfig {
            plateau_rounds: 0,
            ..base
        };
        assert!(AdaptiveController::new(bad_plateau).is_err());
    }

    #[test]
    fn startup_grows_exponentially_while_bandwidth_increases() {
        let mut c = AdaptiveController::new(AdaptiveConfig::new(100_000.0)).unwrap();
        assert_eq!(c.state(), ControlState::Startup);
        let mut t = Instant::now();
        let mut last = c.rate();

        for i in 1..=4u64 {
            t += ms(20);
            let rate = c.on_sample(sample(100_000 * i, 100, 10), t);
            assert!(rate > last, "启动阶段速率应持续增长: {last} -> {rate}");
            last = rate;
            assert_eq!(c.state(), ControlState::Startup);
            assert_eq!(c.pacing_gain(), 1.8);
        }
        assert!(last > 5_000_000.0, "速率应快速增长: {last}");
        assert!(c.estimated_bandwidth() > 0.0);
        assert!(c.pacing_rate() >= c.rate());
    }

    #[test]
    fn startup_exits_to_steady_on_bandwidth_plateau() {
        let mut c = AdaptiveController::new(test_config(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        let mut t = t0;

        c.on_sample(sample(100_000, 100, 10), t);
        assert_eq!(c.state(), ControlState::Startup);
        let grown = c.rate();

        t += ms(20);
        let rate = c.on_sample(sample(100_000, 100, 10), t);
        assert_eq!(c.state(), ControlState::Steady);
        assert!(rate >= grown * 0.999);
        assert_eq!(c.pacing_gain(), 1.0);
        assert!(c.next_probe_in(t).is_some());
    }

    #[test]
    fn startup_exits_on_queueing_delay_and_soft_backs_off() {
        let mut c = AdaptiveController::new(AdaptiveConfig::new(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 10), t0);
        let before = c.rate();
        assert_eq!(c.state(), ControlState::Startup);

        let rate = c.on_sample(sample(100_000, 100, 16), t0 + ms(20));
        assert_eq!(c.state(), ControlState::Steady);
        assert!((rate - before * 0.85).abs() < 1.0, "{before} -> {rate}");
    }

    #[test]
    fn loss_causes_immediate_multiplicative_backoff() {
        let mut c = AdaptiveController::new(test_config(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 10), t0);
        let before = c.rate();

        let rate = c.on_sample(DeliverySample::loss_signal(ms(10)), t0 + ms(1));
        assert_eq!(c.state(), ControlState::Steady);
        assert_eq!(c.loss_streak(), 1);
        assert!((rate - before * 0.7).abs() < 1.0, "{before} -> {rate}");

        let rate2 = c.on_sample(DeliverySample::loss_signal(ms(10)), t0 + ms(2));
        assert_eq!(c.loss_streak(), 2);
        assert!(rate2 < rate);
        for _ in 0..50 {
            c.on_sample(DeliverySample::loss_signal(ms(10)), t0 + ms(3));
        }
        assert_eq!(c.rate(), c.config().min_rate);
    }

    #[test]
    fn steady_additive_increase_per_round() {
        let mut c = AdaptiveController::new(test_config(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 10), t0);
        c.on_sample(sample(100_000, 100, 10), t0 + ms(20));
        assert_eq!(c.state(), ControlState::Steady);
        let before = c.rate();

        let rate = c.on_sample(sample(100_000, 100, 10), t0 + ms(45));
        assert!(
            (rate - (before + 10_000.0)).abs() < 1.0,
            "{before} -> {rate}"
        );

        let rate_same = c.on_sample(sample(100_000, 100, 10), t0 + ms(48));
        assert_eq!(rate_same, rate);
    }

    #[test]
    fn steady_delay_backoff_on_queue_growth() {
        let mut c = AdaptiveController::new(test_config(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 10), t0);
        c.on_sample(sample(100_000, 100, 10), t0 + ms(20));
        assert_eq!(c.state(), ControlState::Steady);
        let before = c.rate();

        let rate = c.on_sample(sample(100_000, 100, 18), t0 + ms(45));
        assert!((rate - before * 0.85).abs() < 1.0, "{before} -> {rate}");
        assert_eq!(c.state(), ControlState::Steady);
    }

    #[test]
    fn probe_phase_raises_gain_and_adopts_higher_bandwidth() {
        let mut c = AdaptiveController::new(test_config(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 10), t0);
        c.on_sample(sample(100_000, 100, 10), t0 + ms(20));
        assert_eq!(c.state(), ControlState::Steady);

        let rate_before_probe = c.on_sample(sample(100_000, 100, 10), t0 + ms(125));
        assert_eq!(c.state(), ControlState::Probe);
        assert_eq!(c.pacing_gain(), 1.25);
        assert!(c.pacing_rate() > c.rate());

        let t_probe = t0 + ms(130);
        let _ = c.on_sample(sample(200_000, 100, 10), t_probe);

        let rate_after = c.on_sample(sample(100_000, 100, 10), t_probe + ms(45));
        assert_eq!(c.state(), ControlState::Steady);
        assert_eq!(c.pacing_gain(), 1.0);
        assert!(
            rate_after >= 2_000_000.0,
            "应采纳探测到的更高带宽: {rate_after}"
        );
        assert!(c.estimated_bandwidth() >= 2_000_000.0);
        assert!(rate_before_probe > 0.0);
    }

    #[test]
    fn probe_aborts_when_queue_builds_up() {
        let mut c = AdaptiveController::new(test_config(1_000_000.0)).unwrap();
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 10), t0);
        c.on_sample(sample(100_000, 100, 10), t0 + ms(20));
        c.on_sample(sample(100_000, 100, 10), t0 + ms(125));
        assert_eq!(c.state(), ControlState::Probe);
        let before = c.rate();

        let rate = c.on_sample(sample(100_000, 100, 26), t0 + ms(130));
        assert_eq!(c.state(), ControlState::Steady);
        assert_eq!(c.pacing_gain(), 1.0);
        assert!((rate - before * 0.85).abs() < 1.0, "{before} -> {rate}");
    }

    #[test]
    fn rate_is_clamped_to_configured_bounds() {
        let config = AdaptiveConfig {
            max_rate: 2_000_000.0,
            min_rate: 500_000.0,
            additive_increase: 400_000.0,
            ..test_config(1_000_000.0)
        };
        let mut c = AdaptiveController::new(config).unwrap();
        let t0 = Instant::now();

        let rate = c.on_sample(sample(500_000, 100, 10), t0);
        assert!(rate <= 2_000_000.0);

        c.on_sample(sample(500_000, 100, 10), t0 + ms(20));
        for i in 1..=20u64 {
            c.on_sample(sample(500_000, 100, 10), t0 + ms(20 + i * 20));
        }
        assert_eq!(c.rate(), 2_000_000.0);
        assert!(c.pacing_rate() <= 2_000_000.0);

        for _ in 0..20 {
            c.on_sample(DeliverySample::loss_signal(ms(10)), t0 + ms(500));
        }
        assert_eq!(c.rate(), 500_000.0);
    }

    #[test]
    fn inflight_budget_follows_bdp() {
        let mut c = AdaptiveController::new(AdaptiveConfig::new(1_000_000.0)).unwrap();
        assert_eq!(c.inflight_budget_bytes(), 0);
        let t0 = Instant::now();
        c.on_sample(sample(100_000, 100, 20), t0);

        let expected = (c.pacing_rate() * 0.020).round() as u64;
        assert_eq!(c.inflight_budget_bytes(), expected);
        assert!(expected > 0);
        assert!(c.rtt().min_rtt().is_some());
    }
}
