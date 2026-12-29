extern crate alloc;

pub mod congestion;
pub mod kcp;
pub mod quic;
#[cfg(feature = "std")]
pub mod transport;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version() -> &'static str {
    VERSION
}

#[cfg(test)]
mod tests {
    use crate::congestion::{
        self, BandwidthEstimator, Bbr, BbrPhase, CongestionWindow, Cubic, Reno,
    };
    use crate::quic;
    use crate::{VERSION, version};

    #[test]
    fn version_is_exposed() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
        assert!(!VERSION.is_empty());
        assert_eq!(version(), VERSION);
        assert_eq!(quic::version(), VERSION);
    }

    #[test]
    fn congestion_algorithms_are_reexported_and_work() {
        assert_eq!(congestion::algorithms(), &["reno", "cubic", "bbr"]);

        let mut reno = Reno::new(1460, 1460);
        reno.on_ack();
        assert_eq!(reno.window(), 2920);

        let mut cubic = Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.ssthresh = 100_000;
        cubic.on_ack(0.1);
        assert_eq!(cubic.window(), 2920);
        assert!(cubic.is_slow_start());
        cubic.cwnd = 10_000;
        cubic.in_slow_start = false;
        cubic.on_loss();
        assert_eq!(cubic.window(), 7000);
        assert_eq!(cubic.ssthresh, 7000);

        let mut bbr = Bbr::new(1460, 1460);
        bbr.enter_drain();
        bbr.enter_probe_bw();
        assert_eq!(bbr.phase, BbrPhase::ProbeBw);
        bbr.update_bandwidth(10_000.0);
        bbr.update_rtt(0.05);
        assert_eq!(bbr.bottleneck_bw, 10_000.0);
        assert!((bbr.min_rtt - 0.05).abs() < f64::EPSILON);
        assert_eq!(bbr.pacing_rate(), 10_000.0);
        bbr.on_ack(10_000.0, 0.05);
        assert_eq!(bbr.window(), 1000);

        let mut bw = BandwidthEstimator::new(4);
        bw.add_sample(1_000.0);
        bw.add_sample(2_000.0);
        bw.add_sample(1_500.0);
        assert!(bw.is_reliable());
        assert_eq!(bw.max_bandwidth(), 2_000.0);

        let mut cw = CongestionWindow::new(1460, 1460);
        cw.increase_exponential();
        assert_eq!(cw.size, 2920);
        cw.decrease_multiplicative();
        assert_eq!(cw.size, 1460);
    }

    #[test]
    fn quic_vendors_include_tquic_quiche_msquic() {
        let vendors = quic::vendors();
        assert!(vendors.len() >= 3);
        for required in ["tquic", "quiche", "msquic"] {
            let vendor = vendors
                .iter()
                .find(|v| v.name == required)
                .unwrap_or_else(|| panic!("missing QUIC vendor: {required}"));
            assert!(!vendor.language.is_empty());
            assert!(!vendor.source_path.is_empty());
            assert!(!vendor.tls_backend.is_empty());
            assert!(!vendor.notes.is_empty());
            assert!(!vendor.compiled);
        }
    }
}
