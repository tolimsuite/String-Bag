pub use queen::congestion;
pub use queen::kcp;
pub use queen::quic;
pub use queen::transport;

pub fn version() -> &'static str {
    queen::version()
}

pub fn congestion_algorithms() -> &'static [&'static str] {
    queen::congestion::algorithms()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queen_versions_and_algorithms() {
        assert!(!version().is_empty());
        let algos = congestion_algorithms();
        for expected in ["reno", "cubic", "bbr"] {
            assert!(
                algos.iter().any(|a| a.eq_ignore_ascii_case(expected)),
                "{algos:?}"
            );
        }
    }

    #[test]
    fn queen_congestion_controllers_run() {
        let mut reno = congestion::Reno::new(1460, 1460);
        reno.on_ack();
        assert_eq!(reno.window(), 2920);

        let mut cubic = congestion::Cubic::new(1460, 1460, 0.4, 0.7);
        cubic.on_ack(0.01);
        assert!(cubic.window() > 1460);

        let bbr = congestion::Bbr::new(1460, 1460);
        assert_eq!(bbr.window(), 1460);
    }

    #[test]
    fn queen_kcp_core_type_is_re_exported() {
        assert!(std::any::type_name::<kcp::Kcp<fn(&[u8])>>().contains("Kcp"));
    }

    #[test]
    fn queen_quic_vendor_registry_lists_upstream_stacks() {
        let names: Vec<String> = quic::vendors()
            .iter()
            .map(|v| v.name.to_ascii_lowercase())
            .collect();
        for expected in ["tquic", "quiche"] {
            assert!(names.iter().any(|n| n == expected), "{names:?}");
        }
    }
}
