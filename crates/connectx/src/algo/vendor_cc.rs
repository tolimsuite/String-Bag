use queen::congestion::{Bbr, BbrPhase, Cubic, Reno};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VendorCcKind {
    Reno,
    Cubic,
    Bbr,
}

impl VendorCcKind {
    pub const ALL: [VendorCcKind; 3] = [VendorCcKind::Reno, VendorCcKind::Cubic, VendorCcKind::Bbr];

    pub fn name(self) -> &'static str {
        match self {
            VendorCcKind::Reno => "reno",
            VendorCcKind::Cubic => "cubic",
            VendorCcKind::Bbr => "bbr",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "reno" => Some(VendorCcKind::Reno),
            "cubic" => Some(VendorCcKind::Cubic),
            "bbr" => Some(VendorCcKind::Bbr),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum VendorCc {
    Reno(Reno),
    Cubic(Cubic),
    Bbr(Bbr),
}

impl VendorCc {
    pub fn new(kind: VendorCcKind, mss: u32, initial_cwnd: u32) -> Self {
        let mss = mss.max(1);
        let initial = initial_cwnd.max(1);
        match kind {
            VendorCcKind::Reno => VendorCc::Reno(Reno::new(mss, initial)),
            VendorCcKind::Cubic => VendorCc::Cubic(Cubic::new(mss, initial, 0.4, 0.7)),
            VendorCcKind::Bbr => VendorCc::Bbr(Bbr::new(mss, initial)),
        }
    }

    pub fn kind(&self) -> VendorCcKind {
        match self {
            VendorCc::Reno(_) => VendorCcKind::Reno,
            VendorCc::Cubic(_) => VendorCcKind::Cubic,
            VendorCc::Bbr(_) => VendorCcKind::Bbr,
        }
    }

    pub fn window(&self) -> u32 {
        match self {
            VendorCc::Reno(r) => r.window(),
            VendorCc::Cubic(c) => c.window(),
            VendorCc::Bbr(b) => b.window(),
        }
    }

    pub fn on_ack(&mut self, delivery_rate: f64, rtt: f64) {
        match self {
            VendorCc::Reno(r) => r.on_ack(),
            VendorCc::Cubic(c) => c.on_ack(rtt),
            VendorCc::Bbr(b) => b.on_ack(delivery_rate, rtt),
        }
    }

    pub fn on_dup_ack(&mut self) {
        if let VendorCc::Reno(r) = self {
            r.on_dup_ack();
        }
    }

    pub fn on_loss(&mut self) {
        match self {
            VendorCc::Reno(r) => r.on_timeout(),
            VendorCc::Cubic(c) => c.on_loss(),
            VendorCc::Bbr(b) => b.enter_probe_rtt(),
        }
    }

    pub fn state_name(&self) -> &'static str {
        match self {
            VendorCc::Reno(r) => r.state_name(),
            VendorCc::Cubic(c) => {
                if c.is_slow_start() {
                    "slow_start"
                } else {
                    "congestion_avoidance"
                }
            }
            VendorCc::Bbr(b) => match b.phase {
                BbrPhase::Startup => "startup",
                BbrPhase::Drain => "drain",
                BbrPhase::ProbeBw => "probe_bw",
                BbrPhase::ProbeRtt => "probe_rtt",
            },
        }
    }

    pub fn pacing_rate(&self) -> Option<f64> {
        match self {
            VendorCc::Bbr(b) => Some(b.pacing_rate()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_names_roundtrip() {
        for kind in VendorCcKind::ALL {
            assert_eq!(VendorCcKind::parse(kind.name()), Some(kind));
        }
        assert_eq!(VendorCcKind::parse("unknown"), None);
    }

    #[test]
    fn reno_slow_start_grows_on_ack() {
        let mut cc = VendorCc::new(VendorCcKind::Reno, 1460, 1460);
        assert_eq!(cc.window(), 1460);
        cc.on_ack(0.0, 0.0);
        assert_eq!(cc.window(), 2920);
        cc.on_loss();
        assert_eq!(cc.window(), 1460);
        assert_eq!(cc.state_name(), "slow_start");
    }

    #[test]
    fn cubic_grows_and_backs_off() {
        let mut cc = VendorCc::new(VendorCcKind::Cubic, 1460, 1460);
        cc.on_ack(100_000.0, 0.01);
        let grown = cc.window();
        assert!(grown > 1460);
        cc.on_loss();
        assert!(cc.window() < grown);
        assert_eq!(cc.state_name(), "congestion_avoidance");
        assert!(cc.pacing_rate().is_none());
    }

    #[test]
    fn bbr_tracks_bandwidth_and_rtt() {
        let mut cc = VendorCc::new(VendorCcKind::Bbr, 1460, 1460);
        cc.on_ack(10_000.0, 0.05);
        assert_eq!(cc.state_name(), "startup");
        assert!(cc.pacing_rate().unwrap() > 0.0);
        cc.on_loss();
        assert_eq!(cc.state_name(), "probe_rtt");
        assert_eq!(cc.window(), 4 * 1460);
    }
}
