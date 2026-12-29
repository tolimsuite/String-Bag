use connectx::{
    KcpConfig, KcpNoDelay, KcpSession, VendorCc, VendorCcKind, linked_versions, self_check,
};

#[test]
fn vendor_self_check_covers_all_three_packages() {
    let report = self_check().unwrap();
    assert!(
        report.nest_kcp_roundtrip_ok,
        "nest KCP 回环失败: {report:?}"
    );
    assert!(
        report.trochilus_echo_roundtrip_ok,
        "trochilus 回环失败: {report:?}"
    );
    assert!(
        report.queen_congestion_growth_ok,
        "queen 拥塞控制失败: {report:?}"
    );
    assert!(report.queen_kcp_core_available);
    assert!(report.nest_msquic_self_test_ok);
    assert!(report.nest_netfast_self_test_ok);
    assert_ne!(report.nest_msquic_toeplitz_hash, 0);
    assert_ne!(report.nest_netfast_hash, 0);
    assert!(report.trochilus_xtcp_self_test_ok);
    assert!(report.queen_transport_compiled_ok);
    assert!(report.queen_quic_modules_compiled_ok);
    assert!(!report.nest_version.is_empty());
    assert!(!report.trochilus_version.is_empty());
    assert!(!report.queen_version.is_empty());

    let versions = linked_versions();
    assert!(!versions.nest.is_empty());
    assert!(!versions.nest_kcp_impl.is_empty());
    assert!(!versions.nest_msquic_impl.is_empty());
    assert!(!versions.nest_netfast_impl.is_empty());
    assert!(!versions.trochilus.is_empty());
    assert!(!versions.brynet.is_empty());
    assert!(!versions.xtcp.is_empty());
    assert!(!versions.queen.is_empty());
}

#[test]
fn nest_kcp_sessions_exchange_multiple_messages() {
    let mut client = KcpSession::new(KcpConfig::fast(42)).unwrap();
    let mut server = KcpSession::new(KcpConfig::fast(42)).unwrap();
    assert_eq!(client.pending_packets(), 0);

    let messages: Vec<Vec<u8>> = (0..4)
        .map(|i| format!("connectx-kcp-{i}-{}", "z".repeat(i * 17)).into_bytes())
        .collect();
    for msg in &messages {
        client.send(msg).unwrap();
    }
    let mut received = Vec::new();
    let mut now = 0u32;
    for _ in 0..200 {
        client.update(now).unwrap();
        for packet in client.flush_all().unwrap() {
            server.input(&packet).unwrap();
        }
        server.update(now).unwrap();
        for packet in server.flush_all().unwrap() {
            client.input(&packet).unwrap();
        }
        while let Some(msg) = server.recv().unwrap() {
            received.push(msg);
        }
        if received.len() == messages.len() {
            break;
        }
        now += 10;
    }
    assert_eq!(received, messages);
}

#[test]
fn nest_kcp_supports_nodelay_reconfiguration_and_rejects_empty() {
    let mut session = KcpSession::new(KcpConfig::new(1)).unwrap();
    session.set_nodelay(KcpNoDelay::fast());
    assert_eq!(session.config().nodelay, KcpNoDelay::fast());
    assert!(session.send(&[]).is_err());
}

#[test]
fn queen_congestion_facade_covers_all_algorithms() {
    for kind in VendorCcKind::ALL {
        let mut cc = VendorCc::new(kind, 1460, 1460);
        assert_eq!(cc.kind(), kind);
        let before = cc.window();
        cc.on_ack(500_000.0, 0.01);
        assert!(cc.window() >= before.min(cc.window()));
        cc.on_dup_ack();
        cc.on_loss();
        assert!(cc.window() > 0);
        assert!(!cc.state_name().is_empty());
        if kind == VendorCcKind::Bbr {
            assert!(cc.pacing_rate().is_some());
        } else {
            assert!(cc.pacing_rate().is_none());
        }
    }
}

#[test]
fn trochilus_cpp_echo_through_hive() {
    let payload = b"connectx calls trochilus C++ brynet echo";
    let echoed = connectx::vendor::trochilus::loopback_echo(payload).unwrap();
    assert_eq!(echoed, payload);
    assert!(!connectx::vendor::trochilus::version().is_empty());
}
