#[derive(Debug, Clone)]
pub struct Cubic {
    pub cwnd: u32,
    pub ssthresh: u32,
    pub w_max: f64,
    pub c: f64,
    pub beta: f64,
    pub epoch_start: f64,
    pub mss: u32,
    pub in_slow_start: bool,
}

impl Cubic {
    pub fn new(mss: u32, initial_cwnd: u32, c: f64, beta: f64) -> Self {
        Cubic {
            cwnd: initial_cwnd,
            ssthresh: 65535,
            w_max: 0.0,
            c,
            beta,
            epoch_start: 0.0,
            mss,
            in_slow_start: true,
        }
    }

    pub fn on_ack(&mut self, rtt_elapsed: f64) {
        if self.in_slow_start {
            self.cwnd += self.mss;
            if self.cwnd >= self.ssthresh {
                self.in_slow_start = false;
                self.epoch_start = rtt_elapsed;
                self.w_max = self.cwnd as f64;
            }
            return;
        }

        let k = ((self.w_max * (1.0 - self.beta) / self.c).max(0.0)).cbrt();
        let t = rtt_elapsed - self.epoch_start;
        let w_t = self.c * (t - k).powi(3) + self.w_max;
        let target = w_t.max(1.0) as u32;

        if self.cwnd < target {
            self.cwnd += (self.mss * self.mss) / self.cwnd.max(1);
        }
    }

    pub fn on_loss(&mut self) {
        self.w_max = self.cwnd as f64;
        self.ssthresh = ((self.cwnd as f64) * self.beta) as u32;
        self.cwnd = self.ssthresh.max(self.mss);
        self.epoch_start = 0.0;
        self.in_slow_start = false;
    }

    pub fn window(&self) -> u32 {
        self.cwnd
    }

    pub fn is_slow_start(&self) -> bool {
        self.in_slow_start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cubic_new() {
        let cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        assert_eq!(cubic.cwnd, 1460);
        assert!(cubic.in_slow_start);
        assert_eq!(cubic.c, 0.4);
    }

    #[test]
    fn test_cubic_slow_start_growth() {
        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.ssthresh = 5000;
        cubic.on_ack(0.1);
        assert_eq!(cubic.cwnd, 2920);
        assert!(cubic.in_slow_start);
    }

    #[test]
    fn test_cubic_loss() {
        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.cwnd = 10000;
        cubic.in_slow_start = false;
        cubic.on_loss();
        assert_eq!(cubic.ssthresh, 7000);
        assert!(!cubic.in_slow_start);
        assert_eq!(cubic.w_max, 10000.0);
    }

    #[test]
    fn test_cubic_congestion_avoidance() {
        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.cwnd = 10000;
        cubic.ssthresh = 5000;
        cubic.in_slow_start = false;
        cubic.epoch_start = 0.0;
        cubic.w_max = 10000.0;
        let prev = cubic.cwnd;
        cubic.on_ack(1.0);

        assert!(cubic.cwnd >= prev);
    }

    #[test]
    fn test_cubic_multiple_losses() {
        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.cwnd = 10000;
        cubic.in_slow_start = false;
        cubic.on_loss();
        let first_thresh = cubic.ssthresh;
        cubic.on_loss();
        assert!(cubic.ssthresh < first_thresh);
    }

    #[test]
    fn test_cubic_beta_factor() {
        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.cwnd = 10000;
        cubic.in_slow_start = false;
        cubic.on_loss();
        assert_eq!(cubic.ssthresh, 7000);
    }
}
