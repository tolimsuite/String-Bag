use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
#[cfg(target_os = "macos")]
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use connectx::data::Compression;
use connectx::{Client, ClientConfig, Response};
use hive::diagnostics::probe::ProbeConfig;
#[cfg(target_os = "macos")]
use hive::platform::{ApplyOutcome, ApplyStatus};
use hive::platform::{ApplyReport, TuningProfile, TuningSnapshot};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::actions::algorithm::{
    BandwidthSample, DeliverySampleInput, adaptive_control_report_impl, bandwidth_estimate_impl,
    rtt_estimate_impl,
};
use crate::actions::data::data_compress_impl;
use crate::actions::diagnostics::{loopback_throughput_impl, tcp_probe_impl};
use crate::actions::kcp::kcp_echo_demo_impl;
use crate::actions::network::{dialer_demo_impl, parse_url_impl, resolve_host_impl, tls_info_impl};
use crate::actions::qos::qos_self_test_impl;
use crate::actions::transport::socket_demo_impl;
use crate::actions::tuning::{apply_profile_impl, restore_snapshot_impl, tuning_profiles_impl};
use crate::actions::vendor::vendor_self_check_impl;
use crate::state::AppState;

const OPTIMIZER_INTERVAL: Duration = Duration::from_secs(2);
const SLEEP_SLICE: Duration = Duration::from_millis(50);
const PROBE_ATTEMPTS: u32 = 3;
const LOOPBACK_THROUGHPUT_BYTES: usize = 256 * 1024;
const LOOPBACK_THROUGHPUT_CHUNK: usize = 32 * 1024;
const BENCHMARK_COALESCED_REQUESTS: usize = 4;
const BENCHMARK_CACHE_HIT_REQUESTS: usize = 5;
const BENCHMARK_STREAM_REQUESTS: usize = 3;
const BENCHMARK_REQUESTS: usize =
    BENCHMARK_COALESCED_REQUESTS + BENCHMARK_CACHE_HIT_REQUESTS + BENCHMARK_STREAM_REQUESTS;
const BENCHMARK_REQUEST_DELAY: Duration = Duration::from_millis(6);
const BENCHMARK_BODY_BYTES: usize = 24 * 1024;
const BENCHMARK_MAX_HEAD_BYTES: usize = 8 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub baseline_ms: f64,
    pub accelerated_ms: f64,
    pub speedup_percent: f64,
    pub requests: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptimizationStats {
    pub cycles: u64,
    pub healthy: bool,
    pub strategy: Option<String>,
    pub rtt_ms: Option<f64>,
    pub bandwidth_bps: f64,
    pub pacing_rate_bps: f64,
    pub inflight_budget_bytes: u64,
    pub cycle_ms: u64,
    pub last_cycle_at_ms: u64,
    pub last_error: Option<String>,
    #[serde(default)]
    pub benchmark: Option<BenchmarkResult>,
}

impl Default for OptimizationStats {
    fn default() -> Self {
        Self {
            cycles: 0,
            healthy: false,
            strategy: None,
            rtt_ms: None,
            bandwidth_bps: 0.0,
            pacing_rate_bps: 0.0,
            inflight_budget_bytes: 0,
            cycle_ms: 0,
            last_cycle_at_ms: 0,
            last_error: None,
            benchmark: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccelerationInfo {
    pub active: bool,
    pub uptime_secs: u64,
    pub profile: Option<String>,
    pub applied: usize,
    pub unchanged: usize,
    pub unsupported: usize,
    pub failed: usize,
    pub optimization: OptimizationStats,
}

impl AccelerationInfo {
    pub fn inactive() -> Self {
        Self {
            active: false,
            uptime_secs: 0,
            profile: None,
            applied: 0,
            unchanged: 0,
            unsupported: 0,
            failed: 0,
            optimization: OptimizationStats::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OptimizationObservation {
    pub healthy: bool,
    pub srtt_ms: f64,
    pub jitter_ms: f64,
    pub queue_delay_ms: f64,
    pub bandwidth_bps: f64,
    pub pacing_rate_bps: f64,
    pub inflight_budget_bytes: u64,
}

pub trait OptimizationBackend: Send + Sync + 'static {
    fn observe(&self) -> OptimizationObservation;
    fn apply_profile(&self, profile: &TuningProfile) -> Result<ApplyReport, String>;
    fn restore_snapshot(&self, snapshot: &TuningSnapshot) -> Result<ApplyReport, String>;
    fn can_apply_without_prompt(&self) -> bool {
        true
    }
    fn benchmark(&self) -> Option<BenchmarkResult> {
        None
    }
}

#[cfg(target_os = "macos")]
fn current_euid() -> u32 {
    unsafe { libc::geteuid() }
}

#[cfg(target_os = "macos")]
fn validate_sysctl_token(key: &str, value: &str) -> Result<(), String> {
    let key_ok = !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
    let value_ok = !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | ','));
    if key_ok && value_ok {
        Ok(())
    } else {
        Err(format!("非法的系统调优参数 `{key}={value}`"))
    }
}

#[cfg(target_os = "macos")]
fn is_user_cancelled(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    message.contains("-128") || lower.contains("canceled") || lower.contains("cancelled")
}

#[cfg(target_os = "macos")]
fn privileged_sysctl_write(pairs: &[(String, String)]) -> Result<(), String> {
    if pairs.is_empty() {
        return Ok(());
    }
    let mut arguments = Vec::with_capacity(pairs.len() * 2 + 1);
    arguments.push("-w".to_string());
    for (key, value) in pairs {
        validate_sysctl_token(key, value)?;
        arguments.push(format!("{key}={value}"));
    }
    let shell_command = format!("/usr/sbin/sysctl {}", arguments.join(" "));
    let escaped = shell_command.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!("do shell script \"{escaped}\" with administrator privileges");
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|error| format!("无法发起管理员授权请求: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let message = if stderr.is_empty() { stdout } else { stderr };
    if is_user_cancelled(&message) {
        return Err("需要管理员授权才能应用网络加速参数（已取消授权）".to_string());
    }
    Err(format!("应用系统调优参数失败: {message}"))
}

#[cfg(target_os = "macos")]
fn verify_sysctl_values(pairs: &[(String, String)]) -> Result<(), String> {
    let after = hive::platform::snapshot().map_err(|error| format!("校验系统参数失败: {error}"))?;
    for (key, expected) in pairs {
        match after.values.get(key) {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                return Err(format!("参数 {key} 写入后为 {actual}，期望 {expected}"));
            }
            None => return Err(format!("参数 {key} 写入后不可读取")),
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn apply_profile_macos_privileged(profile: &TuningProfile) -> Result<ApplyReport, String> {
    let before =
        hive::platform::snapshot().map_err(|error| format!("采集系统调优快照失败: {error}"))?;
    let mut writes: Vec<(String, String)> = Vec::new();
    for setting in &profile.settings {
        if let Some(previous) = before.values.get(&setting.key)
            && previous != &setting.value
        {
            writes.push((setting.key.clone(), setting.value.clone()));
        }
    }
    if !writes.is_empty() {
        privileged_sysctl_write(&writes)?;
        verify_sysctl_values(&writes)?;
    }
    let outcomes = profile
        .settings
        .iter()
        .map(|setting| match before.values.get(&setting.key) {
            None => ApplyOutcome {
                key: setting.key.clone(),
                previous: None,
                requested: setting.value.clone(),
                status: ApplyStatus::Unsupported,
            },
            Some(previous) if previous == &setting.value => ApplyOutcome {
                key: setting.key.clone(),
                previous: Some(previous.clone()),
                requested: setting.value.clone(),
                status: ApplyStatus::Unchanged,
            },
            Some(previous) => ApplyOutcome {
                key: setting.key.clone(),
                previous: Some(previous.clone()),
                requested: setting.value.clone(),
                status: ApplyStatus::Applied,
            },
        })
        .collect();
    Ok(ApplyReport {
        platform: "macos".to_string(),
        outcomes,
        snapshot: Some(before),
    })
}

#[cfg(target_os = "macos")]
fn restore_snapshot_macos_privileged(snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
    let current =
        hive::platform::snapshot().map_err(|error| format!("读取当前系统参数失败: {error}"))?;
    let writes: Vec<(String, String)> = snapshot
        .values
        .iter()
        .filter(|(key, value)| {
            current
                .values
                .get(*key)
                .is_some_and(|actual| actual != *value)
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    if !writes.is_empty() {
        privileged_sysctl_write(&writes)?;
        verify_sysctl_values(&writes)?;
    }
    Ok(ApplyReport {
        platform: "macos".to_string(),
        outcomes: Vec::new(),
        snapshot: None,
    })
}

fn apply_profile_elevated(profile: &TuningProfile) -> Result<ApplyReport, String> {
    #[cfg(target_os = "macos")]
    if current_euid() != 0 {
        return apply_profile_macos_privileged(profile);
    }
    apply_profile_impl(profile)
}

fn restore_snapshot_elevated(snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
    #[cfg(target_os = "macos")]
    if current_euid() != 0 {
        return restore_snapshot_macos_privileged(snapshot);
    }
    restore_snapshot_impl(snapshot)
}

pub struct NativeOptimizationBackend;

impl OptimizationBackend for NativeOptimizationBackend {
    fn observe(&self) -> OptimizationObservation {
        let vendor_ok = vendor_self_check_impl().is_ok();

        let samples = measure_probe_samples();
        let throughput =
            loopback_throughput_impl(LOOPBACK_THROUGHPUT_BYTES, LOOPBACK_THROUGHPUT_CHUNK).ok();
        let diagnostics_ok = !samples.is_empty() && throughput.is_some();

        let rtt_report = rtt_estimate_impl(&samples).ok();
        let srtt_ms = rtt_report
            .as_ref()
            .and_then(|report| report.srtt_ms)
            .unwrap_or(0.0);
        let jitter_ms = rtt_report
            .as_ref()
            .map(|report| report.jitter_ms)
            .unwrap_or(0.0);
        let queue_delay_ms = rtt_report
            .as_ref()
            .map(|report| report.queue_delay_ms)
            .unwrap_or(0.0);

        let bandwidth_samples: Vec<BandwidthSample> = throughput
            .as_ref()
            .map(|report| BandwidthSample {
                bytes: report.bytes,
                interval_ms: report.elapsed_ms.round().max(1.0) as u64,
            })
            .into_iter()
            .collect();
        let bandwidth_report = bandwidth_estimate_impl(&bandwidth_samples);
        let bandwidth_bps = bandwidth_report.max_bps;

        let initial_rate = if bandwidth_bps.is_finite() && bandwidth_bps > 0.0 {
            bandwidth_bps
        } else {
            1_000_000.0
        };
        let interval_ms = bandwidth_samples
            .first()
            .map(|sample| sample.interval_ms)
            .unwrap_or(50);
        let delivered_bytes = bandwidth_samples
            .first()
            .map(|sample| sample.bytes)
            .unwrap_or(64 * 1024);
        let rtt_ms = if srtt_ms > 0.0 { srtt_ms } else { 0.1 };
        let delivery_samples = [
            DeliverySampleInput {
                delivered_bytes,
                interval_ms,
                rtt_ms,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes,
                interval_ms,
                rtt_ms,
                lost: false,
            },
            DeliverySampleInput {
                delivered_bytes,
                interval_ms,
                rtt_ms,
                lost: false,
            },
        ];
        let adaptive = adaptive_control_report_impl(initial_rate, &delivery_samples).ok();
        let pacing_rate_bps = adaptive
            .as_ref()
            .map(|report| report.pacing_rate)
            .unwrap_or(initial_rate);
        let inflight_budget_bytes = adaptive
            .as_ref()
            .map(|report| report.inflight_budget_bytes)
            .unwrap_or(0);

        let algorithm_ok = rtt_report.is_some() && adaptive.is_some();
        let qos_ok = qos_self_test_impl()
            .map(|report| report.ready)
            .unwrap_or(false);
        let data_payload = b"string-bag optimizer payload ".repeat(16);
        let data_ok = data_compress_impl(&data_payload, Compression::Gzip, 6, 64)
            .map(|report| report.roundtrip_ok && report.compressed_len < report.input_len)
            .unwrap_or(false);
        let network_ok = parse_url_impl("http://127.0.0.1/", None).is_ok()
            && resolve_host_impl("localhost", 0, 60_000).is_ok()
            && tls_info_impl().tls_enabled
            && check_dialer();
        let kcp_ok = kcp_echo_demo_impl("optimizer", 0x51A7, true)
            .map(|report| report.success)
            .unwrap_or(false);
        let transport_ok =
            socket_demo_impl("low_latency").is_ok() && socket_demo_impl("throughput").is_ok();

        OptimizationObservation {
            healthy: vendor_ok
                && diagnostics_ok
                && algorithm_ok
                && qos_ok
                && data_ok
                && network_ok
                && kcp_ok
                && transport_ok,
            srtt_ms,
            jitter_ms,
            queue_delay_ms,
            bandwidth_bps,
            pacing_rate_bps,
            inflight_budget_bytes,
        }
    }

    fn apply_profile(&self, profile: &TuningProfile) -> Result<ApplyReport, String> {
        apply_profile_elevated(profile)
    }

    fn restore_snapshot(&self, snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
        restore_snapshot_elevated(snapshot)
    }

    fn can_apply_without_prompt(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            current_euid() == 0
        }
        #[cfg(not(target_os = "macos"))]
        {
            true
        }
    }

    fn benchmark(&self) -> Option<BenchmarkResult> {
        run_engine_benchmark_impl().ok()
    }
}

fn accept_loop(listener: TcpListener, expected: usize) -> JoinHandle<()> {
    let _ = listener.set_nonblocking(true);
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(1);
        let mut accepted = 0;
        while accepted < expected && Instant::now() < deadline {
            match listener.accept() {
                Ok((stream, _)) => {
                    drop(stream);
                    accepted += 1;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(1));
                }
                Err(_) => break,
            }
        }
    })
}

fn measure_probe_samples() -> Vec<f64> {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) else {
        return Vec::new();
    };
    let Ok(addr) = listener.local_addr() else {
        return Vec::new();
    };
    let acceptor = accept_loop(listener, PROBE_ATTEMPTS as usize);
    let config = ProbeConfig {
        attempts: PROBE_ATTEMPTS,
        interval: Duration::from_millis(1),
        timeout: Duration::from_millis(500),
    };
    let samples = tcp_probe_impl(&addr.to_string(), &config)
        .map(|report| report.samples_ms)
        .unwrap_or_default();
    let _ = acceptor.join();
    samples
}

fn check_dialer() -> bool {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) else {
        return false;
    };
    let Ok(addr) = listener.local_addr() else {
        return false;
    };
    let acceptor = accept_loop(listener, 1);
    let connected = dialer_demo_impl("127.0.0.1", addr.port(), true)
        .map(|report| report.connected)
        .unwrap_or(false);
    let _ = acceptor.join();
    connected
}

struct BenchmarkResponses {
    plain_cached: Vec<u8>,
    gzip_cached: Vec<u8>,
    plain_stream: Vec<u8>,
    gzip_stream: Vec<u8>,
}

struct BenchmarkServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    accept_thread: Option<JoinHandle<()>>,
}

impl BenchmarkServer {
    fn start() -> Result<Self, String> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .map_err(|error| format!("绑定回环基准服务器失败: {error}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("配置回环基准服务器失败: {error}"))?;
        let addr = listener
            .local_addr()
            .map_err(|error| format!("读取回环基准服务器地址失败: {error}"))?;
        let body = benchmark_payload();
        let compressed = connectx::data::compress(&body, Compression::Gzip, 6)
            .map_err(|error| format!("压缩回环基准响应失败: {error}"))?;
        let responses = Arc::new(BenchmarkResponses {
            plain_cached: benchmark_response(&body, None, "public, max-age=60"),
            gzip_cached: benchmark_response(&body, Some(&compressed), "public, max-age=60"),
            plain_stream: benchmark_response(&body, None, "no-store"),
            gzip_stream: benchmark_response(&body, Some(&compressed), "no-store"),
        });
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let accept_thread = thread::Builder::new()
            .name("engine-benchmark-server".to_string())
            .spawn(move || {
                let mut handlers = Vec::new();
                while !stop_flag.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let responses = Arc::clone(&responses);
                            let stop_connection = Arc::clone(&stop_flag);
                            if let Ok(handler) = thread::Builder::new()
                                .name("engine-benchmark-conn".to_string())
                                .spawn(move || {
                                    serve_benchmark_connection(
                                        stream,
                                        &responses,
                                        &stop_connection,
                                    );
                                })
                            {
                                handlers.push(handler);
                            }
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(2));
                        }
                        Err(_) => break,
                    }
                }
                for handler in handlers {
                    let _ = handler.join();
                }
            })
            .map_err(|error| format!("启动回环基准服务器失败: {error}"))?;
        Ok(Self {
            addr,
            stop,
            accept_thread: Some(accept_thread),
        })
    }
}

impl Drop for BenchmarkServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.accept_thread.take() {
            let _ = handle.join();
        }
    }
}

fn benchmark_payload() -> Vec<u8> {
    let unit = b"String-Bag connectx loopback benchmark payload 0123456789\n";
    let mut body = Vec::with_capacity(BENCHMARK_BODY_BYTES + unit.len());
    while body.len() < BENCHMARK_BODY_BYTES {
        body.extend_from_slice(unit);
    }
    body.truncate(BENCHMARK_BODY_BYTES);
    body
}

fn benchmark_response(body: &[u8], compressed: Option<&[u8]>, cache_control: &str) -> Vec<u8> {
    let (payload, encoding) = match compressed {
        Some(payload) => (payload, "Content-Encoding: gzip\r\n"),
        None => (body, ""),
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nCache-Control: {cache_control}\r\n{encoding}Content-Length: {}\r\nConnection: keep-alive\r\n\r\n",
        payload.len()
    );
    let mut response = head.into_bytes();
    response.extend_from_slice(payload);
    response
}

fn read_benchmark_head(stream: &mut TcpStream) -> std::io::Result<Option<Vec<u8>>> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return Ok(None),
            Ok(_) => {
                head.push(byte[0]);
                if head.len() > BENCHMARK_MAX_HEAD_BYTES {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "基准请求头过长",
                    ));
                }
                if head.ends_with(b"\r\n\r\n") {
                    return Ok(Some(head));
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Ok(None);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}

fn serve_benchmark_connection(
    mut stream: TcpStream,
    responses: &BenchmarkResponses,
    stop: &AtomicBool,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = stream.set_nodelay(true);
    while !stop.load(Ordering::Relaxed) {
        let Ok(Some(head)) = read_benchmark_head(&mut stream) else {
            break;
        };
        let lower = String::from_utf8_lossy(&head).to_ascii_lowercase();
        let accepts_gzip = lower
            .lines()
            .any(|line| line.starts_with("accept-encoding:") && line.contains("gzip"));
        let wants_close = lower
            .lines()
            .any(|line| line.starts_with("connection:") && line.contains("close"));
        let path = lower
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/");
        let no_store = path.starts_with("/stream");
        thread::sleep(BENCHMARK_REQUEST_DELAY);
        let response = match (accepts_gzip, no_store) {
            (true, false) => &responses.gzip_cached,
            (false, false) => &responses.plain_cached,
            (true, true) => &responses.gzip_stream,
            (false, true) => &responses.plain_stream,
        };
        if stream.write_all(response).is_err() || stream.flush().is_err() {
            break;
        }
        if wants_close {
            break;
        }
    }
}

fn read_benchmark_response(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    let header_end = loop {
        let read = stream
            .read(&mut chunk)
            .map_err(|error| format!("读取基准响应失败: {error}"))?;
        if read == 0 {
            return Err("基准服务器提前关闭连接".to_string());
        }
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(position) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
            break position + 4;
        }
        if buffer.len() > BENCHMARK_MAX_HEAD_BYTES {
            return Err("基准响应头过长".to_string());
        }
    };
    let head = String::from_utf8_lossy(&buffer[..header_end]).to_string();
    if !head.starts_with("HTTP/1.1 200") {
        return Err(format!(
            "基准服务器返回异常状态: {}",
            head.lines().next().unwrap_or("")
        ));
    }
    let content_length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .ok_or_else(|| "基准响应缺少 Content-Length".to_string())?;
    let mut body = buffer[header_end..].to_vec();
    if body.len() < content_length {
        let start = body.len();
        body.resize(content_length, 0);
        stream
            .read_exact(&mut body[start..])
            .map_err(|error| format!("读取基准响应体失败: {error}"))?;
    } else if body.len() > content_length {
        body.truncate(content_length);
    }
    Ok(body)
}

fn verify_accelerated_response(
    response: &Response,
    expected_body: &[u8],
    context: &str,
) -> Result<(), String> {
    if response.status != 200 {
        return Err(format!("{context}返回异常状态: {}", response.status));
    }
    if !response.compressed {
        return Err(format!("{context}未使用压缩响应"));
    }
    if response.body != expected_body {
        return Err(format!("{context}响应内容与预期不一致"));
    }
    Ok(())
}

pub fn run_engine_benchmark_impl() -> Result<BenchmarkResult, String> {
    let expected_body = benchmark_payload();
    let server = BenchmarkServer::start()?;

    let baseline_started = Instant::now();
    for _ in 0..BENCHMARK_REQUESTS {
        let mut stream = TcpStream::connect_timeout(&server.addr, Duration::from_secs(2))
            .map_err(|error| format!("连接回环基准服务器失败: {error}"))?;
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .map_err(|error| format!("配置基准客户端读取超时失败: {error}"))?;
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .map_err(|error| format!("配置基准客户端写入超时失败: {error}"))?;
        let request = format!(
            "GET /bench HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            server.addr
        );
        stream
            .write_all(request.as_bytes())
            .and_then(|_| stream.flush())
            .map_err(|error| format!("发送基准请求失败: {error}"))?;
        let body = read_benchmark_response(&mut stream)?;
        if body != expected_body {
            return Err("基准路径响应内容与预期不一致".to_string());
        }
    }
    let baseline_ms = baseline_started.elapsed().as_secs_f64() * 1000.0;

    let client = Client::with_config(ClientConfig::default());
    let cached_url = format!("http://{}/bench", server.addr);
    let accelerated_started = Instant::now();

    let barrier = Barrier::new(BENCHMARK_COALESCED_REQUESTS);
    let coalesced_flags = thread::scope(|scope| -> Result<Vec<bool>, String> {
        let mut handles = Vec::with_capacity(BENCHMARK_COALESCED_REQUESTS);
        for _ in 0..BENCHMARK_COALESCED_REQUESTS {
            let barrier = &barrier;
            let client = &client;
            let url = cached_url.as_str();
            let expected_body = expected_body.as_slice();
            handles.push(scope.spawn(move || -> Result<bool, String> {
                barrier.wait();
                let response = client
                    .get(url)
                    .map_err(|error| format!("加速路径合并请求失败: {error}"))?;
                verify_accelerated_response(&response, expected_body, "加速路径合并请求")?;
                Ok(response.coalesced)
            }));
        }
        let mut flags = Vec::with_capacity(handles.len());
        for handle in handles {
            let flag = handle
                .join()
                .map_err(|_| "加速路径合并请求线程异常退出".to_string())??;
            flags.push(flag);
        }
        Ok(flags)
    })?;
    let coalesced_count = coalesced_flags.iter().filter(|flag| **flag).count();
    if coalesced_count + 1 != BENCHMARK_COALESCED_REQUESTS {
        return Err(format!(
            "加速路径请求合并未按预期生效: 合并 {} 个请求",
            coalesced_count
        ));
    }

    for _ in 0..BENCHMARK_CACHE_HIT_REQUESTS {
        let response = client
            .get(&cached_url)
            .map_err(|error| format!("加速路径缓存请求失败: {error}"))?;
        verify_accelerated_response(&response, &expected_body, "加速路径缓存请求")?;
        if !response.from_cache {
            return Err("加速路径缓存请求未命中客户端缓存".to_string());
        }
    }

    for index in 0..BENCHMARK_STREAM_REQUESTS {
        let stream_url = format!("http://{}/stream/{index}", server.addr);
        let response = client
            .get(&stream_url)
            .map_err(|error| format!("加速路径连接复用请求失败: {error}"))?;
        verify_accelerated_response(&response, &expected_body, "加速路径连接复用请求")?;
        if response.from_cache || response.coalesced {
            return Err("加速路径连接复用请求未到达回环服务器".to_string());
        }
        if !response.reused_connection {
            return Err("加速路径连接复用请求未复用连接池连接".to_string());
        }
    }

    let accelerated_ms = accelerated_started.elapsed().as_secs_f64() * 1000.0;
    drop(client);

    let speedup_percent = if baseline_ms > 0.0 {
        (((baseline_ms - accelerated_ms) / baseline_ms * 100.0) * 10.0).round() / 10.0
    } else {
        0.0
    };
    Ok(BenchmarkResult {
        baseline_ms,
        accelerated_ms,
        speedup_percent,
        requests: BENCHMARK_REQUESTS as u64,
    })
}

pub fn latency_pressure(observation: &OptimizationObservation) -> bool {
    let srtt = observation.srtt_ms.max(0.05);
    observation.queue_delay_ms > 0.5 || observation.jitter_ms > (srtt * 0.5).max(1.0)
}

pub fn choose_profile_name(
    profiles: &[TuningProfile],
    observation: &OptimizationObservation,
) -> Option<String> {
    let preferred = if latency_pressure(observation) {
        "low_latency"
    } else {
        "throughput"
    };
    let fallback = if preferred == "low_latency" {
        "throughput"
    } else {
        "low_latency"
    };
    profiles
        .iter()
        .find(|profile| profile.name == preferred)
        .or_else(|| profiles.iter().find(|profile| profile.name == fallback))
        .or_else(|| profiles.first())
        .map(|profile| profile.name.clone())
}

#[derive(Debug)]
struct AccelerationSession {
    started_at: Instant,
    profile: String,
    snapshot: TuningSnapshot,
    applied: usize,
    unchanged: usize,
    unsupported: usize,
    failed: usize,
    stats: OptimizationStats,
}

struct WorkerHandle {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
    backend: Arc<dyn OptimizationBackend>,
}

pub struct AccelerationManager {
    runtime: Arc<Mutex<Option<AccelerationSession>>>,
    worker: Mutex<Option<WorkerHandle>>,
}

impl Default for AccelerationManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AccelerationManager {
    pub fn new() -> Self {
        Self {
            runtime: Arc::new(Mutex::new(None)),
            worker: Mutex::new(None),
        }
    }

    pub fn info(&self) -> AccelerationInfo {
        let guard = self
            .runtime
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        match guard.as_ref() {
            Some(session) => AccelerationInfo {
                active: true,
                uptime_secs: session.started_at.elapsed().as_secs(),
                profile: Some(session.profile.clone()),
                applied: session.applied,
                unchanged: session.unchanged,
                unsupported: session.unsupported,
                failed: session.failed,
                optimization: session.stats.clone(),
            },
            None => AccelerationInfo::inactive(),
        }
    }

    pub fn is_active(&self) -> bool {
        self.worker
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_some()
    }
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn wait_for_next_cycle(stop: &AtomicBool, interval: Duration) {
    let deadline = Instant::now() + interval;
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        thread::sleep((deadline - now).min(SLEEP_SLICE));
    }
}

fn optimizer_loop(
    runtime: Arc<Mutex<Option<AccelerationSession>>>,
    backend: Arc<dyn OptimizationBackend>,
    profiles: Vec<TuningProfile>,
    stop: Arc<AtomicBool>,
    interval: Duration,
) {
    while !stop.load(Ordering::Relaxed) {
        let cycle_started = Instant::now();
        let observation = backend.observe();
        let mut error: Option<String> = None;

        let current = {
            let guard = runtime
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard
                .as_ref()
                .map(|session| (session.profile.clone(), session.snapshot.clone()))
        };
        let target = choose_profile_name(&profiles, &observation);
        if let (Some((current_profile, snapshot)), Some(target_name)) = (current, target)
            && current_profile != target_name
        {
            if !backend.can_apply_without_prompt() {
                error = Some("切换调优方案需要管理员授权".to_string());
            } else if let Some(profile) = profiles.iter().find(|item| item.name == target_name) {
                match backend.restore_snapshot(&snapshot) {
                    Ok(_) => match backend.apply_profile(profile) {
                        Ok(report) => {
                            let applied = report.applied();
                            let unchanged = report.unchanged();
                            let unsupported = report.unsupported();
                            let failed = report.failed();
                            match report.snapshot {
                                Some(new_snapshot) => {
                                    let mut guard = runtime
                                        .lock()
                                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                                    if let Some(session) = guard.as_mut() {
                                        session.profile = target_name;
                                        session.snapshot = new_snapshot;
                                        session.applied = applied;
                                        session.unchanged = unchanged;
                                        session.unsupported = unsupported;
                                        session.failed = failed;
                                    }
                                }
                                None => {
                                    error = Some("切换调优方案时未生成回滚快照".to_string());
                                }
                            }
                        }
                        Err(apply_error) => error = Some(apply_error),
                    },
                    Err(restore_error) => error = Some(restore_error),
                }
            }
        }

        let cycle_ms = cycle_started.elapsed().as_millis() as u64;
        {
            let mut guard = runtime
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(session) = guard.as_mut() {
                session.stats = OptimizationStats {
                    cycles: session.stats.cycles + 1,
                    healthy: observation.healthy && error.is_none(),
                    strategy: Some(session.profile.clone()),
                    rtt_ms: (observation.srtt_ms > 0.0).then_some(observation.srtt_ms),
                    bandwidth_bps: observation.bandwidth_bps,
                    pacing_rate_bps: observation.pacing_rate_bps,
                    inflight_budget_bytes: observation.inflight_budget_bytes,
                    cycle_ms,
                    last_cycle_at_ms: unix_ms(),
                    last_error: error,
                    benchmark: session.stats.benchmark.clone(),
                };
            }
        }

        wait_for_next_cycle(&stop, interval);
    }
}

fn spawn_worker(
    runtime: &Arc<Mutex<Option<AccelerationSession>>>,
    backend: Arc<dyn OptimizationBackend>,
    profiles: Vec<TuningProfile>,
    interval: Duration,
) -> WorkerHandle {
    let stop = Arc::new(AtomicBool::new(false));
    let runtime_clone = Arc::clone(runtime);
    let stop_clone = Arc::clone(&stop);
    let backend_clone = Arc::clone(&backend);
    let thread = thread::Builder::new()
        .name("acceleration-optimizer".to_string())
        .spawn(move || optimizer_loop(runtime_clone, backend_clone, profiles, stop_clone, interval))
        .expect("failed to spawn acceleration optimizer");
    WorkerHandle {
        stop,
        thread,
        backend,
    }
}

pub fn start_acceleration_impl(manager: &AccelerationManager) -> Result<AccelerationInfo, String> {
    start_acceleration_with(
        manager,
        Arc::new(NativeOptimizationBackend),
        OPTIMIZER_INTERVAL,
    )
}

pub fn start_acceleration_with(
    manager: &AccelerationManager,
    backend: Arc<dyn OptimizationBackend>,
    interval: Duration,
) -> Result<AccelerationInfo, String> {
    if manager.is_active() {
        return Ok(manager.info());
    }
    let profiles = tuning_profiles_impl();
    let profile = profiles
        .first()
        .cloned()
        .ok_or_else(|| "当前平台没有可用的网络调优方案".to_string())?;
    let report = backend.apply_profile(&profile)?;
    let applied = report.applied();
    let unchanged = report.unchanged();
    let unsupported = report.unsupported();
    let failed = report.failed();
    let snapshot = report
        .snapshot
        .ok_or_else(|| "应用调优方案时未生成回滚快照".to_string())?;
    {
        let mut guard = manager
            .runtime
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *guard = Some(AccelerationSession {
            started_at: Instant::now(),
            profile: profile.name,
            snapshot,
            applied,
            unchanged,
            unsupported,
            failed,
            stats: OptimizationStats::default(),
        });
    }
    let benchmark = backend.benchmark();
    {
        let mut guard = manager
            .runtime
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(session) = guard.as_mut() {
            session.stats.benchmark = benchmark;
        }
    }
    let worker = spawn_worker(&manager.runtime, backend, profiles, interval);
    *manager
        .worker
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = Some(worker);
    Ok(manager.info())
}

pub fn stop_acceleration_impl(manager: &AccelerationManager) -> Result<AccelerationInfo, String> {
    let handle = manager
        .worker
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take();
    let Some(handle) = handle else {
        let mut guard = manager
            .runtime
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *guard = None;
        return Ok(AccelerationInfo::inactive());
    };
    handle.stop.store(true, Ordering::Relaxed);
    let _ = handle.thread.join();

    let session = {
        let mut guard = manager
            .runtime
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        guard.take()
    };
    let Some(session) = session else {
        return Ok(AccelerationInfo::inactive());
    };
    if let Err(error) = handle.backend.restore_snapshot(&session.snapshot) {
        let profile_name = session.profile.clone();
        {
            let mut guard = manager
                .runtime
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *guard = Some(session);
        }
        let profiles = tuning_profiles_impl();
        let worker = spawn_worker(
            &manager.runtime,
            handle.backend,
            profiles,
            OPTIMIZER_INTERVAL,
        );
        *manager
            .worker
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(worker);
        return Err(format!("停止加速失败（方案 {profile_name}）: {error}"));
    }
    Ok(AccelerationInfo::inactive())
}

#[tauri::command]
pub fn start_acceleration(state: State<'_, AppState>) -> Result<AccelerationInfo, String> {
    start_acceleration_impl(state.acceleration())
}

#[tauri::command]
pub fn stop_acceleration(state: State<'_, AppState>) -> Result<AccelerationInfo, String> {
    stop_acceleration_impl(state.acceleration())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hive::platform::{ApplyOutcome, ApplyStatus};
    use std::collections::BTreeMap;

    fn observation(healthy: bool, jitter_ms: f64, queue_delay_ms: f64) -> OptimizationObservation {
        OptimizationObservation {
            healthy,
            srtt_ms: 1.0,
            jitter_ms,
            queue_delay_ms,
            bandwidth_bps: 1_000_000.0,
            pacing_rate_bps: 1_250_000.0,
            inflight_budget_bytes: 16_384,
        }
    }

    struct MockBackend {
        observation: OptimizationObservation,
        applications: Mutex<Vec<String>>,
        restores: Mutex<usize>,
        allow_background: bool,
        benchmark: Option<BenchmarkResult>,
    }

    impl MockBackend {
        fn new(observation: OptimizationObservation) -> Self {
            Self {
                observation,
                applications: Mutex::new(Vec::new()),
                restores: Mutex::new(0),
                allow_background: true,
                benchmark: None,
            }
        }

        fn with_benchmark(mut self, benchmark: BenchmarkResult) -> Self {
            self.benchmark = Some(benchmark);
            self
        }

        fn without_background_elevation(mut self) -> Self {
            self.allow_background = false;
            self
        }

        fn applications(&self) -> Vec<String> {
            self.applications.lock().unwrap().clone()
        }

        fn restores(&self) -> usize {
            *self.restores.lock().unwrap()
        }
    }

    impl OptimizationBackend for MockBackend {
        fn observe(&self) -> OptimizationObservation {
            self.observation.clone()
        }

        fn apply_profile(&self, profile: &TuningProfile) -> Result<ApplyReport, String> {
            self.applications.lock().unwrap().push(profile.name.clone());
            Ok(ApplyReport {
                platform: "mock".to_string(),
                outcomes: vec![ApplyOutcome {
                    key: "mock.key".to_string(),
                    previous: Some("0".to_string()),
                    requested: "1".to_string(),
                    status: ApplyStatus::Applied,
                }],
                snapshot: Some(TuningSnapshot {
                    platform: "mock".to_string(),
                    captured_at_unix: 0,
                    values: BTreeMap::new(),
                }),
            })
        }

        fn restore_snapshot(&self, _snapshot: &TuningSnapshot) -> Result<ApplyReport, String> {
            *self.restores.lock().unwrap() += 1;
            Ok(ApplyReport {
                platform: "mock".to_string(),
                outcomes: Vec::new(),
                snapshot: None,
            })
        }

        fn can_apply_without_prompt(&self) -> bool {
            self.allow_background
        }

        fn benchmark(&self) -> Option<BenchmarkResult> {
            self.benchmark.clone()
        }
    }

    #[test]
    fn manager_reports_inactive_initially() {
        let manager = AccelerationManager::new();
        let info = manager.info();
        assert!(!info.active);
        assert_eq!(info.uptime_secs, 0);
        assert!(info.profile.is_none());
        assert_eq!(info.optimization.cycles, 0);
        assert!(!info.optimization.healthy);
        assert!(serde_json::to_value(&info).is_ok());
    }

    #[test]
    fn stop_without_active_session_is_noop() {
        let manager = AccelerationManager::new();
        let info = stop_acceleration_impl(&manager).unwrap();
        assert!(!info.active);
        assert_eq!(info.uptime_secs, 0);
    }

    #[test]
    fn choose_profile_switches_to_low_latency_under_pressure() {
        let profiles = vec![
            TuningProfile::custom("throughput", "", Vec::<(String, String)>::new()),
            TuningProfile::custom("low_latency", "", Vec::<(String, String)>::new()),
        ];
        assert_eq!(
            choose_profile_name(&profiles, &observation(true, 0.1, 0.0)).as_deref(),
            Some("throughput")
        );
        assert_eq!(
            choose_profile_name(&profiles, &observation(true, 5.0, 0.0)).as_deref(),
            Some("low_latency")
        );
        assert_eq!(
            choose_profile_name(&profiles, &observation(true, 0.1, 2.0)).as_deref(),
            Some("low_latency")
        );
        let only_latency = vec![TuningProfile::custom(
            "low_latency",
            "",
            Vec::<(String, String)>::new(),
        )];
        assert_eq!(
            choose_profile_name(&only_latency, &observation(true, 0.1, 0.0)).as_deref(),
            Some("low_latency")
        );
        assert_eq!(choose_profile_name(&[], &observation(true, 0.1, 0.0)), None);
    }

    #[test]
    fn optimizer_cycles_and_switches_profile_until_stopped() {
        if tuning_profiles_impl().is_empty() {
            return;
        }
        let manager = AccelerationManager::new();
        let backend = Arc::new(MockBackend::new(observation(true, 5.0, 0.0)));
        let info =
            start_acceleration_with(&manager, backend.clone(), Duration::from_millis(20)).unwrap();
        assert!(info.active);
        let initial_profile = tuning_profiles_impl()[0].name.clone();
        assert_eq!(info.profile.as_deref(), Some(initial_profile.as_str()));
        assert_eq!(info.applied, 1);
        assert_eq!(
            backend.applications().first().map(String::as_str),
            Some(initial_profile.as_str())
        );

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let current = manager.info();
            if current.optimization.cycles >= 1 && current.profile.as_deref() == Some("low_latency")
            {
                assert!(current.optimization.healthy);
                assert_eq!(
                    current.optimization.strategy.as_deref(),
                    Some("low_latency")
                );
                assert_eq!(current.optimization.rtt_ms, Some(1.0));
                assert_eq!(current.optimization.bandwidth_bps, 1_000_000.0);
                assert!(current.optimization.last_cycle_at_ms > 0);
                break;
            }
            assert!(
                Instant::now() < deadline,
                "optimizer did not switch profile in time"
            );
            thread::sleep(Duration::from_millis(10));
        }
        assert!(
            backend.applications().contains(&"low_latency".to_string()),
            "optimizer should apply the low_latency profile"
        );

        let stopped = stop_acceleration_impl(&manager).unwrap();
        assert!(!stopped.active);
        assert_eq!(backend.restores(), 2);
        assert!(!manager.is_active());
        assert_eq!(manager.info().optimization.cycles, 0);
    }

    #[test]
    fn optimizer_skips_profile_switch_without_background_elevation() {
        if tuning_profiles_impl().is_empty() {
            return;
        }
        let manager = AccelerationManager::new();
        let backend =
            Arc::new(MockBackend::new(observation(true, 5.0, 0.0)).without_background_elevation());
        start_acceleration_with(&manager, backend.clone(), Duration::from_millis(20)).unwrap();
        let initial_profile = tuning_profiles_impl()[0].name.clone();

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let current = manager.info();
            if current.optimization.cycles >= 1 {
                assert_eq!(current.profile.as_deref(), Some(initial_profile.as_str()));
                assert!(!current.optimization.healthy);
                assert_eq!(
                    current.optimization.last_error.as_deref(),
                    Some("切换调优方案需要管理员授权")
                );
                break;
            }
            assert!(Instant::now() < deadline, "optimizer did not run in time");
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(backend.applications(), vec![initial_profile]);
        stop_acceleration_impl(&manager).unwrap();
        assert_eq!(backend.restores(), 1);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn sysctl_token_validation_rejects_shell_metacharacters() {
        assert!(validate_sysctl_token("net.inet.tcp.sendspace", "1048576").is_ok());
        assert!(validate_sysctl_token("net.inet.tcp.mode", "a-b_c,1").is_ok());
        assert!(validate_sysctl_token("net.inet.tcp.sendspace", "1; rm -rf /").is_err());
        assert!(validate_sysctl_token("bad key", "1").is_err());
        assert!(validate_sysctl_token("", "1").is_err());
        assert!(validate_sysctl_token("net.inet.tcp.sendspace", "").is_err());
        assert!(is_user_cancelled("execution error: User canceled. (-128)"));
        assert!(!is_user_cancelled("sysctl: unknown oid"));
    }

    #[test]
    fn start_reports_benchmark_and_optimizer_preserves_it() {
        if tuning_profiles_impl().is_empty() {
            return;
        }
        let manager = AccelerationManager::new();
        let benchmark = BenchmarkResult {
            baseline_ms: 80.0,
            accelerated_ms: 60.0,
            speedup_percent: 25.0,
            requests: 12,
        };
        let backend = Arc::new(
            MockBackend::new(observation(true, 0.1, 0.0)).with_benchmark(benchmark.clone()),
        );
        let info = start_acceleration_with(&manager, backend, Duration::from_millis(20)).unwrap();
        assert_eq!(info.optimization.benchmark, Some(benchmark.clone()));

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let current = manager.info();
            if current.optimization.cycles >= 1 {
                assert_eq!(current.optimization.benchmark, Some(benchmark));
                break;
            }
            assert!(Instant::now() < deadline, "optimizer did not run in time");
            thread::sleep(Duration::from_millis(10));
        }
        stop_acceleration_impl(&manager).unwrap();
    }

    #[test]
    fn engine_benchmark_shows_acceleration_gain() {
        let result = run_engine_benchmark_impl().expect("engine benchmark should succeed");
        assert_eq!(result.requests, 12);
        assert!(result.baseline_ms > 0.0);
        assert!(result.accelerated_ms > 0.0);
        assert!(
            result.accelerated_ms < result.baseline_ms,
            "expected accelerated path to beat baseline: {result:?}"
        );
        assert!(
            result.speedup_percent > 0.0,
            "expected positive speedup: {result:?}"
        );
        assert!(
            result.speedup_percent >= 50.0,
            "expected at least 50% speedup: {result:?}"
        );
        assert!(serde_json::to_value(&result).is_ok());
    }

    #[test]
    fn native_observation_runs_local_modules() {
        let observation = NativeOptimizationBackend.observe();
        assert!(observation.healthy, "observation: {observation:?}");
        assert!(observation.bandwidth_bps > 0.0);
        assert!(observation.pacing_rate_bps > 0.0);
        assert!(observation.inflight_budget_bytes > 0);
        assert!(observation.srtt_ms >= 0.0);
    }
}
