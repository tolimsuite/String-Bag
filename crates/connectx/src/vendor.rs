pub use crate::algo::vendor_cc::{VendorCc, VendorCcKind};
pub use hive::transport::{KcpConfig, KcpNoDelay, KcpSession};
pub use hive::vendor::nest;
pub use hive::vendor::queen;
pub use hive::vendor::trochilus;

use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VendorSelfCheck {
    pub nest_version: String,
    pub nest_kcp_roundtrip_ok: bool,
    pub nest_msquic_self_test_ok: bool,
    pub nest_netfast_self_test_ok: bool,
    pub nest_msquic_toeplitz_hash: u32,
    pub nest_netfast_hash: u32,
    pub trochilus_version: String,
    pub trochilus_echo_roundtrip_ok: bool,
    pub trochilus_xtcp_self_test_ok: bool,
    pub queen_version: String,
    pub queen_congestion_growth_ok: bool,
    pub queen_kcp_core_available: bool,
    pub queen_transport_compiled_ok: bool,
    pub queen_quic_modules_compiled_ok: bool,
    pub vendor_versions: hive::vendor::VendorVersions,
}

pub fn self_check() -> Result<VendorSelfCheck> {
    let mut a = KcpSession::new(KcpConfig::fast(0x00C0_FFEE))?;
    let mut b = KcpSession::new(KcpConfig::fast(0x00C0_FFEE))?;
    let payload = b"connectx vendor self-check";
    a.send(payload)?;
    let mut received: Option<Vec<u8>> = None;
    let mut now = 0u32;
    for _ in 0..100 {
        a.update(now)?;
        for packet in a.flush_all()? {
            b.input(&packet)?;
        }
        b.update(now)?;
        for packet in b.flush_all()? {
            a.input(&packet)?;
        }
        a.update(now)?;
        if received.is_none() {
            received = b.recv()?;
        }
        if received.is_some() && !a.has_pending_output() {
            break;
        }
        now += 10;
    }
    let nest_kcp_roundtrip_ok = received.as_deref() == Some(payload.as_slice());

    let msquic_key: [u8; 40] = [
        0x28, 0x7a, 0x2f, 0x43, 0x2b, 0x8e, 0xa5, 0x1f, 0x33, 0x9c, 0x40, 0x16, 0x57, 0x9d, 0x6a,
        0x34, 0x0e, 0x2f, 0x1b, 0x6d, 0x31, 0x31, 0x41, 0x8e, 0x2c, 0x10, 0x53, 0x3c, 0x91, 0x7c,
        0x1c, 0x5d, 0x04, 0x7d, 0x35, 0x2c, 0x60, 0x2f, 0x0a, 0x9c,
    ];
    let nest_msquic_toeplitz_hash = nest::msquic_toeplitz_hash(&msquic_key, &[1, 2, 3, 4, 5, 6]);
    let nest_netfast_hash = nest::netfast_hash(b"connectx-vendor-self-check");
    let nest_msquic_self_test_ok = nest::msquic_self_test().is_ok();
    let nest_netfast_self_test_ok = nest::netfast_self_test().is_ok();

    let echo_payload = b"connectx->trochilus->brynet";
    let echoed = trochilus::loopback_echo(echo_payload)?;
    let trochilus_echo_roundtrip_ok = echoed == echo_payload;
    let trochilus_xtcp_self_test_ok = trochilus::xtcp_self_test().is_ok();

    let mut cc = VendorCc::new(VendorCcKind::Cubic, 1460, 1460);
    let before = cc.window();
    cc.on_ack(100_000.0, 0.01);
    let queen_congestion_growth_ok = cc.window() > before;
    let queen_kcp_core_available =
        std::any::type_name::<queen::kcp::Kcp<fn(&[u8])>>().contains("Kcp");

    let kcp_io_cfg = queen::transport::kcp_io::KcpConfig::fast();
    let std_cfg = queen::transport::kcp2_std::KcpConfig::new();
    let embassy_cfg = queen::transport::kcp2_embassy::EmbKcpConfig::default();
    let conv_next = queen::transport::kcp2_std::ConvGenerator::new(100).next();
    let queen_transport_compiled_ok =
        kcp_io_cfg.nodelay && std_cfg.effective_mtu() > 0 && embassy_cfg.mtu > 0 && conv_next != 0;

    let mut tq_ranges = queen::quic::tquic::ranges::RangeSet::new(8);
    tq_ranges.insert(1..10);
    tq_ranges.insert(5..20);
    let tq_timer_ok = {
        let mut timers = queen::quic::tquic::timer_queue::TimerQueue::with_capacity(4);
        let now = std::time::Instant::now();
        timers.add(1, std::time::Duration::from_millis(20), now);
        timers.time_remaining(now) == Some(std::time::Duration::from_millis(20))
    };
    let mut qc_flow = queen::quic::quiche::flowcontrol::FlowControl::new(100, 20, 100);
    qc_flow.add_consumed(85);
    let mut random = [0u8; 16];
    queen::quic::quiche::rand::rand_bytes(&mut random);
    let buf = <queen::quic::quiche::buffers::DefaultBufFactory as queen::quic::quiche::buffers::BufFactory>::buf_from_slice(b"queen");
    let queen_quic_modules_compiled_ok = tq_ranges.min() == Some(1)
        && tq_ranges.max() == Some(19)
        && tq_timer_ok
        && qc_flow.window() == 20
        && queen::quic::quiche::rand::rand_u64_uniform(10) < 10
        && buf.as_ref() == b"queen";

    Ok(VendorSelfCheck {
        nest_version: nest::version().to_string(),
        nest_kcp_roundtrip_ok,
        nest_msquic_self_test_ok,
        nest_netfast_self_test_ok,
        nest_msquic_toeplitz_hash,
        nest_netfast_hash,
        trochilus_version: trochilus::version().to_string(),
        trochilus_echo_roundtrip_ok,
        trochilus_xtcp_self_test_ok,
        queen_version: queen::version().to_string(),
        queen_congestion_growth_ok,
        queen_kcp_core_available,
        queen_transport_compiled_ok,
        queen_quic_modules_compiled_ok,
        vendor_versions: hive::vendor::versions(),
    })
}

pub fn linked_versions() -> hive::vendor::VendorVersions {
    hive::vendor::versions()
}
