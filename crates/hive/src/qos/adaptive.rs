use std::sync::Mutex;
use std::time::Instant;

use crate::algorithm::{AdaptiveConfig, AdaptiveController, ControlState, DeliverySample};
use crate::error::Result;

use super::pacer::SharedPacer;

#[derive(Debug)]
pub struct AdaptivePacer {
    controller: Mutex<AdaptiveController>,
    pacer: SharedPacer,
    burst_ratio: f64,
    min_burst: f64,
}

impl AdaptivePacer {
    pub fn new(config: AdaptiveConfig) -> Result<Self> {
        let controller = AdaptiveController::new(config)?;
        let burst_ratio = 0.05;
        let min_burst = 16_384.0;
        let pacing_rate = controller.pacing_rate().max(1.0);
        let burst = (pacing_rate * burst_ratio).max(min_burst);
        let pacer = SharedPacer::new(pacing_rate, burst)?;
        Ok(Self {
            controller: Mutex::new(controller),
            pacer,
            burst_ratio,
            min_burst,
        })
    }

    pub fn on_sample(&self, sample: DeliverySample) -> Result<f64> {
        self.on_sample_at(sample, Instant::now())
    }

    pub fn on_sample_at(&self, sample: DeliverySample, now: Instant) -> Result<f64> {
        let pacing_rate = {
            let mut controller = self.controller.lock().unwrap_or_else(|e| e.into_inner());
            controller.on_sample(sample, now);
            controller.pacing_rate().max(1.0)
        };
        let burst = (pacing_rate * self.burst_ratio).max(self.min_burst);
        self.pacer.set_rate(pacing_rate, burst)?;
        Ok(pacing_rate)
    }

    pub fn acquire(&self, bytes: u64) -> Result<()> {
        self.pacer.acquire(bytes)
    }

    pub fn try_acquire(&self, bytes: u64) -> bool {
        self.pacer.try_acquire(bytes)
    }

    pub fn rate(&self) -> f64 {
        self.controller
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .rate()
    }

    pub fn pacing_rate(&self) -> f64 {
        self.controller
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pacing_rate()
    }

    pub fn state(&self) -> ControlState {
        self.controller
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .state()
    }

    pub fn pacer(&self) -> &SharedPacer {
        &self.pacer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    #[test]
    fn adaptive_pacer_updates_token_bucket_rate() {
        let mut config = AdaptiveConfig::new(100_000.0);
        config.plateau_rounds = 1;
        let pacer = AdaptivePacer::new(config).unwrap();
        let initial_pacing = pacer.pacing_rate();
        assert_eq!(pacer.pacer().rate(), initial_pacing);

        let t0 = Instant::now();

        let rate = pacer
            .on_sample_at(DeliverySample::new(200_000, ms(100), ms(10)), t0)
            .unwrap();
        assert!(rate > initial_pacing * 2.0, "{rate} vs {initial_pacing}");
        assert!((pacer.pacer().rate() - rate).abs() < 1.0);
        assert!((pacer.rate() * 1.8 - rate).abs() < 1.0);
        assert_eq!(pacer.state(), ControlState::Startup);

        let _ = pacer
            .on_sample_at(DeliverySample::new(200_000, ms(100), ms(10)), t0 + ms(20))
            .unwrap();
        assert_eq!(pacer.state(), ControlState::Steady);
        assert!((pacer.pacer().rate() - pacer.rate()).abs() < 1.0);

        let before = pacer.rate();
        let after = pacer
            .on_sample_at(DeliverySample::loss_signal(ms(10)), t0 + ms(30))
            .unwrap();
        assert!((after - before * 0.7).abs() < 1.0);
    }

    #[test]
    fn adaptive_pacer_acquires_under_adaptive_rate() {
        let pacer = AdaptivePacer::new(AdaptiveConfig::new(1_000_000.0)).unwrap();

        assert!(pacer.try_acquire(16_384));
        assert!(pacer.acquire(16_384).is_ok());

        assert!(pacer.acquire(10 * 1024 * 1024).is_err());
    }

    #[test]
    fn invalid_config_is_rejected() {
        let mut config = AdaptiveConfig::new(1_000_000.0);
        config.probe_interval = Duration::ZERO;
        assert!(AdaptivePacer::new(config).is_err());
    }
}
