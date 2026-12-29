use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::telemetry::stats::{LatencySummary, jitter_ms};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeConfig {
    pub attempts: u32,

    pub interval: Duration,

    pub timeout: Duration,
}

impl Default for ProbeConfig {
    fn default() -> Self {
        Self {
            attempts: 8,
            interval: Duration::from_millis(200),
            timeout: Duration::from_secs(1),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeReport {
    pub target: String,

    pub resolved_addr: Option<String>,
    pub attempts: u32,
    pub successes: u32,
    pub failures: u32,

    pub loss_rate: f64,

    pub summary: LatencySummary,

    pub jitter_ms: f64,

    pub samples_ms: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThroughputReport {
    pub bytes: u64,
    pub elapsed_ms: f64,

    pub mb_per_sec: f64,
    pub connect_ms: f64,
    pub chunk_bytes: usize,
}

pub fn resolve_target(target: &str) -> Result<Vec<SocketAddr>> {
    let addrs: Vec<SocketAddr> = target
        .to_socket_addrs()
        .map_err(|e| Error::InvalidInput(format!("无法解析目标 `{target}`: {e}")))?
        .collect();
    if addrs.is_empty() {
        return Err(Error::InvalidInput(format!("目标 `{target}` 没有可用地址")));
    }
    Ok(addrs)
}

pub fn connect_latency(addr: SocketAddr, timeout: Duration) -> Result<Duration> {
    let start = Instant::now();
    let stream = TcpStream::connect_timeout(&addr, timeout)?;
    let elapsed = start.elapsed();
    drop(stream);
    Ok(elapsed)
}

pub fn tcp_probe(target: &str, config: &ProbeConfig) -> Result<ProbeReport> {
    if config.attempts == 0 {
        return Err(Error::InvalidConfig("探测次数至少为 1".into()));
    }
    let addrs = resolve_target(target)?;
    let addr = addrs[0];

    let mut samples = Vec::with_capacity(config.attempts as usize);
    let mut failures = 0u32;
    for i in 0..config.attempts {
        if i > 0 && !config.interval.is_zero() {
            thread::sleep(config.interval);
        }
        match connect_latency(addr, config.timeout) {
            Ok(elapsed) => samples.push(elapsed.as_secs_f64() * 1000.0),
            Err(_) => failures += 1,
        }
    }
    let successes = config.attempts - failures;
    Ok(ProbeReport {
        target: target.to_string(),
        resolved_addr: Some(addr.to_string()),
        attempts: config.attempts,
        successes,
        failures,
        loss_rate: failures as f64 / config.attempts as f64,
        summary: LatencySummary::from_samples(&samples),
        jitter_ms: jitter_ms(&samples),
        samples_ms: samples,
    })
}

pub fn loopback_throughput(total_bytes: usize, chunk_bytes: usize) -> Result<ThroughputReport> {
    if total_bytes == 0 {
        return Err(Error::InvalidConfig("传输字节数必须大于 0".into()));
    }
    if chunk_bytes == 0 {
        return Err(Error::InvalidConfig("块大小必须大于 0".into()));
    }
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let addr = listener.local_addr()?;

    let server = thread::spawn(move || -> Result<()> {
        let (mut stream, _) = listener.accept()?;
        stream.set_nodelay(false)?;
        let block = vec![0xA5u8; chunk_bytes];
        let mut remaining = total_bytes;
        while remaining > 0 {
            let n = remaining.min(chunk_bytes);
            stream.write_all(&block[..n])?;
            remaining -= n;
        }
        stream.flush()?;
        Ok(())
    });

    let connect_start = Instant::now();
    let mut client = TcpStream::connect(addr)?;
    let connect_ms = connect_start.elapsed().as_secs_f64() * 1000.0;
    client.set_read_timeout(Some(Duration::from_secs(120)))?;

    let start = Instant::now();
    let mut buf = vec![0u8; chunk_bytes.clamp(1, 256 * 1024)];
    let mut received = 0usize;
    loop {
        let n = client.read(&mut buf)?;
        if n == 0 {
            break;
        }
        received += n;
    }
    let elapsed = start.elapsed();

    match server.join() {
        Ok(result) => result?,
        Err(_) => return Err(Error::Measurement("回环发送线程异常退出".into())),
    }

    if received != total_bytes {
        return Err(Error::Measurement(format!(
            "回环吞吐只收到 {received}/{total_bytes} 字节"
        )));
    }

    let secs = elapsed.as_secs_f64().max(1e-9);
    Ok(ThroughputReport {
        bytes: total_bytes as u64,
        elapsed_ms: elapsed.as_secs_f64() * 1000.0,
        mb_per_sec: (received as f64 / (1024.0 * 1024.0)) / secs,
        connect_ms,
        chunk_bytes,
    })
}

pub fn default_gateway() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("/sbin/route")
            .args(["-n", "get", "default"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("gateway:") {
                let gw = rest.trim();
                if !gw.is_empty() {
                    return Some(gw.to_string());
                }
            }
        }
        None
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/net/route").ok()?;
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 3 {
                continue;
            }
            if fields[1] == "00000000" {
                let raw = u32::from_str_radix(fields[2], 16).ok()?;
                return Some(std::net::Ipv4Addr::from(raw.to_le_bytes()).to_string());
            }
        }
        None
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_reports_successes_against_local_listener() {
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
        let report = tcp_probe(&addr.to_string(), &config).unwrap();
        acceptor.join().unwrap();
        assert_eq!(report.attempts, 3);
        assert_eq!(report.successes, 3);
        assert_eq!(report.failures, 0);
        assert_eq!(report.loss_rate, 0.0);
        assert_eq!(report.samples_ms.len(), 3);
        assert_eq!(report.summary.count, 3);
        assert!(report.summary.min_ms >= 0.0);
        assert_eq!(
            report.resolved_addr.as_deref(),
            Some(addr.to_string().as_str())
        );
        assert_eq!(report.jitter_ms, jitter_ms(&report.samples_ms));
    }

    #[test]
    fn probe_reports_total_loss_when_nothing_listens() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let config = ProbeConfig {
            attempts: 2,
            interval: Duration::from_millis(1),
            timeout: Duration::from_millis(300),
        };
        let report = tcp_probe(&addr.to_string(), &config).unwrap();
        assert_eq!(report.successes, 0);
        assert_eq!(report.failures, 2);
        assert_eq!(report.loss_rate, 1.0);
        assert!(report.samples_ms.is_empty());
        assert_eq!(report.summary.count, 0);
    }

    #[test]
    fn probe_rejects_zero_attempts_and_bad_target() {
        let config = ProbeConfig {
            attempts: 0,
            ..ProbeConfig::default()
        };
        assert!(matches!(
            tcp_probe("127.0.0.1:1", &config).unwrap_err(),
            Error::InvalidConfig(_)
        ));
        let config = ProbeConfig {
            attempts: 1,
            interval: Duration::ZERO,
            timeout: Duration::from_millis(50),
        };

        assert!(tcp_probe("127.0.0.1", &config).is_err());
    }

    #[test]
    fn loopback_throughput_transfers_all_bytes() {
        let report = loopback_throughput(2 * 1024 * 1024, 64 * 1024).unwrap();
        assert_eq!(report.bytes, 2 * 1024 * 1024);
        assert!(report.elapsed_ms >= 0.0);
        assert!(report.mb_per_sec > 0.0, "{report:?}");
        assert_eq!(report.chunk_bytes, 64 * 1024);
    }

    #[test]
    fn loopback_throughput_rejects_bad_config() {
        assert!(loopback_throughput(0, 1024).is_err());
        assert!(loopback_throughput(1024, 0).is_err());
    }

    #[test]
    fn gateway_lookup_does_not_panic() {
        let _ = default_gateway();
    }
}
