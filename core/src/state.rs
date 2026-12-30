use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use connectx::{Client, ClientConfig, HttpUrl, Response};
use serde::{Deserialize, Serialize};

use crate::actions::acceleration::AccelerationManager;

const MAX_RECENT_RECORDS: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestRecord {
    pub id: u64,
    pub timestamp_ms: u64,
    pub method: String,
    pub url: String,
    pub host: String,
    pub status: Option<u16>,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub elapsed_ms: f64,
    pub from_cache: bool,
    pub coalesced: bool,
    pub reused_connection: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DnsRecord {
    pub id: u64,
    pub timestamp_ms: u64,
    pub host: String,
    pub addresses: Vec<String>,
    pub elapsed_ms: f64,
    pub ok: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivitySnapshot {
    pub requests_total: u64,
    pub dns_queries_total: u64,
    pub recent_requests: Vec<RequestRecord>,
    pub recent_dns_queries: Vec<DnsRecord>,
}

#[derive(Default)]
struct ActivityInner {
    next_request_id: u64,
    next_dns_id: u64,
    requests_total: u64,
    dns_queries_total: u64,
    recent_requests: VecDeque<RequestRecord>,
    recent_dns_queries: VecDeque<DnsRecord>,
}

#[derive(Default)]
pub struct ActivityLog {
    inner: Mutex<ActivityInner>,
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

impl ActivityLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_request(
        &self,
        method: &str,
        url: &str,
        bytes_sent: u64,
        elapsed: Duration,
        result: &Result<Response, String>,
    ) {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.next_request_id += 1;
        inner.requests_total += 1;
        let id = inner.next_request_id;
        let timestamp_ms = unix_ms();
        let method = method.to_ascii_uppercase();
        let host = HttpUrl::parse(url)
            .map(|parsed| parsed.host)
            .unwrap_or_default();
        let elapsed_ms = elapsed.as_secs_f64() * 1000.0;
        let record = match result {
            Ok(response) => RequestRecord {
                id,
                timestamp_ms,
                method,
                url: url.to_string(),
                host,
                status: Some(response.status),
                bytes_sent,
                bytes_received: response.body.len() as u64,
                elapsed_ms,
                from_cache: response.from_cache,
                coalesced: response.coalesced,
                reused_connection: response.reused_connection,
                error: None,
            },
            Err(error) => RequestRecord {
                id,
                timestamp_ms,
                method,
                url: url.to_string(),
                host,
                status: None,
                bytes_sent,
                bytes_received: 0,
                elapsed_ms,
                from_cache: false,
                coalesced: false,
                reused_connection: false,
                error: Some(error.clone()),
            },
        };
        inner.recent_requests.push_back(record);
        while inner.recent_requests.len() > MAX_RECENT_RECORDS {
            inner.recent_requests.pop_front();
        }
    }

    pub fn record_dns(&self, host: &str, elapsed: Duration, result: &Result<Vec<String>, String>) {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.next_dns_id += 1;
        inner.dns_queries_total += 1;
        let id = inner.next_dns_id;
        let (addresses, ok, error) = match result {
            Ok(addresses) => (addresses.clone(), true, None),
            Err(error) => (Vec::new(), false, Some(error.clone())),
        };
        inner.recent_dns_queries.push_back(DnsRecord {
            id,
            timestamp_ms: unix_ms(),
            host: host.to_string(),
            addresses,
            elapsed_ms: elapsed.as_secs_f64() * 1000.0,
            ok,
            error,
        });
        while inner.recent_dns_queries.len() > MAX_RECENT_RECORDS {
            inner.recent_dns_queries.pop_front();
        }
    }

    pub fn snapshot(&self) -> ActivitySnapshot {
        let inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        ActivitySnapshot {
            requests_total: inner.requests_total,
            dns_queries_total: inner.dns_queries_total,
            recent_requests: inner.recent_requests.iter().cloned().collect(),
            recent_dns_queries: inner.recent_dns_queries.iter().cloned().collect(),
        }
    }
}

pub struct AppState {
    pub client: Client,
    pub activity: ActivityLog,
    pub acceleration: AccelerationManager,
    pub endpoint: endpoint::EndpointRuntime,
    pub started_at: Instant,
}

impl AppState {
    pub fn new() -> Self {
        Self::with_client(Client::with_config(ClientConfig::default()))
    }

    pub fn with_client(client: Client) -> Self {
        Self::with_client_and_endpoint(client, endpoint::EndpointRuntime::open_default())
    }

    pub fn with_client_and_endpoint(client: Client, endpoint: endpoint::EndpointRuntime) -> Self {
        Self {
            client,
            activity: ActivityLog::new(),
            acceleration: AccelerationManager::new(),
            endpoint,
            started_at: Instant::now(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn activity(&self) -> &ActivityLog {
        &self.activity
    }

    pub fn acceleration(&self) -> &AccelerationManager {
        &self.acceleration
    }

    pub fn endpoint(&self) -> &endpoint::EndpointRuntime {
        &self.endpoint
    }

    pub fn uptime(&self) -> Duration {
        self.started_at.elapsed()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(status: u16, body: &[u8], flags: (bool, bool, bool)) -> Response {
        Response {
            status,
            headers: Vec::new(),
            body: body.to_vec(),
            final_url: "http://example.com/".to_string(),
            from_cache: flags.0,
            coalesced: flags.1,
            reused_connection: flags.2,
            compressed: false,
            elapsed_ms: 1.0,
        }
    }

    #[test]
    fn activity_log_records_requests_and_respects_capacity() {
        let log = ActivityLog::new();
        let ok = Ok(response(200, b"hello", (true, false, false)));
        log.record_request(
            "get",
            "http://example.com/a",
            64,
            Duration::from_millis(3),
            &ok,
        );
        let err: Result<Response, String> = Err("boom".to_string());
        log.record_request(
            "POST",
            "https://api.example.com/b",
            128,
            Duration::from_millis(5),
            &err,
        );
        let snapshot = log.snapshot();
        assert_eq!(snapshot.requests_total, 2);
        assert_eq!(snapshot.recent_requests.len(), 2);
        let first = &snapshot.recent_requests[0];
        assert_eq!(first.id, 1);
        assert_eq!(first.method, "GET");
        assert_eq!(first.host, "example.com");
        assert_eq!(first.status, Some(200));
        assert_eq!(first.bytes_received, 5);
        assert_eq!(first.bytes_sent, 64);
        assert!(first.from_cache);
        assert!(!first.coalesced);
        assert!(first.error.is_none());
        let second = &snapshot.recent_requests[1];
        assert_eq!(second.status, None);
        assert_eq!(second.error.as_deref(), Some("boom"));
        assert_eq!(second.host, "api.example.com");
        for _ in 0..(MAX_RECENT_RECORDS * 2) {
            log.record_request(
                "GET",
                "http://example.com/x",
                0,
                Duration::from_millis(1),
                &ok,
            );
        }
        let snapshot = log.snapshot();
        assert_eq!(snapshot.recent_requests.len(), MAX_RECENT_RECORDS);
        assert_eq!(snapshot.requests_total, 2 + (MAX_RECENT_RECORDS as u64) * 2);
        assert!(snapshot.recent_requests[0].id > 1);
    }

    #[test]
    fn activity_log_records_dns_queries() {
        let log = ActivityLog::new();
        log.record_dns(
            "example.com",
            Duration::from_millis(4),
            &Ok(vec!["127.0.0.1:80".to_string()]),
        );
        log.record_dns(
            "missing.example",
            Duration::from_millis(2),
            &Err("解析失败".to_string()),
        );
        let snapshot = log.snapshot();
        assert_eq!(snapshot.dns_queries_total, 2);
        assert_eq!(snapshot.recent_dns_queries.len(), 2);
        assert!(snapshot.recent_dns_queries[0].ok);
        assert_eq!(
            snapshot.recent_dns_queries[0].addresses,
            vec!["127.0.0.1:80"]
        );
        assert!(!snapshot.recent_dns_queries[1].ok);
        assert_eq!(
            snapshot.recent_dns_queries[1].error.as_deref(),
            Some("解析失败")
        );
        assert!(serde_json::to_value(&snapshot).is_ok());
    }
}
