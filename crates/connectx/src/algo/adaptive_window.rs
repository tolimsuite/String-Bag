use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use hive::algorithm::RttEstimator;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct AdaptiveWindowConfig {
    pub initial_window: usize,

    pub min_window: usize,

    pub max_window: usize,

    pub additive_increase: usize,

    pub backoff_factor: f64,

    pub error_backoff_factor: f64,

    pub delay_backoff_factor: f64,

    pub target_queue_ratio: f64,

    pub rtt_window: Duration,
}

impl AdaptiveWindowConfig {
    pub fn new(initial_window: usize) -> Self {
        let initial = initial_window.max(1);
        Self {
            initial_window: initial,
            min_window: 1,
            max_window: initial.saturating_mul(8).max(initial),
            additive_increase: 1,
            backoff_factor: 0.7,
            error_backoff_factor: 0.85,
            delay_backoff_factor: 0.85,
            target_queue_ratio: 0.5,
            rtt_window: Duration::from_secs(10),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.initial_window == 0 {
            return Err(Error::InvalidConfig("initial_window 至少为 1".into()));
        }
        if self.min_window == 0 {
            return Err(Error::InvalidConfig("min_window 至少为 1".into()));
        }
        if self.min_window > self.max_window {
            return Err(Error::InvalidConfig(
                "min_window 不能大于 max_window".into(),
            ));
        }
        if self.initial_window < self.min_window || self.initial_window > self.max_window {
            return Err(Error::InvalidConfig(
                "initial_window 必须在 [min_window, max_window] 范围内".into(),
            ));
        }
        if self.additive_increase == 0 {
            return Err(Error::InvalidConfig("additive_increase 至少为 1".into()));
        }
        for (name, factor) in [
            ("backoff_factor", self.backoff_factor),
            ("error_backoff_factor", self.error_backoff_factor),
            ("delay_backoff_factor", self.delay_backoff_factor),
        ] {
            if !(factor > 0.0 && factor < 1.0) {
                return Err(Error::InvalidConfig(format!("{name} 必须在 (0, 1) 区间")));
            }
        }
        if !self.target_queue_ratio.is_finite() || self.target_queue_ratio < 0.0 {
            return Err(Error::InvalidConfig(
                "target_queue_ratio 必须为非负有限数".into(),
            ));
        }
        if self.rtt_window.is_zero() {
            return Err(Error::InvalidConfig("rtt_window 必须大于 0".into()));
        }
        Ok(())
    }
}

impl Default for AdaptiveWindowConfig {
    fn default() -> Self {
        Self::new(8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowState {
    SlowStart,

    Steady,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowStats {
    pub window: usize,
    pub state: WindowState,
    pub min_window: usize,
    pub max_window: usize,
    pub in_flight: usize,
    pub waiting: usize,
    pub successes: u64,
    pub failures: u64,
    pub min_rtt_ms: Option<f64>,
    pub srtt_ms: Option<f64>,
}

#[derive(Debug)]
pub struct AdaptiveWindow {
    config: AdaptiveWindowConfig,
    rtt: RttEstimator,
    window: usize,
    state: WindowState,
    last_adjust: Option<Instant>,
    successes: u64,
    failures: u64,
}

impl AdaptiveWindow {
    pub fn new(config: AdaptiveWindowConfig) -> Result<Self> {
        config.validate()?;
        let rtt = RttEstimator::new(config.rtt_window);
        let window = config.initial_window;
        Ok(Self {
            config,
            rtt,
            window,
            state: WindowState::SlowStart,
            last_adjust: None,
            successes: 0,
            failures: 0,
        })
    }

    pub fn config(&self) -> &AdaptiveWindowConfig {
        &self.config
    }

    pub fn window(&self) -> usize {
        self.window
    }

    pub fn state(&self) -> WindowState {
        self.state
    }

    pub fn rtt(&self) -> &RttEstimator {
        &self.rtt
    }

    pub fn successes(&self) -> u64 {
        self.successes
    }

    pub fn failures(&self) -> u64 {
        self.failures
    }

    fn clamp_window(&self, value: usize) -> usize {
        value.clamp(self.config.min_window, self.config.max_window)
    }

    pub fn on_success(&mut self, rtt_sample: Duration, now: Instant) -> usize {
        self.rtt.sample(rtt_sample, now);
        self.successes += 1;

        let round = self
            .rtt
            .srtt()
            .filter(|d| !d.is_zero())
            .unwrap_or(Duration::from_millis(1));
        let round_ready = self
            .last_adjust
            .is_none_or(|t| now.saturating_duration_since(t) >= round);
        if !round_ready {
            return self.window;
        }

        let queue_ratio = self.rtt.queue_ratio();
        if queue_ratio > self.config.target_queue_ratio {
            let old = self.window;
            let mut next = ((old as f64) * self.config.delay_backoff_factor).floor() as usize;
            if next >= old && old > self.config.min_window {
                next = old - 1;
            }
            self.window = self.clamp_window(next);
            self.state = WindowState::Steady;
        } else {
            match self.state {
                WindowState::SlowStart => {
                    let grow = (self.window / 2).max(1);
                    self.window = self.clamp_window(self.window + grow);
                    if self.window >= self.config.max_window {
                        self.state = WindowState::Steady;
                    }
                }
                WindowState::Steady => {
                    self.window = self.clamp_window(self.window + self.config.additive_increase);
                }
            }
        }
        self.last_adjust = Some(now);
        self.window
    }

    pub fn on_failure(&mut self, timed_out: bool, now: Instant) -> usize {
        self.failures += 1;
        let factor = if timed_out {
            self.config.backoff_factor
        } else {
            self.config.error_backoff_factor
        };
        let old = self.window;
        let mut next = ((old as f64) * factor).floor() as usize;
        if next >= old && old > self.config.min_window {
            next = old - 1;
        }
        self.window = self.clamp_window(next);
        self.state = WindowState::Steady;
        self.last_adjust = Some(now);
        self.window
    }

    pub fn stats(&self) -> WindowStats {
        WindowStats {
            window: self.window,
            state: self.state,
            min_window: self.config.min_window,
            max_window: self.config.max_window,
            in_flight: 0,
            waiting: 0,
            successes: self.successes,
            failures: self.failures,
            min_rtt_ms: self.rtt.min_rtt().map(|d| d.as_secs_f64() * 1000.0),
            srtt_ms: self.rtt.srtt().map(|d| d.as_secs_f64() * 1000.0),
        }
    }
}

#[derive(Debug)]
struct LimiterState {
    window: AdaptiveWindow,
    in_flight: usize,
    waiting: usize,
}

#[derive(Debug)]
pub struct AdaptiveLimiter {
    state: Mutex<LimiterState>,
    available: Condvar,
}

pub struct Permit<'a> {
    limiter: &'a AdaptiveLimiter,
}

impl std::fmt::Debug for Permit<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Permit").finish_non_exhaustive()
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        {
            let mut guard = self.limiter.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.in_flight = guard.in_flight.saturating_sub(1);
        }
        self.limiter.available.notify_all();
    }
}

impl AdaptiveLimiter {
    pub fn new(config: AdaptiveWindowConfig) -> Result<Self> {
        let window = AdaptiveWindow::new(config)?;
        Ok(Self {
            state: Mutex::new(LimiterState {
                window,
                in_flight: 0,
                waiting: 0,
            }),
            available: Condvar::new(),
        })
    }

    pub fn acquire(&self) -> Permit<'_> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let limit = guard.window.window();
            if guard.in_flight < limit {
                guard.in_flight += 1;
                return Permit { limiter: self };
            }
            guard.waiting += 1;
            guard = self
                .available
                .wait(guard)
                .unwrap_or_else(|e| e.into_inner());
            guard.waiting -= 1;
        }
    }

    pub fn try_acquire(&self) -> Option<Permit<'_>> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.in_flight < guard.window.window() {
            guard.in_flight += 1;
            Some(Permit { limiter: self })
        } else {
            None
        }
    }

    pub fn record_success(&self, rtt: Duration) {
        {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.window.on_success(rtt, Instant::now());
        }
        self.available.notify_all();
    }

    pub fn record_failure(&self, timed_out: bool) {
        {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.window.on_failure(timed_out, Instant::now());
        }
        self.available.notify_all();
    }

    pub fn window(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .window
            .window()
    }

    pub fn in_flight(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .in_flight
    }

    pub fn waiting(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).waiting
    }

    pub fn state(&self) -> WindowState {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .window
            .state()
    }

    pub fn config(&self) -> AdaptiveWindowConfig {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .window
            .config()
            .clone()
    }

    pub fn stats(&self) -> WindowStats {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut stats = guard.window.stats();
        stats.in_flight = guard.in_flight;
        stats.waiting = guard.waiting;
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    fn wait_for_waiting(limiter: &AdaptiveLimiter) {
        let deadline = Instant::now() + Duration::from_secs(2);
        while limiter.waiting() == 0 && Instant::now() < deadline {
            thread::sleep(ms(1));
        }
        assert_eq!(limiter.waiting(), 1, "等待线程未进入等待状态");
    }

    #[test]
    fn config_validation() {
        assert!(AdaptiveWindow::new(AdaptiveWindowConfig::default()).is_ok());

        assert_eq!(AdaptiveWindowConfig::new(0).initial_window, 1);
        assert_eq!(AdaptiveWindowConfig::default().initial_window, 8);
        assert_eq!(AdaptiveWindowConfig::default().max_window, 64);
        assert_eq!(AdaptiveWindowConfig::default().min_window, 1);

        let bad = AdaptiveWindowConfig {
            initial_window: 0,
            ..AdaptiveWindowConfig::default()
        };
        assert!(matches!(
            AdaptiveWindow::new(bad).unwrap_err(),
            Error::InvalidConfig(_)
        ));
        let bad = AdaptiveWindowConfig {
            min_window: 0,
            ..AdaptiveWindowConfig::default()
        };
        assert!(AdaptiveWindow::new(bad).is_err());
        let bad = AdaptiveWindowConfig {
            min_window: 10,
            max_window: 5,
            initial_window: 7,
            ..AdaptiveWindowConfig::default()
        };
        assert!(AdaptiveWindow::new(bad).is_err());
        let bad = AdaptiveWindowConfig {
            initial_window: 100,
            max_window: 10,
            ..AdaptiveWindowConfig::default()
        };
        assert!(AdaptiveWindow::new(bad).is_err());
        let bad = AdaptiveWindowConfig {
            backoff_factor: 1.2,
            ..AdaptiveWindowConfig::default()
        };
        assert!(AdaptiveWindow::new(bad).is_err());
        let bad = AdaptiveWindowConfig {
            additive_increase: 0,
            ..AdaptiveWindowConfig::default()
        };
        assert!(AdaptiveWindow::new(bad).is_err());
        let bad = AdaptiveWindowConfig {
            target_queue_ratio: -0.1,
            ..AdaptiveWindowConfig::default()
        };
        assert!(AdaptiveWindow::new(bad).is_err());
    }

    #[test]
    fn slow_start_grows_each_round_and_enters_steady_at_max() {
        let config = AdaptiveWindowConfig {
            initial_window: 4,
            min_window: 1,
            max_window: 32,
            ..AdaptiveWindowConfig::new(4)
        };
        let mut w = AdaptiveWindow::new(config).unwrap();
        assert_eq!(w.window(), 4);
        assert_eq!(w.state(), WindowState::SlowStart);

        let t0 = Instant::now();

        assert_eq!(w.on_success(ms(10), t0), 6);

        assert_eq!(w.on_success(ms(10), t0 + ms(1)), 6);

        assert_eq!(w.on_success(ms(10), t0 + ms(20)), 9);

        assert_eq!(w.on_success(ms(10), t0 + ms(40)), 13);

        assert_eq!(w.on_success(ms(10), t0 + ms(60)), 19);

        assert_eq!(w.on_success(ms(10), t0 + ms(80)), 28);

        assert_eq!(w.on_success(ms(10), t0 + ms(100)), 32);
        assert_eq!(w.state(), WindowState::Steady);

        assert_eq!(w.on_success(ms(10), t0 + ms(120)), 32);
        assert_eq!(w.window(), 32);
        assert_eq!(w.successes(), 8);
    }

    #[test]
    fn queue_inflation_backs_off_and_exits_slow_start() {
        let mut w = AdaptiveWindow::new(AdaptiveWindowConfig::new(8)).unwrap();
        let t0 = Instant::now();

        assert_eq!(w.on_success(ms(10), t0), 12);

        let next = w.on_success(ms(26), t0 + ms(30));
        assert_eq!(next, 10);
        assert_eq!(w.state(), WindowState::Steady);
        assert_eq!(w.rtt().min_rtt(), Some(ms(10)));
    }

    #[test]
    fn steady_additive_increase_per_round() {
        let mut w = AdaptiveWindow::new(AdaptiveWindowConfig::new(8)).unwrap();
        let t0 = Instant::now();

        assert_eq!(w.on_failure(true, t0), 5);
        assert_eq!(w.state(), WindowState::Steady);

        assert_eq!(w.on_success(ms(10), t0 + ms(20)), 6);

        assert_eq!(w.on_success(ms(10), t0 + ms(21)), 6);
        assert_eq!(w.on_success(ms(10), t0 + ms(40)), 7);
    }

    #[test]
    fn failure_backoff_differs_for_timeout_and_other_errors() {
        let mut w = AdaptiveWindow::new(AdaptiveWindowConfig::new(10)).unwrap();
        let t0 = Instant::now();

        assert_eq!(w.on_failure(true, t0), 7);
        assert_eq!(w.state(), WindowState::Steady);

        assert_eq!(w.on_failure(false, t0 + ms(1)), 5);

        for _ in 0..20 {
            w.on_failure(true, t0 + ms(2));
        }
        assert_eq!(w.window(), 1);
        assert_eq!(w.failures(), 22);

        assert_eq!(w.on_success(ms(5), t0 + ms(100)), 2);

        let mut w = AdaptiveWindow::new(AdaptiveWindowConfig {
            initial_window: 4,
            max_window: 4,
            ..AdaptiveWindowConfig::new(4)
        })
        .unwrap();
        assert_eq!(w.on_success(ms(5), t0), 4);
        assert_eq!(w.state(), WindowState::Steady);
    }

    #[test]
    fn stats_report_rtt_and_counters() {
        let mut w = AdaptiveWindow::new(AdaptiveWindowConfig::new(8)).unwrap();
        let t0 = Instant::now();
        w.on_success(ms(12), t0);
        w.on_failure(true, t0 + ms(1));
        let stats = w.stats();
        assert_eq!(stats.successes, 1);
        assert_eq!(stats.failures, 1);
        assert_eq!(stats.min_window, 1);
        assert_eq!(stats.max_window, 64);
        assert_eq!(stats.min_rtt_ms, Some(12.0));
        assert!(stats.srtt_ms.unwrap() > 0.0);
        assert_eq!(stats.state, WindowState::Steady);
    }

    #[test]
    fn limiter_blocks_until_permit_released() {
        let limiter = Arc::new(
            AdaptiveLimiter::new(AdaptiveWindowConfig {
                initial_window: 2,
                max_window: 2,
                ..AdaptiveWindowConfig::new(2)
            })
            .unwrap(),
        );
        let p1 = limiter.acquire();
        let p2 = limiter.acquire();
        assert_eq!(limiter.in_flight(), 2);
        assert!(limiter.try_acquire().is_none());

        let limiter2 = Arc::clone(&limiter);
        let handle = thread::spawn(move || {
            let _permit = limiter2.acquire();
            limiter2.in_flight()
        });
        wait_for_waiting(&limiter);
        drop(p1);
        let in_flight_inside = handle.join().unwrap();

        assert_eq!(in_flight_inside, 2);

        assert_eq!(limiter.in_flight(), 1);
        drop(p2);
        assert_eq!(limiter.in_flight(), 0);
        assert_eq!(limiter.waiting(), 0);
    }

    #[test]
    fn limiter_grows_window_and_wakes_waiters() {
        let limiter = Arc::new(
            AdaptiveLimiter::new(AdaptiveWindowConfig {
                initial_window: 1,
                max_window: 4,
                ..AdaptiveWindowConfig::new(1)
            })
            .unwrap(),
        );
        let permit = limiter.try_acquire().unwrap();
        let limiter2 = Arc::clone(&limiter);
        let handle = thread::spawn(move || {
            let _permit = limiter2.acquire();
            true
        });
        wait_for_waiting(&limiter);

        limiter.record_success(ms(10));
        assert!(limiter.window() >= 2);
        assert!(handle.join().unwrap());
        drop(permit);
        assert_eq!(limiter.in_flight(), 0);

        let stats = limiter.stats();
        assert_eq!(stats.successes, 1);
        assert!(stats.window >= 2);
    }

    #[test]
    fn limiter_failure_shrinks_window() {
        let limiter = AdaptiveLimiter::new(AdaptiveWindowConfig::default()).unwrap();
        let before = limiter.window();
        limiter.record_failure(true);
        assert!(limiter.window() < before);
        assert_eq!(limiter.state(), WindowState::Steady);
        let stats = limiter.stats();
        assert_eq!(stats.failures, 1);
        assert_eq!(stats.in_flight, 0);
    }
}
