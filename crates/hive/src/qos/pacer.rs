use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::error::{Error, Result};

#[derive(Debug)]
struct PacerState {
    tokens: f64,
    last: Instant,
}

#[derive(Debug)]
pub struct Pacer {
    state: Mutex<PacerState>,
    rate: f64,
    burst: f64,
}

impl Pacer {
    pub fn new(rate_bytes_per_sec: f64, burst_bytes: f64) -> Result<Self> {
        if !rate_bytes_per_sec.is_finite() || rate_bytes_per_sec <= 0.0 {
            return Err(Error::InvalidConfig("限速速率必须为正数".into()));
        }
        if !burst_bytes.is_finite() || burst_bytes <= 0.0 {
            return Err(Error::InvalidConfig("突发容量必须为正数".into()));
        }
        Ok(Self {
            state: Mutex::new(PacerState {
                tokens: burst_bytes,
                last: Instant::now(),
            }),
            rate: rate_bytes_per_sec,
            burst: burst_bytes,
        })
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn burst(&self) -> f64 {
        self.burst
    }

    fn refill(&self, state: &mut PacerState) {
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(state.last).as_secs_f64();
        if elapsed > 0.0 {
            state.tokens = (state.tokens + elapsed * self.rate).min(self.burst);
            state.last = now;
        }
    }

    pub fn try_acquire(&self, bytes: u64) -> bool {
        let need = bytes as f64;
        if need > self.burst {
            return false;
        }
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.refill(&mut state);
        if state.tokens >= need {
            state.tokens -= need;
            true
        } else {
            false
        }
    }

    pub fn acquire(&self, bytes: u64) -> Result<()> {
        if bytes == 0 {
            return Ok(());
        }
        let need = bytes as f64;
        if need > self.burst {
            return Err(Error::InvalidInput(format!(
                "单次限速申请 {bytes} 字节超过突发容量 {} 字节",
                self.burst
            )));
        }
        loop {
            let wait = {
                let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
                self.refill(&mut state);
                if state.tokens >= need {
                    state.tokens -= need;
                    return Ok(());
                }
                let missing = need - state.tokens;
                Duration::from_secs_f64(missing / self.rate)
            };
            std::thread::sleep(wait.max(Duration::from_micros(50)));
        }
    }

    pub fn available(&self) -> f64 {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.refill(&mut state);
        state.tokens
    }

    pub fn delay_for(&self, bytes: u64) -> Result<Duration> {
        let need = bytes as f64;
        if need > self.burst {
            return Err(Error::InvalidInput(format!(
                "单次限速申请 {bytes} 字节超过突发容量 {} 字节",
                self.burst
            )));
        }
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.refill(&mut state);
        let missing = (need - state.tokens).max(0.0);
        Ok(Duration::from_secs_f64(missing / self.rate))
    }
}

#[derive(Debug)]
pub struct SharedPacer {
    inner: Mutex<SharedPacerState>,
    wake: Condvar,
}

#[derive(Debug)]
struct SharedPacerState {
    rate: f64,
    burst: f64,
    tokens: f64,
    last: Instant,
}

impl SharedPacer {
    pub fn new(rate_bytes_per_sec: f64, burst_bytes: f64) -> Result<Self> {
        validate_pacer_params(rate_bytes_per_sec, burst_bytes)?;
        Ok(Self {
            inner: Mutex::new(SharedPacerState {
                rate: rate_bytes_per_sec,
                burst: burst_bytes,
                tokens: burst_bytes,
                last: Instant::now(),
            }),
            wake: Condvar::new(),
        })
    }

    fn refill(state: &mut SharedPacerState) {
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(state.last).as_secs_f64();
        if elapsed > 0.0 {
            state.tokens = (state.tokens + elapsed * state.rate).min(state.burst);
            state.last = now;
        }
    }

    pub fn rate(&self) -> f64 {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).rate
    }

    pub fn burst(&self) -> f64 {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).burst
    }

    pub fn try_acquire(&self, bytes: u64) -> bool {
        let need = bytes as f64;
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if need > state.burst {
            return false;
        }
        Self::refill(&mut state);
        if state.tokens >= need {
            state.tokens -= need;
            true
        } else {
            false
        }
    }

    pub fn acquire(&self, bytes: u64) -> Result<()> {
        if bytes == 0 {
            return Ok(());
        }
        let need = bytes as f64;
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if need > state.burst {
            return Err(Error::InvalidInput(format!(
                "单次限速申请 {bytes} 字节超过突发容量 {} 字节",
                state.burst
            )));
        }
        loop {
            Self::refill(&mut state);
            if state.tokens >= need {
                state.tokens -= need;
                return Ok(());
            }
            let wait = Duration::from_secs_f64((need - state.tokens) / state.rate);
            let (guard, _timeout) = self
                .wake
                .wait_timeout(state, wait.max(Duration::from_micros(50)))
                .unwrap_or_else(|e| e.into_inner());
            state = guard;
        }
    }

    pub fn set_rate(&self, rate_bytes_per_sec: f64, burst_bytes: f64) -> Result<()> {
        validate_pacer_params(rate_bytes_per_sec, burst_bytes)?;
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::refill(&mut state);
        state.rate = rate_bytes_per_sec;
        state.burst = burst_bytes;
        state.tokens = state.tokens.min(burst_bytes);
        drop(state);
        self.wake.notify_all();
        Ok(())
    }

    pub fn delay_for(&self, bytes: u64) -> Result<Duration> {
        let need = bytes as f64;
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if need > state.burst {
            return Err(Error::InvalidInput(format!(
                "单次限速申请 {bytes} 字节超过突发容量 {} 字节",
                state.burst
            )));
        }
        Self::refill(&mut state);
        let missing = (need - state.tokens).max(0.0);
        Ok(Duration::from_secs_f64(missing / state.rate))
    }
}

fn validate_pacer_params(rate: f64, burst: f64) -> Result<()> {
    if !rate.is_finite() || rate <= 0.0 {
        return Err(Error::InvalidConfig("限速速率必须为正数".into()));
    }
    if !burst.is_finite() || burst <= 0.0 {
        return Err(Error::InvalidConfig("突发容量必须为正数".into()));
    }
    Ok(())
}
