use crate::state::{DnsRecord, RequestRecord};

pub fn network_activity_from_request(record: &RequestRecord) -> endpoint::NetworkActivity {
    endpoint::NetworkActivity {
        occurred_at_ms: record.timestamp_ms,
        kind: endpoint::NetworkActivityKind::Request,
        method: Some(record.method.clone()),
        url: Some(record.url.clone()),
        domain: record.host.clone(),
        status: record.status,
        bytes_sent: record.bytes_sent,
        bytes_received: record.bytes_received,
        elapsed_ms: record.elapsed_ms,
        ok: record.error.is_none() && record.status.is_some_and(|status| status < 400),
        error: record.error.clone(),
    }
}

pub fn network_activity_from_dns(record: &DnsRecord) -> endpoint::NetworkActivity {
    endpoint::NetworkActivity {
        occurred_at_ms: record.timestamp_ms,
        kind: endpoint::NetworkActivityKind::Dns,
        method: None,
        url: None,
        domain: record.host.clone(),
        status: None,
        bytes_sent: 0,
        bytes_received: 0,
        elapsed_ms: record.elapsed_ms,
        ok: record.ok,
        error: record.error.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_activity_conversion_maps_records() {
        let ok_request = RequestRecord {
            id: 1,
            timestamp_ms: 1_700_000_000_000,
            method: "GET".to_string(),
            url: "https://example.com/a".to_string(),
            host: "example.com".to_string(),
            status: Some(200),
            bytes_sent: 64,
            bytes_received: 512,
            elapsed_ms: 12.5,
            from_cache: false,
            coalesced: false,
            reused_connection: true,
            error: None,
        };
        let request = network_activity_from_request(&ok_request);
        assert_eq!(request.occurred_at_ms, 1_700_000_000_000);
        assert!(matches!(request.kind, endpoint::NetworkActivityKind::Request));
        assert_eq!(request.method.as_deref(), Some("GET"));
        assert_eq!(request.url.as_deref(), Some("https://example.com/a"));
        assert_eq!(request.domain, "example.com");
        assert_eq!(request.status, Some(200));
        assert!(request.ok);
        assert!(request.error.is_none());

        let failed_request = RequestRecord { id: 2, status: Some(503), error: Some("服务不可用".to_string()), ..ok_request };
        let request = network_activity_from_request(&failed_request);
        assert!(!request.ok);
        assert_eq!(request.error.as_deref(), Some("服务不可用"));

        let dns = network_activity_from_dns(&DnsRecord {
            id: 1,
            timestamp_ms: 1_700_000_000_100,
            host: "example.com".to_string(),
            addresses: vec!["127.0.0.1:80".to_string()],
            elapsed_ms: 3.0,
            ok: true,
            error: None,
        });
        assert!(matches!(dns.kind, endpoint::NetworkActivityKind::Dns));
        assert_eq!(dns.domain, "example.com");
        assert!(dns.method.is_none());
        assert!(dns.ok);
    }
}
