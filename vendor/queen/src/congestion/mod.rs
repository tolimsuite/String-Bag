pub mod bandwidth;
pub mod bbr;
pub mod cubic;
pub mod reno;
pub mod window;

pub use bandwidth::BandwidthEstimator;
pub use bbr::{Bbr, BbrPhase};
pub use cubic::Cubic;
pub use reno::{Reno, RenoState};
pub use window::CongestionWindow;

pub fn algorithms() -> &'static [&'static str] {
    &["reno", "cubic", "bbr"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn algorithms_lists_supported_names() {
        assert_eq!(algorithms(), &["reno", "cubic", "bbr"]);
    }

    #[test]
    fn reno_slow_start_doubles_window() {
        let mut reno = Reno::new(1460, 1460);
        assert_eq!(reno.window(), 1460);
        assert_eq!(reno.state_name(), "slow_start");

        reno.on_ack();
        assert_eq!(reno.window(), 2920);
        assert_eq!(reno.state_name(), "slow_start");

        reno.on_ack();
        assert_eq!(reno.window(), 4380);
    }

    #[test]
    fn reno_timeout_resets_to_one_mss() {
        let mut reno = Reno::new(1460, 1460);
        reno.cwnd = 20000;
        reno.on_timeout();
        assert_eq!(reno.window(), 1460);
        assert_eq!(reno.ssthresh, 10000);
        assert_eq!(reno.state_name(), "slow_start");
    }

    #[test]
    fn cubic_slow_start_and_loss_basics() {
        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        assert!(cubic.is_slow_start());

        cubic.ssthresh = 5000;
        cubic.on_ack(0.1);
        assert_eq!(cubic.window(), 2920);
        assert!(cubic.is_slow_start());

        cubic.cwnd = 10000;
        cubic.in_slow_start = false;
        cubic.on_loss();
        assert_eq!(cubic.ssthresh, 7000);
        assert_eq!(cubic.window(), 7000);
        assert_eq!(cubic.w_max, 10000.0);
        assert!(!cubic.is_slow_start());
    }

    #[test]
    fn bbr_bandwidth_rtt_and_phase_basics() {
        let mut bbr = Bbr::new(1460, 1460);
        assert_eq!(bbr.phase, BbrPhase::Startup);
        assert_eq!(bbr.window(), 1460);

        bbr.update_bandwidth(10_000.0);
        bbr.update_bandwidth(8_000.0);
        assert_eq!(bbr.bottleneck_bw, 10_000.0);

        bbr.update_rtt(0.05);
        bbr.update_rtt(0.03);
        bbr.update_rtt(0.10);
        assert!((bbr.min_rtt - 0.03).abs() < f64::EPSILON);

        assert!((bbr.bdp() - 300.0).abs() < 1e-9);
        assert_eq!(bbr.target_cwnd(), 600);

        bbr.enter_drain();
        assert_eq!(bbr.phase, BbrPhase::Drain);
        bbr.enter_probe_bw();
        assert_eq!(bbr.phase, BbrPhase::ProbeBw);
        bbr.enter_probe_rtt();
        assert_eq!(bbr.phase, BbrPhase::ProbeRtt);
        assert_eq!(bbr.window(), 4 * 1460);
    }

    #[test]
    fn bandwidth_estimator_and_congestion_window_are_reexported() {
        let mut bw = BandwidthEstimator::new(3);
        bw.add_sample(100.0);
        bw.add_sample(200.0);
        bw.add_sample(150.0);
        assert_eq!(bw.sample_count(), 3);
        assert_eq!(bw.max_bandwidth(), 200.0);
        assert!(bw.is_reliable());
        assert!((bw.smoothed_bandwidth() - 150.0).abs() < 0.01);

        let mut cw = CongestionWindow::new(1460, 1460);
        cw.increase_exponential();
        assert_eq!(cw.size, 2920);
        cw.decrease_multiplicative();
        assert_eq!(cw.size, 1460);
    }
}
