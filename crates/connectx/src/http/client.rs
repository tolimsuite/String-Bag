use std::io::{Read, Write};
use std::time::{Duration, Instant};

use hive::telemetry::metrics::{Metrics, MetricsSnapshot};

use crate::algo::adaptive_window::{AdaptiveLimiter, AdaptiveWindowConfig, WindowStats};
use crate::data::cache::TtlCache;
use crate::data::coalesce::Coalescer;
use crate::data::compress::{Compression, decompress};
use crate::error::{Error, Result};
use crate::http::codec::{read_chunked_body, read_head, read_to_end_limited};
use crate::http::message::{Method, Request, Response};
use crate::http::url::HttpUrl;
use crate::net::pool::{ConnectionPool, PoolConfig, PooledConnection};
use crate::net::resolver::Resolver;

#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub pool: PoolConfig,

    pub request_timeout: Duration,

    pub user_agent: String,

    pub enable_compression: bool,

    pub coalesce: bool,

    pub max_redirects: usize,

    pub cache_capacity: usize,

    pub default_cache_ttl: Option<Duration>,

    pub max_body_bytes: Option<usize>,

    pub adaptive_window: Option<AdaptiveWindowConfig>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            pool: PoolConfig::default(),
            request_timeout: Duration::from_secs(30),
            user_agent: format!("connectx/{}", env!("CARGO_PKG_VERSION")),
            enable_compression: true,
            coalesce: true,
            max_redirects: 5,
            cache_capacity: 256,
            default_cache_ttl: None,
            max_body_bytes: None,
            adaptive_window: Some(AdaptiveWindowConfig::default()),
        }
    }
}

pub struct Client {
    config: ClientConfig,
    pool: ConnectionPool,
    coalescer: Coalescer<String, Response>,
    cache: TtlCache<String, Response>,
    metrics: Metrics,
    limiter: Option<AdaptiveLimiter>,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Self {
        Self::with_config(ClientConfig::default())
    }

    pub fn with_config(config: ClientConfig) -> Self {
        let pool = ConnectionPool::new(config.pool.clone());
        Self::from_pool(config, pool)
    }

    pub fn with_resolver(config: ClientConfig, resolver: impl Resolver + 'static) -> Self {
        let pool = ConnectionPool::with_resolver(config.pool.clone(), resolver);
        Self::from_pool(config, pool)
    }

    fn from_pool(config: ClientConfig, pool: ConnectionPool) -> Self {
        let default_ttl = config.default_cache_ttl.unwrap_or(Duration::ZERO);
        let cache = TtlCache::new(config.cache_capacity, default_ttl);
        let metrics = Metrics::new();
        for name in [
            "requests",
            "responses",
            "errors",
            "cache_hits",
            "cache_misses",
            "coalesced",
            "pool_hits",
            "pool_misses",
            "bytes_sent",
            "bytes_received",
        ] {
            metrics.counter(name);
        }
        for name in ["request_ms", "checkout_ms", "adaptive_window"] {
            metrics.histogram(name);
        }

        let limiter = config
            .adaptive_window
            .clone()
            .and_then(|cfg| AdaptiveLimiter::new(cfg).ok());
        Self {
            config,
            pool,
            coalescer: Coalescer::new(),
            cache,
            metrics,
            limiter,
        }
    }

    pub fn limiter(&self) -> Option<&AdaptiveLimiter> {
        self.limiter.as_ref()
    }

    pub fn window_stats(&self) -> Option<WindowStats> {
        self.limiter.as_ref().map(|limiter| limiter.stats())
    }

    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    pub fn pool(&self) -> &ConnectionPool {
        &self.pool
    }

    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }

    pub fn metrics_snapshot(&self) -> MetricsSnapshot {
        self.metrics.snapshot()
    }

    pub fn clear_cache(&self) {
        self.cache.clear();
    }

    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    pub fn get(&self, url: &str) -> Result<Response> {
        self.send(Request::get(url))
    }

    pub fn head(&self, url: &str) -> Result<Response> {
        self.send(Request::head(url))
    }

    pub fn post(&self, url: &str, body: impl Into<Vec<u8>>) -> Result<Response> {
        self.send(Request::post(url, body))
    }

    pub fn send(&self, request: Request) -> Result<Response> {
        self.metrics.counter("requests").inc();
        let result = self.send_inner(request);
        match &result {
            Ok(_) => {
                self.metrics.counter("responses").inc();
            }
            Err(_) => {
                self.metrics.counter("errors").inc();
            }
        }
        result
    }

    fn send_inner(&self, request: Request) -> Result<Response> {
        let parsed = HttpUrl::parse(&request.url)?;
        let cacheable = request.method == Method::Get && !has_private_headers(&request);
        let cache_key = if cacheable {
            Some(format!("GET {}", parsed.to_url()))
        } else {
            None
        };

        if let Some(key) = &cache_key {
            if let Some(mut cached) = self.cache.get(key) {
                self.metrics.counter("cache_hits").inc();
                cached.from_cache = true;
                cached.coalesced = false;
                cached.elapsed_ms = 0.0;
                return Ok(cached);
            }
            self.metrics.counter("cache_misses").inc();
        }

        let normalized = Request {
            url: parsed.to_url(),
            ..request
        };

        if cacheable && self.config.coalesce {
            let key = cache_key.expect("cacheable GET 一定有 cache key");
            let outcome = self
                .coalescer
                .execute(key.clone(), || self.execute_with_redirects(&normalized))?;
            let mut response = outcome.value;
            if outcome.shared {
                response.coalesced = true;
                response.elapsed_ms = 0.0;
                self.metrics.counter("coalesced").inc();
            } else {
                self.maybe_store_cache(&key, &response);
            }
            Ok(response)
        } else {
            self.execute_with_redirects(&normalized)
        }
    }

    fn maybe_store_cache(&self, key: &str, response: &Response) {
        if self.config.cache_capacity == 0 || response.status != 200 {
            return;
        }
        let Some(ttl) = self.cache_ttl(response) else {
            return;
        };
        if ttl.is_zero() {
            return;
        }
        self.cache
            .put_with_ttl(key.to_string(), response.clone(), ttl);
    }

    fn cache_ttl(&self, response: &Response) -> Option<Duration> {
        if let Some(cc) = response.header("cache-control") {
            let lower = cc.to_ascii_lowercase();
            if lower.contains("no-store") || lower.contains("private") || lower.contains("no-cache")
            {
                return None;
            }
            for part in lower.split(',') {
                let part = part.trim();
                if let Some(value) = part.strip_prefix("max-age=") {
                    let secs: u64 = value.trim().trim_matches('"').parse().ok()?;
                    return if secs == 0 {
                        None
                    } else {
                        Some(Duration::from_secs(secs))
                    };
                }
            }
        }
        self.config.default_cache_ttl.filter(|d| !d.is_zero())
    }

    fn execute_with_redirects(&self, request: &Request) -> Result<Response> {
        let mut current = request.clone();
        let mut url = HttpUrl::parse(&current.url)?;
        let mut redirects = 0usize;
        loop {
            let mut response = self.execute_once(&current, &url)?;
            if is_redirect_status(response.status)
                && let Some(location) = response.header("location").map(|s| s.to_string())
            {
                if redirects >= self.config.max_redirects {
                    return Err(Error::TooManyRedirects(format!(
                        "重定向次数超过上限 {}",
                        self.config.max_redirects
                    )));
                }
                let next = url.join(&location)?;
                let switch_to_get = response.status == 303
                    || ((response.status == 301 || response.status == 302)
                        && current.method == Method::Post);
                if switch_to_get {
                    current.method = Method::Get;
                    current.body = None;
                    current.headers.retain(|(k, _)| {
                        !matches!(
                            k.to_ascii_lowercase().as_str(),
                            "content-length" | "content-type" | "transfer-encoding"
                        )
                    });
                }
                current.url = next.to_url();
                url = next;
                redirects += 1;
                continue;
            }
            response.final_url = url.to_url();
            return Ok(response);
        }
    }

    fn execute_once(&self, request: &Request, url: &HttpUrl) -> Result<Response> {
        let Some(limiter) = &self.limiter else {
            return self.execute_once_inner(request, url);
        };
        let permit = limiter.acquire();

        let started = Instant::now();
        let result = self.execute_once_inner(request, url);
        let elapsed = started.elapsed();
        match &result {
            Ok(_) => limiter.record_success(elapsed),
            Err(error) if is_network_failure(error) => {
                let timed_out = match error {
                    Error::Timeout(_) => true,
                    Error::Io { kind, .. } => matches!(
                        *kind,
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ),
                    _ => false,
                };
                limiter.record_failure(timed_out);
            }
            Err(_) => {}
        }
        self.metrics
            .histogram("adaptive_window")
            .record(limiter.window() as f64);
        drop(permit);
        result
    }

    fn execute_once_inner(&self, request: &Request, url: &HttpUrl) -> Result<Response> {
        let timeout = request.timeout.unwrap_or(self.config.request_timeout);
        let retryable = request.method.is_idempotent();
        let mut last_error: Option<Error> = None;

        for attempt in 0..2 {
            let checkout_started = Instant::now();
            let mut pooled = self.pool.checkout(url.scheme, &url.host, url.port)?;
            self.metrics
                .histogram("checkout_ms")
                .record(checkout_started.elapsed().as_secs_f64() * 1000.0);
            let reused = pooled.reused();
            if reused {
                self.metrics.counter("pool_hits").inc();
            } else {
                self.metrics.counter("pool_misses").inc();
            }

            match self.perform(&mut pooled, request, url, timeout) {
                Ok(mut response) => {
                    response.reused_connection = reused;
                    return Ok(response);
                }
                Err(error) => {
                    let should_retry =
                        attempt == 0 && reused && retryable && error.is_stale_connection();
                    last_error = Some(error);
                    if !should_retry {
                        break;
                    }
                }
            }
        }
        Err(last_error.unwrap_or_else(|| Error::Other("请求失败".into())))
    }

    fn perform(
        &self,
        pooled: &mut PooledConnection,
        request: &Request,
        url: &HttpUrl,
        timeout: Duration,
    ) -> Result<Response> {
        pooled.set_read_timeout(Some(timeout))?;
        pooled.set_write_timeout(Some(timeout))?;
        let started = Instant::now();

        let encoded = self.encode_request(request, url)?;
        if let Err(e) = pooled.write_all(&encoded).and_then(|_| pooled.flush()) {
            pooled.mark_broken();
            return Err(Error::from(e));
        }
        self.metrics.counter("bytes_sent").add(encoded.len() as u64);

        let head = match read_head(pooled) {
            Ok(head) => head,
            Err(e) => {
                pooled.mark_broken();
                return Err(e);
            }
        };

        let has_close = header_tokens(&head.headers, "connection")
            .iter()
            .any(|t| t == "close");
        let has_keep_alive = header_tokens(&head.headers, "connection")
            .iter()
            .any(|t| t == "keep-alive");
        let mut keep_alive = if head.version == "HTTP/1.1" {
            !has_close
        } else {
            has_keep_alive && !has_close
        };

        let bodyless = request.method == Method::Head
            || (100..200).contains(&head.status)
            || head.status == 204
            || head.status == 304;

        let mut body = Vec::new();
        let mut received_bytes = 0u64;
        if !bodyless {
            let chunked = head.headers.iter().any(|(k, v)| {
                k == "transfer-encoding" && v.to_ascii_lowercase().contains("chunked")
            });
            if chunked {
                match read_chunked_body(pooled, self.config.max_body_bytes) {
                    Ok(b) => {
                        received_bytes = b.len() as u64;
                        body = b;
                    }
                    Err(e) => {
                        pooled.mark_broken();
                        return Err(e);
                    }
                }
            } else if let Some(cl) = header_value(&head.headers, "content-length") {
                let length: usize = match cl.trim().parse() {
                    Ok(n) => n,
                    Err(_) => {
                        pooled.mark_broken();
                        return Err(Error::Protocol(format!("非法 Content-Length: `{cl}`")));
                    }
                };
                if let Some(limit) = self.config.max_body_bytes
                    && length > limit
                {
                    pooled.mark_broken();
                    return Err(Error::ResponseTooLarge(limit));
                }
                body = vec![0u8; length];
                if let Err(e) = pooled.read_exact(&mut body) {
                    pooled.mark_broken();
                    return Err(Error::from(e));
                }
                received_bytes = length as u64;
            } else {
                keep_alive = false;
                match read_to_end_limited(pooled, self.config.max_body_bytes, &mut body) {
                    Ok(n) => received_bytes = n as u64,
                    Err(e) => {
                        pooled.mark_broken();
                        return Err(e);
                    }
                }
            }
        }

        if pooled.has_buffered() {
            keep_alive = false;
        }
        if !keep_alive {
            pooled.mark_broken();
        }

        let mut compressed = false;
        if !bodyless
            && !body.is_empty()
            && let Some(encoding) = header_value(&head.headers, "content-encoding")
        {
            let encodings: Vec<&str> = encoding
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("identity"))
                .collect();
            if !encodings.is_empty()
                && encodings
                    .iter()
                    .all(|e| Compression::from_content_encoding(e).is_some())
            {
                let mut decoded = body;
                for name in encodings.iter().rev() {
                    let algo =
                        Compression::from_content_encoding(name).expect("上面已校验所有编码可识别");
                    decoded = decompress(&decoded, algo)?;
                }
                body = decoded;
                compressed = true;
            }
        }

        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        self.metrics.histogram("request_ms").record(elapsed_ms);
        self.metrics.counter("bytes_received").add(received_bytes);

        Ok(Response {
            status: head.status,
            headers: head.headers,
            body,
            final_url: url.to_url(),
            from_cache: false,
            coalesced: false,
            reused_connection: pooled.reused(),
            compressed,
            elapsed_ms,
        })
    }

    fn encode_request(&self, request: &Request, url: &HttpUrl) -> Result<Vec<u8>> {
        let has_header = |name: &str| {
            request
                .headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case(name))
        };
        let mut head = String::with_capacity(256);
        head.push_str(request.method.as_str());
        head.push(' ');
        head.push_str(&url.path);
        head.push_str(" HTTP/1.1\r\n");

        if !has_header("host") {
            head.push_str(&format!("Host: {}\r\n", url.host_header()));
        }
        if !has_header("user-agent") {
            head.push_str(&format!("User-Agent: {}\r\n", self.config.user_agent));
        }
        if self.config.enable_compression && !has_header("accept-encoding") {
            head.push_str(&format!(
                "Accept-Encoding: {}\r\n",
                Compression::accept_encoding_value()
            ));
        }
        if !has_header("connection") {
            head.push_str("Connection: keep-alive\r\n");
        }
        let body_present = request.body.is_some() || request.method.has_body_by_default();
        if body_present && !has_header("content-length") && !has_header("transfer-encoding") {
            head.push_str(&format!(
                "Content-Length: {}\r\n",
                request.body.as_ref().map_or(0, Vec::len)
            ));
        }
        for (name, value) in &request.headers {
            if name.is_empty() || name.contains(['\r', '\n', ':']) || value.contains(['\r', '\n']) {
                return Err(Error::Protocol(format!("请求头 `{name}` 非法")));
            }
            head.push_str(name);
            head.push_str(": ");
            head.push_str(value);
            head.push_str("\r\n");
        }
        head.push_str("\r\n");
        let mut bytes = head.into_bytes();
        if let Some(body) = &request.body {
            bytes.extend_from_slice(body);
        }
        Ok(bytes)
    }
}

fn has_private_headers(request: &Request) -> bool {
    request.headers.iter().any(|(name, _)| {
        let lower = name.to_ascii_lowercase();
        lower == "authorization" || lower == "cookie"
    })
}

fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

fn header_value<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn header_tokens(headers: &[(String, String)], name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (k, v) in headers {
        if k == name {
            for token in v.split(',') {
                let token = token.trim().to_ascii_lowercase();
                if !token.is_empty() {
                    out.push(token);
                }
            }
        }
    }
    out
}

fn is_network_failure(error: &Error) -> bool {
    matches!(
        error,
        Error::Io { .. } | Error::Timeout(_) | Error::Pool(_) | Error::Tls(_) | Error::Hive(_)
    )
}
