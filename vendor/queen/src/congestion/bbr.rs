#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BbrPhase {
    Startup,
    Drain,
    ProbeBw,
    ProbeRtt,
}

#[derive(Debug, Clone)]
pub struct Bbr {
    pub phase: BbrPhase,
    pub bottleneck_bw: f64,
    pub min_rtt: f64,
    pub cwnd: u32,
    pub mss: u32,
    pub pacing_gain: f64,
    pub cwnd_gain: f64,
    pub cycle_count: u32,
}

impl Bbr {
    pub fn new(mss: u32, initial_cwnd: u32) -> Self {
        Bbr {
            phase: BbrPhase::Startup,
            bottleneck_bw: 0.0,
            min_rtt: f64::MAX,
            cwnd: initial_cwnd,
            mss,
            pacing_gain: 2.0 / 3.0,
            cwnd_gain: 2.0,
            cycle_count: 0,
        }
    }

    pub fn update_bandwidth(&mut self, delivery_rate: f64) {
        if delivery_rate > self.bottleneck_bw {
            self.bottleneck_bw = delivery_rate;
        }
    }

    pub fn update_rtt(&mut self, rtt: f64) {
        if rtt < self.min_rtt {
            self.min_rtt = rtt;
        }
    }

    pub fn bdp(&self) -> f64 {
        self.bottleneck_bw * self.min_rtt
    }

    pub fn target_cwnd(&self) -> u32 {
        let bdp = self.bdp();
        (bdp * self.cwnd_gain) as u32
    }

    pub fn pacing_rate(&self) -> f64 {
        self.bottleneck_bw * self.pacing_gain
    }

    pub fn enter_drain(&mut self) {
        self.phase = BbrPhase::Drain;
        self.pacing_gain = 1.0 / 2.0;
    }

    pub fn enter_probe_bw(&mut self) {
        self.phase = BbrPhase::ProbeBw;
        self.pacing_gain = 1.0;
        self.cwnd_gain = 2.0;
        self.cycle_count += 1;
    }

    pub fn enter_probe_rtt(&mut self) {
        self.phase = BbrPhase::ProbeRtt;
        self.cwnd = 4 * self.mss;
    }

    pub fn on_ack(&mut self, delivery_rate: f64, rtt: f64) {
        self.update_bandwidth(delivery_rate);
        self.update_rtt(rtt);
        let target = self.target_cwnd();
        if self.cwnd < target {
            self.cwnd += self.mss;
        } else if self.cwnd > target && self.phase != BbrPhase::ProbeRtt {
            self.cwnd = target;
        }
    }

    pub fn window(&self) -> u32 {
        self.cwnd
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bbr_new() {
        let bbr = Bbr::new(1460, 1460);
        assert_eq!(bbr.phase, BbrPhase::Startup);
        assert_eq!(bbr.cwnd, 1460);
    }

    #[test]
    fn test_bbr_bandwidth_update() {
        let mut bbr = Bbr::new(1460, 1460);
        bbr.update_bandwidth(1000.0);
        assert_eq!(bbr.bottleneck_bw, 1000.0);
        bbr.update_bandwidth(800.0);
        assert_eq!(bbr.bottleneck_bw, 1000.0);
        bbr.update_bandwidth(1500.0);
        assert_eq!(bbr.bottleneck_bw, 1500.0);
    }

    #[test]
    fn test_bbr_rtt_update() {
        let mut bbr = Bbr::new(1460, 1460);
        bbr.update_rtt(0.05);
        assert!((bbr.min_rtt - 0.05).abs() < f64::EPSILON);
        bbr.update_rtt(0.03);
        assert!((bbr.min_rtt - 0.03).abs() < f64::EPSILON);
        bbr.update_rtt(0.1);
        assert!((bbr.min_rtt - 0.03).abs() < f64::EPSILON);
    }

    #[test]
    fn test_bbr_bdp() {
        let mut bbr = Bbr::new(1460, 1460);
        bbr.bottleneck_bw = 10000.0;
        bbr.min_rtt = 0.05;
        let bdp = bbr.bdp();
        assert!((bdp - 500.0).abs() < 1.0);
    }

    #[test]
    fn test_bbr_target_cwnd() {
        let mut bbr = Bbr::new(1460, 1460);
        bbr.bottleneck_bw = 10000.0;
        bbr.min_rtt = 0.05;
        let target = bbr.target_cwnd();
        assert_eq!(target, 1000);
    }

    #[test]
    fn test_bbr_phase_transitions() {
        let mut bbr = Bbr::new(1460, 1460);
        assert_eq!(bbr.phase, BbrPhase::Startup);
        bbr.enter_drain();
        assert_eq!(bbr.phase, BbrPhase::Drain);
        bbr.enter_probe_bw();
        assert_eq!(bbr.phase, BbrPhase::ProbeBw);
        assert_eq!(bbr.cycle_count, 1);
        bbr.enter_probe_rtt();
        assert_eq!(bbr.phase, BbrPhase::ProbeRtt);
        assert_eq!(bbr.cwnd, 4 * 1460);
    }

    #[test]
    fn test_bbr_pacing_rate() {
        let mut bbr = Bbr::new(1460, 1460);
        bbr.bottleneck_bw = 5000.0;
        bbr.pacing_gain = 1.25;
        let rate = bbr.pacing_rate();
        assert!((rate - 6250.0).abs() < 1.0);
    }

    #[test]
    fn test_bbr_on_ack() {
        let mut bbr = Bbr::new(1460, 1460);
        bbr.on_ack(10000.0, 0.05);
        assert_eq!(bbr.bottleneck_bw, 10000.0);
        assert!((bbr.min_rtt - 0.05).abs() < f64::EPSILON);

        assert_eq!(bbr.cwnd, 1000);
    }
}
