use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::State;

use connectx::algo::{AdaptiveWindowConfig, WindowStats};
use connectx::net::{
    CachedResolver, HappyEyeballsConfig, PoolConfig, PoolStats, Resolver, Scheme, SystemResolver,
    TlsConfig,
};
use connectx::{Client, HttpUrl, Method, Request, Response};
use hive::telemetry::MetricsSnapshot;
use hive::transport::SocketOptions;

use crate::state::AppState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UrlReport {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub path: String,
    pub host_header: String,
    pub normalized: String,
    pub default_port: u16,
    pub joined: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveWindowReport {
    pub initial_window: usize,
    pub min_window: usize,
    pub max_window: usize,
    pub additive_increase: usize,
    pub backoff_factor: f64,
    pub error_backoff_factor: f64,
    pub delay_backoff_factor: f64,
    pub target_queue_ratio: f64,
    pub rtt_window_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoolConfigReport {
    pub connect: SocketOptions,
    pub connect_timeout_ms: u64,
    pub happy_eyeballs_delay_ms: u64,
    pub max_idle_per_host: usize,
    pub max_idle_total: usize,
    pub idle_timeout_ms: u64,
    pub max_lifetime_ms: Option<u64>,
    pub tls_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClientConfigReport {
    pub request_timeout_ms: u64,
    pub user_agent: String,
    pub enable_compression: bool,
    pub coalesce: bool,
    pub max_redirects: usize,
    pub cache_capacity: usize,
    pub default_cache_ttl_ms: Option<u64>,
    pub max_body_bytes: Option<usize>,
    pub adaptive_window: Option<AdaptiveWindowReport>,
    pub pool: PoolConfigReport,
    pub limiter_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheReport {
    pub before: usize,
    pub after: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreconnectReport {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub requested: usize,
    pub established: usize,
    pub idle: usize,
    pub stats: PoolStats,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolverReport {
    pub host: String,
    pub port: u16,
    pub system_addrs: Vec<String>,
    pub cached_addrs: Vec<String>,
    pub hit_same: bool,
    pub cache_len: usize,
    pub ttl_ms: u64,
    pub after_invalidate_len: usize,
    pub after_clear_len: usize,
    pub empty_after_clear: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialReport {
    pub host: String,
    pub port: u16,
    pub prefer_ipv6: bool,
    pub resolved: Vec<String>,
    pub interleaved: Vec<String>,
    pub peer: String,
    pub peer_addr: Option<String>,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TlsReport {
    pub alpn: Vec<String>,
    pub http11_alpn: bool,
    pub tls_enabled: bool,
}

fn ms_u64(duration: Duration) -> u64 {
    duration.as_millis() as u64
}

fn strings(addrs: &[std::net::SocketAddr]) -> Vec<String> {
    addrs.iter().map(ToString::to_string).collect()
}

fn map_adaptive_window(cfg: &AdaptiveWindowConfig) -> AdaptiveWindowReport {
    AdaptiveWindowReport {
        initial_window: cfg.initial_window,
        min_window: cfg.min_window,
        max_window: cfg.max_window,
        additive_increase: cfg.additive_increase,
        backoff_factor: cfg.backoff_factor,
        error_backoff_factor: cfg.error_backoff_factor,
        delay_backoff_factor: cfg.delay_backoff_factor,
        target_queue_ratio: cfg.target_queue_ratio,
        rtt_window_ms: ms_u64(cfg.rtt_window),
    }
}

fn map_pool_config(cfg: &PoolConfig) -> PoolConfigReport {
    PoolConfigReport {
        connect: cfg.connect.clone(),
        connect_timeout_ms: ms_u64(cfg.connect_timeout),
        happy_eyeballs_delay_ms: ms_u64(cfg.happy_eyeballs_delay),
        max_idle_per_host: cfg.max_idle_per_host,
        max_idle_total: cfg.max_idle_total,
        idle_timeout_ms: ms_u64(cfg.idle_timeout),
        max_lifetime_ms: cfg.max_lifetime.map(ms_u64),
        tls_enabled: cfg.tls.is_some(),
    }
}

fn parse_scheme(scheme: &str) -> Result<Scheme, String> {
    match scheme.trim().to_ascii_lowercase().as_str() {
        "http" => Ok(Scheme::Http),
        "https" => Ok(Scheme::Https),
        other => Err(format!("不支持的协议 `{other}`（可选 http / https）")),
    }
}

fn normalize_host(host: &str) -> Option<String> {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty()
        || host.contains(|character: char| {
            matches!(character, '/' | '\\' | '@' | '?' | '#') || character.is_whitespace()
        })
    {
        return None;
    }
    Some(host)
}

pub(crate) fn host_from_url(url: &str) -> Option<String> {
    HttpUrl::parse(url).ok().map(|parsed| parsed.host)
}

pub(crate) fn host_from_target(target: &str) -> Option<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('[') {
        let end = rest.find(']')?;
        let host = &rest[..end];
        let remainder = &rest[end + 1..];
        if !remainder.is_empty() && !remainder.starts_with(':') {
            return None;
        }
        return normalize_host(host);
    }
    if trimmed.contains("://") {
        return host_from_url(trimmed);
    }
    if trimmed.matches(':').count() == 1 {
        let (host, port) = trimmed.split_once(':')?;
        if port.parse::<u16>().is_err() {
            return None;
        }
        return normalize_host(host);
    }
    normalize_host(trimmed)
}

pub(crate) fn enforce_domain(
    state: &AppState,
    host: &str,
    source: &str,
    url: Option<&str>,
) -> Result<(), String> {
    state
        .endpoint()
        .check_domain_access(host, source, url)
        .map_err(|blocked| blocked.message)
}

pub fn parse_url_impl(url: &str, join: Option<&str>) -> Result<UrlReport, String> {
    let parsed = HttpUrl::parse(url).map_err(|e| e.to_string())?;
    let joined = match join {
        Some(location) => Some(parsed.join(location).map_err(|e| e.to_string())?.to_url()),
        None => None,
    };
    Ok(UrlReport {
        scheme: parsed.scheme.as_str().to_string(),
        host: parsed.host.clone(),
        port: parsed.port,
        path: parsed.path.clone(),
        host_header: parsed.host_header(),
        normalized: parsed.to_url(),
        default_port: parsed.scheme.default_port(),
        joined,
    })
}

pub fn http_get_impl(client: &Client, url: &str, headers: &[Header]) -> Result<Response, String> {
    let parsed = HttpUrl::parse(url).map_err(|e| e.to_string())?;
    if headers.is_empty() {
        return client.get(&parsed.to_url()).map_err(|e| e.to_string());
    }
    let mut request = Request::get(parsed.to_url());
    for header in headers {
        request = request.header(header.name.clone(), header.value.clone());
    }
    client.send(request).map_err(|e| e.to_string())
}

pub fn http_post_impl(
    client: &Client,
    url: &str,
    body: &str,
    content_type: Option<&str>,
    headers: &[Header],
) -> Result<Response, String> {
    let parsed = HttpUrl::parse(url).map_err(|e| e.to_string())?;
    if content_type.is_none() && headers.is_empty() {
        return client
            .post(&parsed.to_url(), body.as_bytes().to_vec())
            .map_err(|e| e.to_string());
    }
    let mut request = Request::post(parsed.to_url(), body.as_bytes().to_vec());
    if let Some(content_type) = content_type {
        request = request.header("Content-Type", content_type);
    }
    for header in headers {
        request = request.header(header.name.clone(), header.value.clone());
    }
    client.send(request).map_err(|e| e.to_string())
}

pub fn http_head_impl(client: &Client, url: &str) -> Result<Response, String> {
    let parsed = HttpUrl::parse(url).map_err(|e| e.to_string())?;
    client.head(&parsed.to_url()).map_err(|e| e.to_string())
}

pub fn http_request_impl(
    client: &Client,
    method: &str,
    url: &str,
    headers: &[Header],
    body: Option<&str>,
    timeout_ms: Option<u64>,
) -> Result<Response, String> {
    let method = Method::parse(method).ok_or_else(|| format!("不支持的 HTTP 方法: {method}"))?;
    let parsed = HttpUrl::parse(url).map_err(|e| e.to_string())?;
    let mut request = Request::new(method, parsed.to_url());
    if let Some(body) = body {
        request = request.body(body.as_bytes().to_vec());
    }
    for header in headers {
        request = request.header(header.name.clone(), header.value.clone());
    }
    if let Some(ms) = timeout_ms {
        if ms == 0 {
            return Err("timeout_ms 必须大于 0".into());
        }
        request = request.timeout(Duration::from_millis(ms));
    }
    client.send(request).map_err(|e| e.to_string())
}

pub fn client_config_impl(client: &Client) -> ClientConfigReport {
    let cfg = client.config();
    ClientConfigReport {
        request_timeout_ms: ms_u64(cfg.request_timeout),
        user_agent: cfg.user_agent.clone(),
        enable_compression: cfg.enable_compression,
        coalesce: cfg.coalesce,
        max_redirects: cfg.max_redirects,
        cache_capacity: cfg.cache_capacity,
        default_cache_ttl_ms: cfg.default_cache_ttl.map(ms_u64),
        max_body_bytes: cfg.max_body_bytes,
        adaptive_window: cfg.adaptive_window.as_ref().map(map_adaptive_window),
        pool: map_pool_config(client.pool().config()),
        limiter_enabled: client.limiter().is_some(),
    }
}

pub fn pool_stats_impl(client: &Client) -> PoolStats {
    client.pool().stats()
}

pub fn clear_cache_impl(client: &Client) -> CacheReport {
    let before = client.cache_len();
    client.clear_cache();
    let after = client.cache_len();
    CacheReport { before, after }
}

pub fn adaptive_window_stats_impl(client: &Client) -> Option<WindowStats> {
    client.window_stats()
}

pub fn metrics_snapshot_impl(client: &Client) -> MetricsSnapshot {
    client.metrics_snapshot()
}

pub fn preconnect_impl(
    client: &Client,
    host: &str,
    port: u16,
    count: usize,
    scheme: &str,
) -> Result<PreconnectReport, String> {
    let scheme = parse_scheme(scheme)?;
    let established = client
        .pool()
        .preconnect(scheme, host, port, count)
        .map_err(|e| format!("预连接失败: {e}"))?;
    let stats = client.pool().stats();
    Ok(PreconnectReport {
        scheme: scheme.as_str().to_string(),
        host: host.to_string(),
        port,
        requested: count,
        established,
        idle: stats.idle,
        stats,
    })
}

pub fn resolve_host_impl(
    host: &str,
    port: u16,
    cache_ttl_ms: u64,
) -> Result<ResolverReport, String> {
    let resolver = SystemResolver;
    let system = resolver
        .resolve(host, port)
        .map_err(|e| format!("系统解析失败: {e}"))?;
    let cached = CachedResolver::new(SystemResolver, Duration::from_millis(cache_ttl_ms), 16);
    let first = cached
        .resolve(host, port)
        .map_err(|e| format!("缓存解析失败: {e}"))?;
    let second = cached
        .resolve(host, port)
        .map_err(|e| format!("缓存解析失败: {e}"))?;
    let cache_len = cached.len();
    let ttl_ms = ms_u64(cached.ttl());
    cached.invalidate(host, port);
    let after_invalidate_len = cached.len();
    let _ = cached
        .resolve(host, port)
        .map_err(|e| format!("缓存解析失败: {e}"))?;
    cached.clear();
    let after_clear_len = cached.len();
    Ok(ResolverReport {
        host: host.to_string(),
        port,
        system_addrs: strings(&system),
        cached_addrs: strings(&first),
        hit_same: first == second,
        cache_len,
        ttl_ms,
        after_invalidate_len,
        after_clear_len,
        empty_after_clear: cached.is_empty(),
    })
}

pub fn dialer_demo_impl(host: &str, port: u16, prefer_ipv6: bool) -> Result<DialReport, String> {
    let resolver = SystemResolver;
    let addrs = resolver
        .resolve(host, port)
        .map_err(|e| format!("系统解析失败: {e}"))?;
    let interleaved = connectx::interleave_addresses(&addrs, prefer_ipv6);
    let config = HappyEyeballsConfig {
        connect_timeout: Duration::from_secs(2),
        attempt_delay: Duration::from_millis(20),
        prefer_ipv6,
        socket_options: SocketOptions::low_latency(),
    };
    let (stream, peer) =
        connectx::connect(host, port, &resolver, &config).map_err(|e| format!("建连失败: {e}"))?;
    let peer_addr = stream.peer_addr().ok();
    Ok(DialReport {
        host: host.to_string(),
        port,
        prefer_ipv6,
        resolved: strings(&addrs),
        interleaved: strings(&interleaved),
        peer: peer.to_string(),
        peer_addr: peer_addr.map(|a| a.to_string()),
        connected: true,
    })
}

pub fn tls_info_impl() -> TlsReport {
    let tls = TlsConfig::new();
    let inner = tls.inner();
    let alpn: Vec<String> = inner
        .alpn_protocols
        .iter()
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect();
    let http11_alpn = alpn.iter().any(|p| p == "http/1.1");
    TlsReport {
        alpn,
        http11_alpn,
        tls_enabled: true,
    }
}

#[tauri::command]
pub fn parse_url(url: String, join: Option<String>) -> Result<UrlReport, String> {
    parse_url_impl(&url, join.as_deref())
}

fn estimate_request_bytes(method: &str, url: &str, headers: &[Header], body_len: usize) -> u64 {
    let header_bytes: usize = headers
        .iter()
        .map(|header| header.name.len() + header.value.len() + 4)
        .sum();
    (method.len() + url.len() + header_bytes + body_len + 12) as u64
}

#[tauri::command]
pub fn http_get(
    state: State<'_, AppState>,
    url: String,
    headers: Option<Vec<Header>>,
) -> Result<Response, String> {
    if let Some(host) = host_from_url(&url) {
        enforce_domain(&state, &host, "http", Some(&url))?;
    }
    let started = Instant::now();
    let headers = headers.unwrap_or_default();
    let result = http_get_impl(state.client(), &url, &headers);
    let bytes_sent = estimate_request_bytes("GET", &url, &headers, 0);
    state
        .activity()
        .record_request("GET", &url, bytes_sent, started.elapsed(), &result);
    result
}

#[tauri::command]
pub fn http_post(
    state: State<'_, AppState>,
    url: String,
    body: String,
    content_type: Option<String>,
    headers: Option<Vec<Header>>,
) -> Result<Response, String> {
    if let Some(host) = host_from_url(&url) {
        enforce_domain(&state, &host, "http", Some(&url))?;
    }
    let started = Instant::now();
    let headers = headers.unwrap_or_default();
    let result = http_post_impl(
        state.client(),
        &url,
        &body,
        content_type.as_deref(),
        &headers,
    );
    let bytes_sent = estimate_request_bytes("POST", &url, &headers, body.len());
    state
        .activity()
        .record_request("POST", &url, bytes_sent, started.elapsed(), &result);
    result
}

#[tauri::command]
pub fn http_head(state: State<'_, AppState>, url: String) -> Result<Response, String> {
    if let Some(host) = host_from_url(&url) {
        enforce_domain(&state, &host, "http", Some(&url))?;
    }
    let started = Instant::now();
    let result = http_head_impl(state.client(), &url);
    let bytes_sent = estimate_request_bytes("HEAD", &url, &[], 0);
    state
        .activity()
        .record_request("HEAD", &url, bytes_sent, started.elapsed(), &result);
    result
}

#[tauri::command]
pub fn http_request(
    state: State<'_, AppState>,
    method: String,
    url: String,
    headers: Option<Vec<Header>>,
    body: Option<String>,
    timeout_ms: Option<u64>,
) -> Result<Response, String> {
    if let Some(host) = host_from_url(&url) {
        enforce_domain(&state, &host, "http", Some(&url))?;
    }
    let started = Instant::now();
    let headers = headers.unwrap_or_default();
    let result = http_request_impl(
        state.client(),
        &method,
        &url,
        &headers,
        body.as_deref(),
        timeout_ms,
    );
    let bytes_sent =
        estimate_request_bytes(&method, &url, &headers, body.as_deref().map_or(0, str::len));
    state
        .activity()
        .record_request(&method, &url, bytes_sent, started.elapsed(), &result);
    result
}

#[tauri::command]
pub fn client_config(state: State<'_, AppState>) -> ClientConfigReport {
    client_config_impl(state.client())
}

#[tauri::command]
pub fn pool_stats(state: State<'_, AppState>) -> PoolStats {
    pool_stats_impl(state.client())
}

#[tauri::command]
pub fn clear_cache(state: State<'_, AppState>) -> CacheReport {
    clear_cache_impl(state.client())
}

#[tauri::command]
pub fn adaptive_window_stats(state: State<'_, AppState>) -> Option<WindowStats> {
    adaptive_window_stats_impl(state.client())
}

#[tauri::command]
pub fn metrics_snapshot(state: State<'_, AppState>) -> MetricsSnapshot {
    metrics_snapshot_impl(state.client())
}

#[tauri::command]
pub fn preconnect(
    state: State<'_, AppState>,
    host: String,
    port: u16,
    count: Option<usize>,
    scheme: Option<String>,
) -> Result<PreconnectReport, String> {
    enforce_domain(&state, &host, "preconnect", None)?;
    preconnect_impl(
        state.client(),
        &host,
        port,
        count.unwrap_or(1),
        scheme.as_deref().unwrap_or("http"),
    )
}

#[tauri::command]
pub fn resolve_host(
    state: State<'_, AppState>,
    host: String,
    port: u16,
    cache_ttl_ms: Option<u64>,
) -> Result<ResolverReport, String> {
    enforce_domain(&state, &host, "dns", None)?;
    let started = Instant::now();
    let result = resolve_host_impl(&host, port, cache_ttl_ms.unwrap_or(60_000));
    let dns_result = match &result {
        Ok(report) => Ok(report.system_addrs.clone()),
        Err(error) => Err(error.clone()),
    };
    state
        .activity()
        .record_dns(&host, started.elapsed(), &dns_result);
    result
}

#[tauri::command]
pub fn dialer_demo(
    state: State<'_, AppState>,
    host: String,
    port: u16,
    prefer_ipv6: Option<bool>,
) -> Result<DialReport, String> {
    enforce_domain(&state, &host, "dialer", None)?;
    dialer_demo_impl(&host, port, prefer_ipv6.unwrap_or(true))
}

#[tauri::command]
pub fn tls_info() -> TlsReport {
    tls_info_impl()
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use endpoint::{EndpointConfig, EndpointPolicy, EndpointRuntime};

    use crate::state::AppState;
    use connectx::Client;

    pub(crate) struct TempEndpoint {
        dir: PathBuf,
        runtime: EndpointRuntime,
    }

    impl TempEndpoint {
        pub(crate) fn with_policy(policy: EndpointPolicy) -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "string-bag-network-domain-test-{}-{stamp}-{sequence}",
                std::process::id()
            ));
            let runtime = EndpointRuntime::new(dir.clone());
            runtime
                .update_config(EndpointConfig {
                    enabled: false,
                    policy,
                    ..EndpointConfig::default()
                })
                .expect("save endpoint test policy");
            Self { dir, runtime }
        }

        pub(crate) fn state(&self) -> AppState {
            AppState::with_client_and_endpoint(
                Client::with_config(connectx::ClientConfig::default()),
                self.runtime.clone(),
            )
        }
    }

    impl Drop for TempEndpoint {
        fn drop(&mut self) {
            self.runtime.shutdown();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    pub(crate) fn domain_policy(
        enabled: bool,
        blocked: &[&str],
        allowed: &[&str],
    ) -> EndpointPolicy {
        EndpointPolicy {
            domain_policy_enabled: enabled,
            blocked_domains: blocked.iter().map(|value| (*value).to_string()).collect(),
            allowed_domains: allowed.iter().map(|value| (*value).to_string()).collect(),
            ..EndpointPolicy::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::{TempEndpoint, domain_policy};
    use super::*;
    use endpoint::{EventKind, Severity};
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;

    type Handler = Arc<dyn Fn(&str, &[u8]) -> Vec<u8> + Send + Sync>;

    struct TestServer {
        addr: SocketAddr,
        requests: Arc<AtomicUsize>,
        connections: Arc<AtomicUsize>,
        captured: Arc<Mutex<Vec<String>>>,
    }

    impl TestServer {
        fn start() -> Self {
            let handler: Handler = Arc::new(|head, body| {
                let lower = head.to_ascii_lowercase();
                let mut lines = lower.lines();
                let request_line = lines.next().unwrap_or("");
                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("");
                let path = parts.next().unwrap_or("");
                match (method, path) {
                    ("get", "/hello") => simple_response("200 OK", &[], b"hello"),
                    ("get", "/cached") => simple_response(
                        "200 OK",
                        &[("Cache-Control", "public, max-age=60")],
                        b"cached",
                    ),
                    ("get", "/redirect") => {
                        simple_response("302 Found", &[("Location", "/hello")], b"")
                    }
                    ("get", "/gzip") => {
                        let payload = b"compressed hello ".repeat(20);
                        let compressed = connectx::data::compress(
                            &payload,
                            connectx::data::Compression::Gzip,
                            6,
                        )
                        .unwrap();
                        simple_response("200 OK", &[("Content-Encoding", "gzip")], &compressed)
                    }
                    ("head", "/resource") => {
                        b"HTTP/1.1 200 OK\r\nContent-Length: 1234\r\n\r\n".to_vec()
                    }
                    (_, "/echo") => simple_response("200 OK", &[], body),
                    _ => simple_response("404 Not Found", &[], b"missing"),
                }
            });
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let addr = listener.local_addr().unwrap();
            let requests = Arc::new(AtomicUsize::new(0));
            let connections = Arc::new(AtomicUsize::new(0));
            let captured = Arc::new(Mutex::new(Vec::new()));
            let h = Arc::clone(&handler);
            let r = Arc::clone(&requests);
            let c = Arc::clone(&connections);
            let cap = Arc::clone(&captured);
            thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { break };
                    c.fetch_add(1, Ordering::SeqCst);
                    let h = Arc::clone(&h);
                    let r = Arc::clone(&r);
                    let cap = Arc::clone(&cap);
                    thread::spawn(move || serve_connection(stream, h, r, cap));
                }
            });
            Self {
                addr,
                requests,
                connections,
                captured,
            }
        }

        fn url(&self, path: &str) -> String {
            format!("http://{}{}", self.addr, path)
        }

        fn requests(&self) -> usize {
            self.requests.load(Ordering::SeqCst)
        }

        fn connections(&self) -> usize {
            self.connections.load(Ordering::SeqCst)
        }
    }

    fn serve_connection(
        mut stream: TcpStream,
        handler: Handler,
        requests: Arc<AtomicUsize>,
        captured: Arc<Mutex<Vec<String>>>,
    ) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf: Vec<u8> = Vec::new();
        let mut tmp = [0u8; 4096];
        loop {
            let Some((text_end, body_start)) = find_header_end(&buf) else {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        continue;
                    }
                }
            };
            let head = String::from_utf8_lossy(&buf[..text_end]).to_string();
            let content_length = head
                .lines()
                .find_map(|line| {
                    let (k, v) = line.split_once(':')?;
                    if k.eq_ignore_ascii_case("content-length") {
                        v.trim().parse::<usize>().ok()
                    } else {
                        None
                    }
                })
                .unwrap_or(0);
            let total = body_start + content_length;
            while buf.len() < total {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                }
            }
            let body = buf[body_start..total].to_vec();
            buf.drain(..total);
            requests.fetch_add(1, Ordering::SeqCst);
            captured.lock().unwrap().push(head.clone());
            let response = handler(&head, &body);
            if stream.write_all(&response).is_err() {
                return;
            }
        }
    }

    fn find_header_end(buf: &[u8]) -> Option<(usize, usize)> {
        buf.windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|pos| (pos, pos + 4))
    }

    fn simple_response(status_line: &str, extra_headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
        let mut out = format!(
            "HTTP/1.1 {status_line}\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (k, v) in extra_headers {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
        out.push_str("\r\n");
        let mut bytes = out.into_bytes();
        bytes.extend_from_slice(body);
        bytes
    }

    fn header(name: &str, value: &str) -> Header {
        Header {
            name: name.to_string(),
            value: value.to_string(),
        }
    }

    #[test]
    fn parse_url_normalizes_and_joins() {
        let report = parse_url_impl("HTTP://Example.COM:80/path?x=1#frag", Some("next")).unwrap();
        assert_eq!(report.scheme, "http");
        assert_eq!(report.host, "example.com");
        assert_eq!(report.port, 80);
        assert_eq!(report.path, "/path?x=1");
        assert_eq!(report.host_header, "example.com");
        assert_eq!(report.normalized, "http://example.com/path?x=1");
        assert_eq!(report.default_port, 80);
        assert_eq!(report.joined.as_deref(), Some("http://example.com/next"));
        assert!(serde_json::to_value(&report).is_ok());
        assert!(parse_url_impl("ftp://example.com/", None).is_err());
    }

    #[test]
    fn http_get_post_head_and_request_against_local_server() {
        let server = TestServer::start();
        let state = AppState::new();
        let client = state.client();

        let hello = http_get_impl(client, &server.url("/hello"), &[header("X-Test", "1")]).unwrap();
        assert_eq!(hello.status, 200);
        assert_eq!(hello.body, b"hello");
        assert!(!hello.reused_connection);
        let hello_again = http_get_impl(client, &server.url("/hello"), &[]).unwrap();
        assert!(hello_again.reused_connection);
        assert_eq!(hello_again.body, b"hello");

        let head = http_head_impl(client, &server.url("/resource")).unwrap();
        assert_eq!(head.status, 200);
        assert!(head.body.is_empty());

        let posted = http_post_impl(
            client,
            &server.url("/echo"),
            "payload-data",
            Some("text/plain"),
            &[header("X-Custom", "abc")],
        )
        .unwrap();
        assert_eq!(posted.status, 200);
        assert_eq!(posted.text(), "payload-data");
        assert!(serde_json::to_value(&posted).is_ok());

        let put = http_request_impl(
            client,
            "PUT",
            &server.url("/echo"),
            &[],
            Some("put-body"),
            Some(3000),
        )
        .unwrap();
        assert_eq!(put.status, 200);
        assert_eq!(put.body, b"put-body");

        let redirected =
            http_request_impl(client, "GET", &server.url("/redirect"), &[], None, None).unwrap();
        assert_eq!(redirected.status, 200);
        assert_eq!(redirected.body, b"hello");
        assert_eq!(redirected.final_url, server.url("/hello"));

        let gzip = http_get_impl(client, &server.url("/gzip"), &[]).unwrap();
        assert!(gzip.compressed);
        assert_eq!(gzip.body, b"compressed hello ".repeat(20));

        assert!(http_request_impl(client, "NOPE", &server.url("/hello"), &[], None, None).is_err());
        assert!(
            http_request_impl(client, "GET", &server.url("/hello"), &[], None, Some(0)).is_err()
        );
        assert!(server.requests() >= 6);
        assert!(server.connections() >= 1);
        let captured = server
            .captured
            .lock()
            .unwrap()
            .join("\n")
            .to_ascii_lowercase();
        assert!(captured.contains("x-test: 1"), "{captured}");
        assert!(captured.contains("x-custom: abc"), "{captured}");
        assert!(captured.contains("content-type: text/plain"), "{captured}");
    }

    #[test]
    fn cache_clear_metrics_and_window_stats_work() {
        let server = TestServer::start();
        let state = AppState::new();
        let client = state.client();
        let url = server.url("/cached");
        let first = http_get_impl(client, &url, &[]).unwrap();
        assert!(!first.from_cache);
        let second = http_get_impl(client, &url, &[]).unwrap();
        assert!(second.from_cache);

        let metrics = metrics_snapshot_impl(client);
        assert_eq!(metrics.counters["requests"], 2);
        assert_eq!(metrics.counters["cache_hits"], 1);
        assert!(metrics.histograms.contains_key("request_ms"));
        assert!(serde_json::to_value(&metrics).is_ok());

        let cleared = clear_cache_impl(client);
        assert!(cleared.before >= 1);
        assert_eq!(cleared.after, 0);
        assert_eq!(client.cache_len(), 0);

        let pool = pool_stats_impl(client);
        assert!(pool.created >= 1);
        assert!(pool.misses >= 1);
        assert!(serde_json::to_value(&pool).is_ok());

        let window = adaptive_window_stats_impl(client).expect("默认启用自适应窗口");
        assert!(window.successes >= 1);
        assert_eq!(window.failures, 0);
        assert_eq!(window.in_flight, 0);
        assert!(window.min_rtt_ms.is_some());
        assert!(serde_json::to_value(&window).is_ok());

        let config = client_config_impl(client);
        assert_eq!(config.request_timeout_ms, 30_000);
        assert!(config.enable_compression);
        assert!(config.coalesce);
        assert_eq!(config.max_redirects, 5);
        assert_eq!(config.cache_capacity, 256);
        assert!(config.adaptive_window.is_some());
        assert!(config.limiter_enabled);
        assert!(config.pool.tls_enabled);
        assert!(config.user_agent.starts_with("connectx/"));
        assert!(serde_json::to_value(&config).is_ok());
    }

    #[test]
    fn preconnect_warms_local_pool() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let accept = thread::spawn(move || {
            let mut held = Vec::new();
            for _ in 0..2 {
                if let Ok((stream, _)) = listener.accept() {
                    held.push(stream);
                }
            }
        });
        let state = AppState::new();
        let report = preconnect_impl(state.client(), "127.0.0.1", addr.port(), 2, "http").unwrap();
        accept.join().unwrap();
        assert_eq!(report.scheme, "http");
        assert_eq!(report.requested, 2);
        assert_eq!(report.established, 2);
        assert_eq!(report.idle, 2);
        assert_eq!(report.stats.idle, 2);
        assert!(serde_json::to_value(&report).is_ok());
        assert!(preconnect_impl(state.client(), "127.0.0.1", addr.port(), 1, "ftp").is_err());
    }

    #[test]
    fn resolve_host_uses_system_and_cached_resolver_on_loopback() {
        let report = resolve_host_impl("127.0.0.1", 43210, 60_000).unwrap();
        assert!(report.system_addrs.iter().any(|a| a == "127.0.0.1:43210"));
        assert_eq!(report.cached_addrs, report.system_addrs);
        assert!(report.hit_same);
        assert_eq!(report.cache_len, 1);
        assert_eq!(report.ttl_ms, 60_000);
        assert_eq!(report.after_invalidate_len, 0);
        assert_eq!(report.after_clear_len, 0);
        assert!(report.empty_after_clear);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn dialer_demo_connects_to_local_listener() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let accept = thread::spawn(move || {
            let _ = listener.accept();
        });
        let report = dialer_demo_impl("127.0.0.1", addr.port(), true).unwrap();
        accept.join().unwrap();
        assert!(report.connected);
        assert_eq!(report.peer, addr.to_string());
        assert_eq!(report.peer_addr.as_deref(), Some(addr.to_string().as_str()));
        assert_eq!(report.resolved, vec![addr.to_string()]);
        assert_eq!(report.interleaved, report.resolved);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn tls_info_reports_http11_alpn() {
        let report = tls_info_impl();
        assert!(report.tls_enabled);
        assert!(report.http11_alpn);
        assert!(report.alpn.iter().any(|p| p == "http/1.1"));
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn host_parsing_extracts_hosts_from_urls_and_targets() {
        assert_eq!(
            host_from_url("https://Sub.Blocked.Example:8443/x?y=1").as_deref(),
            Some("sub.blocked.example")
        );
        assert!(host_from_url("ftp://example.com/").is_none());
        assert_eq!(
            host_from_target("https://sub.blocked.example/x").as_deref(),
            Some("sub.blocked.example")
        );
        assert_eq!(
            host_from_target("example.com:443").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            host_from_target("[2001:db8::1]:8080").as_deref(),
            Some("2001:db8::1")
        );
        assert_eq!(
            host_from_target("2001:db8::1").as_deref(),
            Some("2001:db8::1")
        );
        assert_eq!(
            host_from_target("example.com.").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            host_from_target("example.com").as_deref(),
            Some("example.com")
        );
        assert!(host_from_target("   ").is_none());
        assert!(host_from_target("example.com:not-a-port").is_none());
    }

    #[test]
    fn domain_policy_blocks_and_records_network_warning_event() {
        let temp = TempEndpoint::with_policy(domain_policy(true, &["blocked.example"], &[]));
        let state = temp.state();
        let blocked_url = "https://sub.blocked.example/x";
        let host = host_from_url(blocked_url).expect("host from url");
        let error = enforce_domain(&state, &host, "http", Some(blocked_url)).unwrap_err();
        assert!(
            error.contains("blocked.example"),
            "unexpected error: {error}"
        );
        let allowed_host = host_from_url("https://example.com/x").expect("host from url");
        assert!(enforce_domain(&state, &allowed_host, "http", None).is_ok());

        let events = state.endpoint().recent_events();
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.kind, EventKind::Network);
        assert_eq!(event.severity, Some(Severity::Warning));
        assert_eq!(event.details["action"], "blocked");
        assert_eq!(event.details["source"], "http");
        assert_eq!(event.details["host"], "sub.blocked.example");
        assert_eq!(event.details["rule"], "blocked.example");
        assert_eq!(event.details["reason"], "blocked");
        assert_eq!(event.details["url"], blocked_url);
    }

    #[test]
    fn domain_policy_allowlist_blocks_unlisted_hosts() {
        let temp = TempEndpoint::with_policy(domain_policy(true, &[], &["allowed.example"]));
        let state = temp.state();
        assert!(enforce_domain(&state, "allowed.example", "dns", None).is_ok());
        assert!(enforce_domain(&state, "api.allowed.example", "dns", None).is_ok());
        let error = enforce_domain(&state, "other.example", "dns", None).unwrap_err();
        assert!(error.contains("other.example"), "unexpected error: {error}");

        let events = state.endpoint().recent_events();
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.kind, EventKind::Network);
        assert_eq!(event.severity, Some(Severity::Warning));
        assert_eq!(event.details["action"], "blocked");
        assert_eq!(event.details["source"], "dns");
        assert_eq!(event.details["host"], "other.example");
        assert!(event.details["rule"].is_null());
        assert_eq!(event.details["reason"], "not_allowed");
    }

    #[test]
    fn disabled_domain_policy_allows_blocked_rules_without_recording_events() {
        let temp = TempEndpoint::with_policy(domain_policy(false, &["blocked.example"], &[]));
        let state = temp.state();
        assert!(enforce_domain(&state, "sub.blocked.example", "http", None).is_ok());
        assert!(state.endpoint().recent_events().is_empty());
    }
}
