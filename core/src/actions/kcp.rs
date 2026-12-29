use serde::{Deserialize, Serialize};

use hive::transport::{KcpConfig, KcpNoDelay, KcpSession};
use hive::vendor::{nest, queen};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KcpEchoReport {
    pub conv: u32,
    pub fast_mode: bool,
    pub nodelay_interval_ms: i32,
    pub payload_len: usize,
    pub sent_len: usize,
    pub received_len: usize,
    pub echoed: String,
    pub success: bool,
    pub rounds: u32,
    pub remaining_packets: usize,
    pub mtu: i32,
    pub send_window: u32,
    pub recv_window: u32,
    pub nest_version: String,
    pub nest_kcp_impl: String,
    pub queen_version: String,
}

pub fn kcp_echo_demo_impl(payload: &str, conv: u32, fast: bool) -> Result<KcpEchoReport, String> {
    let mut config = if fast {
        KcpConfig::fast(conv)
    } else {
        KcpConfig::new(conv)
    };
    config.nodelay = if fast {
        KcpNoDelay::fast()
    } else {
        KcpNoDelay::normal()
    };

    let mut client =
        KcpSession::new(config.clone()).map_err(|e| format!("创建 KCP 会话失败: {e}"))?;
    let mut server = KcpSession::new(config).map_err(|e| format!("创建 KCP 会话失败: {e}"))?;
    if fast {
        client.set_nodelay(KcpNoDelay::fast());
    }
    let payload_bytes = payload.as_bytes();
    client
        .send(payload_bytes)
        .map_err(|e| format!("KCP 发送失败: {e}"))?;

    let mut received: Vec<Vec<u8>> = Vec::new();
    let mut rounds = 0u32;
    let mut now = 0u32;
    for round in 0..200u32 {
        rounds = round + 1;
        client
            .update(now)
            .map_err(|e| format!("KCP update 失败: {e}"))?;
        for packet in client
            .flush_all()
            .map_err(|e| format!("KCP flush 失败: {e}"))?
        {
            server
                .input(&packet)
                .map_err(|e| format!("KCP input 失败: {e}"))?;
        }
        server
            .update(now)
            .map_err(|e| format!("KCP update 失败: {e}"))?;
        for packet in server
            .flush_all()
            .map_err(|e| format!("KCP flush 失败: {e}"))?
        {
            client
                .input(&packet)
                .map_err(|e| format!("KCP input 失败: {e}"))?;
        }
        client
            .update(now)
            .map_err(|e| format!("KCP update 失败: {e}"))?;
        while let Some(message) = server.recv().map_err(|e| format!("KCP recv 失败: {e}"))? {
            received.push(message);
        }
        if !received.is_empty() && !client.has_pending_output() {
            break;
        }
        now = now.wrapping_add(10);
    }

    let first = received.first().cloned().unwrap_or_default();
    let success = received.len() == 1 && first == payload_bytes;
    let cfg = client.config();
    Ok(KcpEchoReport {
        conv: client.conv(),
        fast_mode: fast,
        nodelay_interval_ms: cfg.nodelay.interval_ms,
        payload_len: payload_bytes.len(),
        sent_len: payload_bytes.len(),
        received_len: first.len(),
        echoed: String::from_utf8_lossy(&first).into_owned(),
        success,
        rounds,
        remaining_packets: client.pending_packets() + server.pending_packets(),
        mtu: cfg.mtu,
        send_window: cfg.send_window,
        recv_window: cfg.recv_window,
        nest_version: nest::version().to_string(),
        nest_kcp_impl: nest::kcp_impl_version().to_string(),
        queen_version: queen::version().to_string(),
    })
}

#[tauri::command]
pub fn kcp_echo_demo(
    payload: Option<String>,
    conv: Option<u32>,
    fast: Option<bool>,
) -> Result<KcpEchoReport, String> {
    kcp_echo_demo_impl(
        payload
            .as_deref()
            .unwrap_or("hello nest kcp from string-bag"),
        conv.unwrap_or(0x1122_3344),
        fast.unwrap_or(true),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_kcp_sessions_echo_in_memory() {
        let report = kcp_echo_demo_impl("hello nest kcp", 0x1122_3344, true).unwrap();
        assert!(report.success);
        assert_eq!(report.echoed, "hello nest kcp");
        assert_eq!(report.conv, 0x1122_3344);
        assert_eq!(report.nodelay_interval_ms, 10);
        assert_eq!(report.payload_len, 14);
        assert_eq!(report.received_len, 14);
        assert_eq!(report.send_window, 128);
        assert_eq!(report.recv_window, 128);
        assert_eq!(report.mtu, 1400);
        assert!(!report.nest_version.is_empty());
        assert!(!report.nest_kcp_impl.is_empty());
        assert!(!report.queen_version.is_empty());
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn normal_mode_supports_multi_payload_and_rejects_empty() {
        let payload = "x".repeat(900);
        let report = kcp_echo_demo_impl(&payload, 42, false).unwrap();
        assert!(report.success);
        assert_eq!(report.echoed, payload);
        assert_eq!(report.nodelay_interval_ms, 40);
        assert!(!report.fast_mode);

        assert!(kcp_echo_demo_impl("", 42, true).is_err());
    }
}
