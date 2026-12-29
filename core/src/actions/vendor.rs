use std::cell::RefCell;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use connectx::vendor::{self, VendorCc, VendorCcKind, VendorSelfCheck};
use hive::vendor::queen::{
    congestion_algorithms, kcp as queen_kcp, quic as queen_quic, transport as queen_transport,
};
use hive::vendor::{VendorVersions, nest, trochilus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NestVersions {
    pub nest: String,
    pub kcp_impl: String,
    pub msquic_impl: String,
    pub netfast_impl: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NestExtendedReport {
    pub msquic_impl: String,
    pub netfast_impl: String,
    pub toeplitz_hash: u32,
    pub netfast_hash: u32,
    pub msquic_self_test_ok: bool,
    pub netfast_self_test_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrochilusXtcpReport {
    pub xtcp_version: String,
    pub self_test_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueenExtendedReport {
    pub kcp_io_fast_nodelay: bool,
    pub kcp2_std_mtu: usize,
    pub embassy_mtu: usize,
    pub conv_next: u32,
    pub tquic_ranges_ok: bool,
    pub tquic_window_ok: bool,
    pub tquic_timer_ok: bool,
    pub quiche_ranges_ok: bool,
    pub quiche_flow_ok: bool,
    pub quiche_minmax_ok: bool,
    pub quiche_buffers_ok: bool,
    pub quiche_rand_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CongestionDemo {
    pub kind: String,
    pub initial_window: u32,
    pub window_after_ack: u32,
    pub state_after_ack: String,
    pub pacing_rate_bps: Option<f64>,
    pub window_after_loss: u32,
    pub state_after_loss: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuicVendorItem {
    pub name: String,
    pub language: String,
    pub source_path: String,
    pub tls_backend: String,
    pub compiled: bool,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueenQuicReport {
    pub queen_version: String,
    pub quic_version: String,
    pub upstream_versions: String,
    pub vendors: Vec<QuicVendorItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueenKcpReport {
    pub conv: u32,
    pub sent: usize,
    pub wait_snd: usize,
    pub packets: usize,
    pub first_packet_len: usize,
    pub hit_conv: Option<u32>,
    pub clock_ms: u32,
    pub session_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrochilusEchoReport {
    pub input_len: usize,
    pub output_len: usize,
    pub output: String,
    pub matched: bool,
    pub trochilus_version: String,
    pub brynet_version: String,
}

pub fn vendor_versions_impl() -> VendorVersions {
    hive::vendor::versions()
}

pub fn vendor_linked_versions_impl() -> VendorVersions {
    vendor::linked_versions()
}

pub fn vendor_self_check_impl() -> Result<VendorSelfCheck, String> {
    vendor::self_check().map_err(|e| format!("vendor 自检失败: {e}"))
}

pub fn nest_versions_impl() -> NestVersions {
    NestVersions {
        nest: nest::version().to_string(),
        kcp_impl: nest::kcp_impl_version().to_string(),
        msquic_impl: nest::msquic_impl_version().to_string(),
        netfast_impl: nest::netfast_impl_version().to_string(),
    }
}

pub fn nest_extended_impl() -> NestExtendedReport {
    let key: [u8; 40] = [
        0x28, 0x7a, 0x2f, 0x43, 0x2b, 0x8e, 0xa5, 0x1f, 0x33, 0x9c, 0x40, 0x16, 0x57, 0x9d, 0x6a,
        0x34, 0x0e, 0x2f, 0x1b, 0x6d, 0x31, 0x31, 0x41, 0x8e, 0x2c, 0x10, 0x53, 0x3c, 0x91, 0x7c,
        0x1c, 0x5d, 0x04, 0x7d, 0x35, 0x2c, 0x60, 0x2f, 0x0a, 0x9c,
    ];
    NestExtendedReport {
        msquic_impl: nest::msquic_impl_version().to_string(),
        netfast_impl: nest::netfast_impl_version().to_string(),
        toeplitz_hash: nest::msquic_toeplitz_hash(&key, &[1, 2, 3, 4, 5, 6]),
        netfast_hash: nest::netfast_hash(b"string-bag-netfast"),
        msquic_self_test_ok: nest::msquic_self_test().is_ok(),
        netfast_self_test_ok: nest::netfast_self_test().is_ok(),
    }
}

pub fn trochilus_xtcp_impl() -> TrochilusXtcpReport {
    TrochilusXtcpReport {
        xtcp_version: trochilus::xtcp_version().to_string(),
        self_test_ok: trochilus::xtcp_self_test().is_ok(),
    }
}

pub fn queen_extended_impl() -> QueenExtendedReport {
    let kcp_io = queen_transport::kcp_io::KcpConfig::fast();
    let std_cfg = queen_transport::kcp2_std::KcpConfig::new();
    let embassy_cfg = queen_transport::kcp2_embassy::EmbKcpConfig::default();
    let conv_next = queen_transport::kcp2_std::ConvGenerator::new(100).next();

    let mut tq_ranges = queen_quic::tquic::ranges::RangeSet::new(8);
    tq_ranges.insert(1..10);
    tq_ranges.insert(5..20);
    let tquic_ranges_ok = tq_ranges.min() == Some(1) && tq_ranges.max() == Some(19);

    let mut tq_window = queen_quic::tquic::window::SeqNumWindow::default();
    tq_window.insert(10);
    let tquic_window_ok = tq_window.contains(10) && !tq_window.contains(9);

    let tquic_timer_ok = {
        let mut timers = queen_quic::tquic::timer_queue::TimerQueue::with_capacity(4);
        let now = std::time::Instant::now();
        timers.add(1, std::time::Duration::from_millis(20), now);
        timers.time_remaining(now) == Some(std::time::Duration::from_millis(20))
            && timers.next_expire(now + std::time::Duration::from_millis(25)) == Some(1)
    };

    let mut qc_ranges = queen_quic::quiche::ranges::RangeSet::new(4);
    qc_ranges.insert(10..20);
    qc_ranges.insert(30..40);
    let quiche_ranges_ok = qc_ranges.contains(15)
        && qc_ranges.iter().next().map(|r| r.start) == Some(10)
        && qc_ranges.last() == Some(39)
        && qc_ranges.iter().count() == 2;

    let mut flow = queen_quic::quiche::flowcontrol::FlowControl::new(100, 20, 100);
    flow.add_consumed(85);
    let before = flow.should_update_max_data();
    flow.add_consumed(10);
    let quiche_flow_ok = !before && flow.should_update_max_data() && flow.max_data_next() == 115;

    let now = std::time::Instant::now();
    let mut minmax = queen_quic::quiche::minmax::Minmax::new(std::time::Duration::from_millis(100));
    let quiche_minmax_ok = minmax.running_min(
        std::time::Duration::from_secs(1),
        now,
        std::time::Duration::from_millis(80),
    ) == std::time::Duration::from_millis(80);

    let buf = <queen_quic::quiche::buffers::DefaultBufFactory as queen_quic::quiche::buffers::BufFactory>::buf_from_slice(b"string-bag");
    let quiche_buffers_ok = buf.as_ref() == b"string-bag";

    let mut random = [0u8; 16];
    queen_quic::quiche::rand::rand_bytes(&mut random);
    let quiche_rand_ok =
        random.iter().any(|&b| b != 0) && queen_quic::quiche::rand::rand_u64_uniform(10) < 10;

    QueenExtendedReport {
        kcp_io_fast_nodelay: kcp_io.nodelay,
        kcp2_std_mtu: std_cfg.effective_mtu(),
        embassy_mtu: embassy_cfg.mtu,
        conv_next,
        tquic_ranges_ok,
        tquic_window_ok,
        tquic_timer_ok,
        quiche_ranges_ok,
        quiche_flow_ok,
        quiche_minmax_ok,
        quiche_buffers_ok,
        quiche_rand_ok,
    }
}

pub fn queen_congestion_algorithms_impl() -> Vec<String> {
    congestion_algorithms()
        .iter()
        .map(|name| (*name).to_string())
        .collect()
}

pub fn queen_congestion_demo_impl() -> Vec<CongestionDemo> {
    VendorCcKind::ALL
        .iter()
        .map(|kind| {
            let mut cc = VendorCc::new(*kind, 1460, 1460);
            let initial_window = cc.window();
            cc.on_ack(100_000.0, 0.01);
            let window_after_ack = cc.window();
            let state_after_ack = cc.state_name().to_string();
            let pacing_rate_bps = cc.pacing_rate();
            cc.on_dup_ack();
            cc.on_loss();
            CongestionDemo {
                kind: cc.kind().name().to_string(),
                initial_window,
                window_after_ack,
                state_after_ack,
                pacing_rate_bps,
                window_after_loss: cc.window(),
                state_after_loss: cc.state_name().to_string(),
            }
        })
        .collect()
}

pub fn queen_quic_vendors_impl() -> QueenQuicReport {
    let vendors = queen_quic::vendors()
        .iter()
        .map(|item| QuicVendorItem {
            name: item.name.to_string(),
            language: item.language.to_string(),
            source_path: item.source_path.to_string(),
            tls_backend: item.tls_backend.to_string(),
            compiled: item.compiled,
            notes: item.notes.to_string(),
        })
        .collect();
    QueenQuicReport {
        queen_version: hive::vendor::queen::version().to_string(),
        quic_version: queen_quic::version().to_string(),
        upstream_versions: queen_quic::UPSTREAM_VERSIONS.to_string(),
        vendors,
    }
}

pub fn queen_kcp_demo_impl(payload: &str) -> Result<QueenKcpReport, String> {
    let conv = 0x1234_5678u32;
    let emitted: Rc<RefCell<Vec<Vec<u8>>>> = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&emitted);
    let mut session = queen_kcp::session(conv, move |data: &[u8]| {
        sink.borrow_mut().push(data.to_vec());
    });
    let sent = session
        .send(payload.as_bytes())
        .map_err(|e| format!("queen kcp send 失败: {e}"))?;
    session.update(0);
    session.update(100);
    let packets = emitted.borrow().clone();
    let first_packet_len = packets.first().map_or(0, Vec::len);
    let hit_conv = packets
        .first()
        .and_then(|pkt| queen_kcp::Kcp::<fn(&[u8])>::get_conv(pkt));

    let mut receiver = queen_kcp::session(conv, |_: &[u8]| {});
    let fed = queen_kcp::feed(&mut receiver, &packets)
        .map_err(|e| format!("queen kcp feed 失败: {e}"))?;
    let _ = fed;

    Ok(QueenKcpReport {
        conv,
        sent,
        wait_snd: session.wait_snd(),
        packets: packets.len(),
        first_packet_len,
        hit_conv,
        clock_ms: queen_kcp::current(),
        session_type: std::any::type_name_of_val(&session).to_string(),
    })
}

pub fn trochilus_echo_impl(input: &str) -> Result<TrochilusEchoReport, String> {
    let bytes = input.as_bytes();
    let echoed = trochilus::loopback_echo(bytes).map_err(|e| format!("trochilus 回显失败: {e}"))?;
    Ok(TrochilusEchoReport {
        input_len: bytes.len(),
        output_len: echoed.len(),
        output: String::from_utf8_lossy(&echoed).into_owned(),
        matched: echoed == bytes,
        trochilus_version: trochilus::version().to_string(),
        brynet_version: trochilus::brynet_version().to_string(),
    })
}

#[tauri::command]
pub fn vendor_versions() -> VendorVersions {
    vendor_versions_impl()
}

#[tauri::command]
pub fn vendor_linked_versions() -> VendorVersions {
    vendor_linked_versions_impl()
}

#[tauri::command]
pub fn vendor_self_check() -> Result<VendorSelfCheck, String> {
    vendor_self_check_impl()
}

#[tauri::command]
pub fn nest_versions() -> NestVersions {
    nest_versions_impl()
}

#[tauri::command]
pub fn nest_extended() -> NestExtendedReport {
    nest_extended_impl()
}

#[tauri::command]
pub fn trochilus_xtcp() -> TrochilusXtcpReport {
    trochilus_xtcp_impl()
}

#[tauri::command]
pub fn queen_extended() -> QueenExtendedReport {
    queen_extended_impl()
}

#[tauri::command]
pub fn queen_congestion_algorithms() -> Vec<String> {
    queen_congestion_algorithms_impl()
}

#[tauri::command]
pub fn queen_congestion_demo() -> Vec<CongestionDemo> {
    queen_congestion_demo_impl()
}

#[tauri::command]
pub fn queen_quic_vendors() -> QueenQuicReport {
    queen_quic_vendors_impl()
}

#[tauri::command]
pub fn queen_kcp_demo(payload: Option<String>) -> Result<QueenKcpReport, String> {
    queen_kcp_demo_impl(payload.as_deref().unwrap_or("hello queen kcp"))
}

#[tauri::command]
pub fn trochilus_echo(input: Option<String>) -> Result<TrochilusEchoReport, String> {
    trochilus_echo_impl(input.as_deref().unwrap_or("hello trochilus from hive"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_linked_and_serializable() {
        let versions = vendor_versions_impl();
        assert_eq!(versions, vendor_linked_versions_impl());
        assert!(!versions.nest.is_empty());
        assert!(!versions.nest_kcp_impl.is_empty());
        assert!(!versions.nest_msquic_impl.is_empty());
        assert!(!versions.nest_netfast_impl.is_empty());
        assert!(!versions.trochilus.is_empty());
        assert!(!versions.xtcp.is_empty());
        assert!(!versions.brynet.is_empty());
        assert!(!versions.queen.is_empty());
        assert!(serde_json::to_value(&versions).is_ok());
    }

    #[test]
    fn self_check_passes_all_three_vendors() {
        let check = vendor_self_check_impl().unwrap();
        assert!(check.nest_kcp_roundtrip_ok);
        assert!(check.trochilus_echo_roundtrip_ok);
        assert!(check.queen_congestion_growth_ok);
        assert!(check.queen_kcp_core_available);
        assert!(check.nest_msquic_self_test_ok);
        assert!(check.nest_netfast_self_test_ok);
        assert!(check.trochilus_xtcp_self_test_ok);
        assert!(check.queen_transport_compiled_ok);
        assert!(check.queen_quic_modules_compiled_ok);
        assert_eq!(check.vendor_versions, vendor_versions_impl());
        assert!(serde_json::to_value(&check).is_ok());
    }

    #[test]
    fn nest_versions_expose_kcp_impl() {
        let versions = nest_versions_impl();
        assert!(!versions.nest.is_empty());
        assert!(!versions.kcp_impl.is_empty());
        assert_eq!(versions.nest, nest::version());
        assert_eq!(versions.kcp_impl, nest::kcp_impl_version());
        assert_eq!(versions.msquic_impl, nest::msquic_impl_version());
        assert_eq!(versions.netfast_impl, nest::netfast_impl_version());
    }

    #[test]
    fn nest_extended_reports_msquic_netfast() {
        let report = nest_extended_impl();
        assert!(!report.msquic_impl.is_empty());
        assert!(!report.netfast_impl.is_empty());
        assert_ne!(report.toeplitz_hash, 0);
        assert_ne!(report.netfast_hash, 0);
        assert!(report.msquic_self_test_ok);
        assert!(report.netfast_self_test_ok);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn trochilus_xtcp_self_test_passes() {
        let report = trochilus_xtcp_impl();
        assert!(!report.xtcp_version.is_empty());
        assert!(report.self_test_ok);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn queen_extended_transport_and_quic_modules_work() {
        let report = queen_extended_impl();
        assert!(report.kcp_io_fast_nodelay);
        assert!(report.kcp2_std_mtu > 0);
        assert!(report.embassy_mtu > 0);
        assert_ne!(report.conv_next, 0);
        assert!(report.tquic_ranges_ok);
        assert!(report.tquic_window_ok);
        assert!(report.tquic_timer_ok);
        assert!(report.quiche_ranges_ok);
        assert!(report.quiche_flow_ok);
        assert!(report.quiche_minmax_ok);
        assert!(report.quiche_buffers_ok);
        assert!(report.quiche_rand_ok);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn queen_congestion_algorithms_and_demo_cover_all() {
        let algos = queen_congestion_algorithms_impl();
        for expected in ["reno", "cubic", "bbr"] {
            assert!(algos.iter().any(|a| a.eq_ignore_ascii_case(expected)));
        }
        let demo = queen_congestion_demo_impl();
        assert_eq!(demo.len(), VendorCcKind::ALL.len());
        let names: Vec<&str> = demo.iter().map(|d| d.kind.as_str()).collect();
        for expected in ["reno", "cubic", "bbr"] {
            assert!(names.contains(&expected), "{names:?}");
        }
        for item in &demo {
            assert_eq!(item.initial_window, 1460);
            assert!(!item.state_after_ack.is_empty());
            assert!(!item.state_after_loss.is_empty());
        }
        assert!(serde_json::to_value(&demo).is_ok());
    }

    #[test]
    fn queen_quic_registry_is_reported() {
        let report = queen_quic_vendors_impl();
        assert_eq!(report.queen_version, hive::vendor::queen::version());
        assert!(!report.upstream_versions.is_empty());
        for expected in ["tquic", "quiche", "msquic"] {
            assert!(report.vendors.iter().any(|v| v.name == expected));
        }
        assert!(report.vendors.iter().all(|v| !v.language.is_empty()));
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn queen_kcp_core_emits_packets() {
        let report = queen_kcp_demo_impl("hello queen kcp").unwrap();
        assert_eq!(report.conv, 0x1234_5678);
        assert_eq!(report.sent, "hello queen kcp".len());
        assert_eq!(report.hit_conv, Some(0x1234_5678));
        assert!(report.packets >= 1);
        assert!(report.first_packet_len >= queen_kcp::HEADER_SIZE);
        assert!(report.session_type.contains("Kcp"));
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn trochilus_echo_roundtrips() {
        let report = trochilus_echo_impl("hello trochilus").unwrap();
        assert!(report.matched);
        assert_eq!(report.output, "hello trochilus");
        assert_eq!(report.input_len, report.output_len);
        assert!(!report.trochilus_version.is_empty());
        assert!(!report.brynet_version.is_empty());
        assert!(serde_json::to_value(&report).is_ok());

        let empty = trochilus_echo_impl("").unwrap();
        assert!(empty.matched);
        assert_eq!(empty.output_len, 0);
    }
}
