use std::net::SocketAddr;
use std::time::{Duration, Instant};

use tauri::State;

use crate::actions::network::{enforce_domain, host_from_target};
use crate::state::AppState;
use hive::diagnostics::probe::{
    ProbeConfig, ProbeReport, ThroughputReport, connect_latency as hive_connect_latency,
    default_gateway as hive_default_gateway, loopback_throughput as hive_loopback_throughput,
    resolve_target as hive_resolve_target, tcp_probe as hive_tcp_probe,
};

pub fn tcp_probe_impl(target: &str, config: &ProbeConfig) -> Result<ProbeReport, String> {
    hive_tcp_probe(target, config).map_err(|e| format!("TCP 探测失败: {e}"))
}

pub fn loopback_throughput_impl(
    total_bytes: usize,
    chunk_bytes: usize,
) -> Result<ThroughputReport, String> {
    hive_loopback_throughput(total_bytes, chunk_bytes).map_err(|e| format!("回环吞吐基准失败: {e}"))
}

pub fn default_gateway_impl() -> Option<String> {
    hive_default_gateway()
}

pub fn resolve_target_impl(target: &str) -> Result<Vec<String>, String> {
    let addrs = hive_resolve_target(target).map_err(|e| format!("解析目标失败: {e}"))?;
    Ok(addrs.into_iter().map(|addr| addr.to_string()).collect())
}

pub fn connect_latency_impl(addr: &SocketAddr, timeout: Duration) -> Result<f64, String> {
    hive_connect_latency(*addr, timeout)
        .map(|d| d.as_secs_f64() * 1000.0)
        .map_err(|e| format!("TCP 建连失败: {e}"))
}

#[tauri::command]
pub fn tcp_probe(
    state: State<'_, AppState>,
    target: String,
    attempts: Option<u32>,
    interval_ms: Option<u64>,
    timeout_ms: Option<u64>,
) -> Result<ProbeReport, String> {
    if let Some(host) = host_from_target(&target) {
        enforce_domain(&state, &host, "tcp_probe", None)?;
    }
    let defaults = ProbeConfig::default();
    let config = ProbeConfig {
        attempts: attempts.unwrap_or(defaults.attempts),
        interval: interval_ms
            .map(Duration::from_millis)
            .unwrap_or(defaults.interval),
        timeout: timeout_ms
            .map(Duration::from_millis)
            .unwrap_or(defaults.timeout),
    };
    tcp_probe_impl(&target, &config)
}

#[tauri::command]
pub fn loopback_throughput(
    bytes: Option<u64>,
    chunk_bytes: Option<u64>,
) -> Result<ThroughputReport, String> {
    let total = bytes.unwrap_or(1024 * 1024);
    let chunk = chunk_bytes.unwrap_or(64 * 1024);
    let total = usize::try_from(total).map_err(|_| "传输字节数超出平台范围".to_string())?;
    let chunk = usize::try_from(chunk).map_err(|_| "块大小超出平台范围".to_string())?;
    loopback_throughput_impl(total, chunk)
}

#[tauri::command]
pub fn default_gateway() -> Option<String> {
    default_gateway_impl()
}

#[tauri::command]
pub fn resolve_target(state: State<'_, AppState>, target: String) -> Result<Vec<String>, String> {
    if let Some(host) = host_from_target(&target) {
        enforce_domain(&state, &host, "dns", None)?;
    }
    let started = Instant::now();
    let result = resolve_target_impl(&target);
    state
        .activity()
        .record_dns(&target, started.elapsed(), &result);
    result
}

#[tauri::command]
pub fn connect_latency(addr: String, timeout_ms: Option<u64>) -> Result<f64, String> {
    let parsed: SocketAddr = addr
        .parse()
        .map_err(|e| format!("非法 SocketAddr `{addr}`: {e}"))?;
    let timeout = Duration::from_millis(timeout_ms.unwrap_or(1000));
    connect_latency_impl(&parsed, timeout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn probe_against_local_listener_reports_success() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let acceptor = thread::spawn(move || {
            for _ in 0..3 {
                let _ = listener.accept();
            }
        });
        let config = ProbeConfig {
            attempts: 3,
            interval: Duration::from_millis(5),
            timeout: Duration::from_secs(1),
        };
        let report = tcp_probe_impl(&addr.to_string(), &config).unwrap();
        acceptor.join().unwrap();
        assert_eq!(report.attempts, 3);
        assert_eq!(report.successes, 3);
        assert_eq!(report.failures, 0);
        assert_eq!(report.loss_rate, 0.0);
        assert_eq!(report.samples_ms.len(), 3);
        assert_eq!(report.summary.count, 3);
        assert!(report.summary.min_ms >= 0.0);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn probe_reports_loss_when_nothing_listens() {
        let config = ProbeConfig {
            attempts: 2,
            interval: Duration::from_millis(1),
            timeout: Duration::from_millis(200),
        };
        for _ in 0..20 {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let addr = listener.local_addr().unwrap();
            drop(listener);
            let report = tcp_probe_impl(&addr.to_string(), &config).unwrap();
            if report.successes > 0 {
                // A concurrent test can bind the released ephemeral port; retry with a fresh port.
                continue;
            }
            assert_eq!(report.attempts, 2);
            assert_eq!(report.failures, 2);
            assert_eq!(report.loss_rate, 1.0);
            assert!(report.samples_ms.is_empty());
            return;
        }
        panic!("could not find an unused loopback port to probe");
    }

    #[test]
    fn loopback_throughput_transfers_bytes() {
        let report = loopback_throughput_impl(64 * 1024, 8 * 1024).unwrap();
        assert_eq!(report.bytes, 64 * 1024);
        assert!(report.mb_per_sec > 0.0);
        assert_eq!(report.chunk_bytes, 8 * 1024);
        assert!(serde_json::to_value(&report).is_ok());
        assert!(loopback_throughput_impl(0, 1024).is_err());
        assert!(loopback_throughput_impl(1024, 0).is_err());
    }

    #[test]
    fn resolve_target_and_connect_latency_use_local_listener() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let accept = thread::spawn(move || {
            let _ = listener.accept();
        });
        let resolved = resolve_target_impl(&addr.to_string()).unwrap();
        assert_eq!(resolved, vec![addr.to_string()]);
        let ms = connect_latency_impl(&addr, Duration::from_secs(1)).unwrap();
        accept.join().unwrap();
        assert!(ms >= 0.0);
        assert!(resolve_target_impl("127.0.0.1").is_err());
    }

    #[test]
    fn default_gateway_lookup_does_not_panic() {
        let _ = default_gateway_impl();
    }

    #[test]
    fn probe_and_resolve_targets_respect_domain_policy() {
        let temp = crate::actions::network::test_support::TempEndpoint::with_policy(
            crate::actions::network::test_support::domain_policy(true, &["blocked.example"], &[]),
        );
        let state = temp.state();
        let probe_host = host_from_target("blocked.example:443").expect("probe host");
        let probe_error = enforce_domain(&state, &probe_host, "tcp_probe", None).unwrap_err();
        assert!(
            probe_error.contains("blocked.example"),
            "unexpected error: {probe_error}"
        );

        let resolve_host =
            host_from_target("https://sub.blocked.example/path").expect("target host");
        let resolve_error = enforce_domain(&state, &resolve_host, "dns", None).unwrap_err();
        assert!(
            resolve_error.contains("blocked.example"),
            "unexpected error: {resolve_error}"
        );

        let events = state.endpoint().recent_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].details["source"], "dns");
        assert_eq!(events[0].details["host"], "sub.blocked.example");
        assert_eq!(events[1].details["source"], "tcp_probe");
        assert_eq!(events[1].details["host"], "blocked.example");
    }
}
