#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenoState {
    SlowStart,
    CongestionAvoidance,
    FastRecovery,
}

#[derive(Debug, Clone)]
pub struct Reno {
    pub cwnd: u32,
    pub ssthresh: u32,
    pub state: RenoState,
    pub dup_ack_count: u32,
    pub mss: u32,
}

impl Reno {
    pub fn new(mss: u32, initial_cwnd: u32) -> Self {
        Reno {
            cwnd: initial_cwnd,
            ssthresh: 65535,
            state: RenoState::SlowStart,
            dup_ack_count: 0,
            mss,
        }
    }

    pub fn on_ack(&mut self) {
        match self.state {
            RenoState::SlowStart => {
                self.cwnd += self.mss;
                if self.cwnd >= self.ssthresh {
                    self.state = RenoState::CongestionAvoidance;
                }
            }
            RenoState::CongestionAvoidance => {
                self.cwnd += (self.mss * self.mss) / self.cwnd.max(1);
            }
            RenoState::FastRecovery => {
                self.cwnd += self.mss;
            }
        }
        self.dup_ack_count = 0;
    }

    pub fn on_dup_ack(&mut self) {
        self.dup_ack_count += 1;
        if self.dup_ack_count == 3 && self.state != RenoState::FastRecovery {
            self.ssthresh = self.cwnd / 2;
            self.cwnd = self.ssthresh + 3 * self.mss;
            self.state = RenoState::FastRecovery;
        }
    }

    pub fn on_timeout(&mut self) {
        self.ssthresh = self.cwnd / 2;
        self.cwnd = self.mss;
        self.dup_ack_count = 0;
        self.state = RenoState::SlowStart;
    }

    pub fn on_recovery_ack(&mut self) {
        if self.state == RenoState::FastRecovery {
            self.cwnd = self.ssthresh;
            self.state = RenoState::CongestionAvoidance;
        }
    }

    pub fn window(&self) -> u32 {
        self.cwnd
    }

    pub fn state_name(&self) -> &'static str {
        match self.state {
            RenoState::SlowStart => "slow_start",
            RenoState::CongestionAvoidance => "congestion_avoidance",
            RenoState::FastRecovery => "fast_recovery",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reno_slow_start() {
        let mut reno = Reno::new(1460, 1460);
        assert_eq!(reno.state, RenoState::SlowStart);
        reno.on_ack();
        assert_eq!(reno.cwnd, 2920);
        assert_eq!(reno.state, RenoState::SlowStart);
    }

    #[test]
    fn test_reno_transition_to_avoidance() {
        let mut reno = Reno::new(1460, 1460);
        reno.ssthresh = 2920;
        reno.on_ack();
        assert_eq!(reno.state, RenoState::CongestionAvoidance);
    }

    #[test]
    fn test_reno_congestion_avoidance() {
        let mut reno = Reno::new(1460, 1460);
        reno.cwnd = 10000;
        reno.ssthresh = 5000;
        reno.state = RenoState::CongestionAvoidance;
        let prev = reno.cwnd;
        reno.on_ack();
        assert!(reno.cwnd > prev);
        assert!(reno.cwnd < prev + 1460);
    }

    #[test]
    fn test_reno_triple_dup_ack() {
        let mut reno = Reno::new(1460, 1460);
        reno.cwnd = 20000;
        reno.on_dup_ack();
        reno.on_dup_ack();
        reno.on_dup_ack();
        assert_eq!(reno.state, RenoState::FastRecovery);
        assert_eq!(reno.ssthresh, 10000);
    }

    #[test]
    fn test_reno_timeout() {
        let mut reno = Reno::new(1460, 1460);
        reno.cwnd = 20000;
        reno.state = RenoState::CongestionAvoidance;
        reno.on_timeout();
        assert_eq!(reno.state, RenoState::SlowStart);
        assert_eq!(reno.cwnd, 1460);
        assert_eq!(reno.ssthresh, 10000);
    }

    #[test]
    fn test_reno_fast_recovery_to_avoidance() {
        let mut reno = Reno::new(1460, 1460);
        reno.cwnd = 20000;
        reno.on_dup_ack();
        reno.on_dup_ack();
        reno.on_dup_ack();
        assert_eq!(reno.state, RenoState::FastRecovery);
        reno.on_recovery_ack();
        assert_eq!(reno.state, RenoState::CongestionAvoidance);
    }

    #[test]
    fn test_reno_state_name() {
        let reno = Reno::new(1460, 1460);
        assert_eq!(reno.state_name(), "slow_start");
    }
}
