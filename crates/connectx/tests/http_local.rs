use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Deserialize;

use connectx::compress::{Compression, compress};
use connectx::{Client, ClientConfig, Error, HttpUrl, Request, Response, Scheme};

type Handler = Arc<dyn Fn(&str, &[u8]) -> Vec<u8> + Send + Sync>;

struct LocalServer {
    addr: SocketAddr,
    connections: Arc<AtomicUsize>,
    requests: Arc<AtomicUsize>,
    captured: Arc<Mutex<Vec<String>>>,
}

impl LocalServer {
    fn start<F>(handler: F) -> Self
    where
        F: Fn(&str, &[u8]) -> Vec<u8> + Send + Sync + 'static,
    {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let connections = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(AtomicUsize::new(0));
        let captured = Arc::new(Mutex::new(Vec::new()));
        let handler: Handler = Arc::new(handler);
        let c = Arc::clone(&connections);
        let r = Arc::clone(&requests);
        let cap = Arc::clone(&captured);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                c.fetch_add(1, Ordering::SeqCst);
                let handler = Arc::clone(&handler);
                let r = Arc::clone(&r);
                let cap = Arc::clone(&cap);
                thread::spawn(move || serve_connection(stream, handler, r, cap));
            }
        });
        Self {
            addr,
            connections,
            requests,
            captured,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    fn connections(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }

    fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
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
        if closes_after(&head, &response) {
            return;
        }
    }
}

fn find_header_end(buf: &[u8]) -> Option<(usize, usize)> {
    buf.windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|pos| (pos, pos + 4))
}

fn closes_after(request_head: &str, response: &[u8]) -> bool {
    let req_lower = request_head.to_ascii_lowercase();
    let req_close = req_lower
        .lines()
        .any(|l| l.starts_with("connection:") && l.contains("close"));
    let resp_head = match find_header_end(response) {
        Some((text_end, _)) => String::from_utf8_lossy(&response[..text_end]).to_ascii_lowercase(),
        None => String::from_utf8_lossy(response).to_ascii_lowercase(),
    };
    let resp_close = resp_head.lines().any(|l| {
        (l.starts_with("connection:") && l.contains("close")) || l.starts_with("x-test-close:")
    });
    req_close || resp_close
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

#[test]
fn url_parse_and_normalize() {
    let url = HttpUrl::parse("http://Example.COM/path?x=1#frag").unwrap();
    assert_eq!(url.scheme, Scheme::Http);
    assert_eq!(url.host, "example.com");
    assert_eq!(url.port, 80);
    assert_eq!(url.path, "/path?x=1");
    assert_eq!(url.to_url(), "http://example.com/path?x=1");
    assert_eq!(url.host_header(), "example.com");

    let url = HttpUrl::parse("https://host.test:8443").unwrap();
    assert_eq!(url.scheme, Scheme::Https);
    assert_eq!(url.port, 8443);
    assert_eq!(url.path, "/");
    assert_eq!(url.host_header(), "host.test:8443");
    assert_eq!(url.to_url(), "https://host.test:8443/");

    let url = HttpUrl::parse("http://[::1]:8080/a?b=c").unwrap();
    assert_eq!(url.host, "::1");
    assert_eq!(url.port, 8080);
    assert_eq!(url.host_header(), "[::1]:8080");
    assert_eq!(url.to_url(), "http://[::1]:8080/a?b=c");

    let url = HttpUrl::parse("http://example.com?q=1").unwrap();
    assert_eq!(url.path, "/?q=1");

    assert!(HttpUrl::parse("example.com/no-scheme").is_err());
    assert!(HttpUrl::parse("ftp://example.com/").is_err());
    assert!(HttpUrl::parse("http:///path").is_err());
    assert!(HttpUrl::parse("http://host:notaport/").is_err());
    assert!(HttpUrl::parse("http://host:0/").is_err());
    assert!(HttpUrl::parse("http://host/path with space").is_err());
    assert!(HttpUrl::parse("http://[::1/").is_err());
}

#[test]
fn url_join_handles_relative_and_absolute_locations() {
    let base = HttpUrl::parse("http://example.com:8080/dir/page?x=1").unwrap();
    assert_eq!(
        base.join("/root").unwrap().to_url(),
        "http://example.com:8080/root"
    );
    assert_eq!(
        base.join("next").unwrap().to_url(),
        "http://example.com:8080/dir/next"
    );
    assert_eq!(
        base.join("./next").unwrap().to_url(),
        "http://example.com:8080/dir/next"
    );
    assert_eq!(
        base.join("?y=2").unwrap().to_url(),
        "http://example.com:8080/dir/page?y=2"
    );
    assert_eq!(
        base.join("https://other.test/z").unwrap().to_url(),
        "https://other.test/z"
    );
    assert_eq!(
        base.join("//cdn.test/a").unwrap().to_url(),
        "http://cdn.test/a"
    );
    assert_eq!(base.join("").unwrap().to_url(), base.to_url());
}

#[test]
fn get_reuses_keep_alive_connection() {
    let server = LocalServer::start(|_head, _body| simple_response("200 OK", &[], b"hello"));
    let client = Client::new();
    let url = server.url("/hello");

    let first = client.get(&url).unwrap();
    assert_eq!(first.status, 200);
    assert_eq!(first.body, b"hello");
    assert!(!first.reused_connection);
    assert!(!first.from_cache);

    let second = client.get(&url).unwrap();
    assert_eq!(second.body, b"hello");
    assert!(second.reused_connection);
    assert_eq!(server.connections(), 1);
    assert_eq!(server.requests(), 2);

    let captured = server.captured.lock().unwrap();
    let first_head = captured[0].to_ascii_lowercase();
    assert!(first_head.starts_with("get /hello http/1.1\r\n"));
    assert!(first_head.contains(&format!("host: {}", server.addr)));
    assert!(first_head.contains("accept-encoding: gzip, deflate"));
    assert!(first_head.contains("connection: keep-alive"));
    assert!(first_head.contains("user-agent: connectx/"));
}

#[test]
fn post_sends_body_content_length_and_custom_headers() {
    let server = LocalServer::start(|_head, body| simple_response("200 OK", &[], body));
    let client = Client::new();
    let response = client
        .send(
            Request::post(server.url("/echo"), b"payload-data".to_vec())
                .header("X-Custom", "abc")
                .header("Content-Type", "application/octet-stream"),
        )
        .unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"payload-data");
    let captured = server.captured.lock().unwrap();
    let head = captured[0].to_ascii_lowercase();
    assert!(head.starts_with("post /echo http/1.1\r\n"));
    assert!(head.contains("content-length: 12"));
    assert!(head.contains("x-custom: abc"));
}

#[test]
fn json_response_can_be_deserialized() {
    #[derive(Deserialize)]
    struct Payload {
        answer: u32,
    }
    let server = LocalServer::start(|_h, _b| {
        simple_response(
            "200 OK",
            &[("Content-Type", "application/json")],
            br#"{"answer":42}"#,
        )
    });
    let client = Client::new();
    let response = client.get(&server.url("/json")).unwrap();
    let payload: Payload = response.json().unwrap();
    assert_eq!(payload.answer, 42);
    assert!(response.is_success());
    assert_eq!(response.text(), r#"{"answer":42}"#);
}

#[test]
fn chunked_response_is_decoded_and_connection_reused() {
    let server = LocalServer::start(|_head, _body| {
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\nX-Trailer: 1\r\n\r\n".to_vec()
    });
    let client = Client::new();
    let first = client.get(&server.url("/chunked")).unwrap();
    assert_eq!(first.body, b"hello world");
    assert!(!first.reused_connection);
    let second = client.get(&server.url("/chunked")).unwrap();
    assert_eq!(second.body, b"hello world");
    assert!(second.reused_connection);
    assert_eq!(server.connections(), 1);
}

#[test]
fn gzip_and_deflate_responses_are_decompressed() {
    let original = b"connectx compression payload ".repeat(100);
    let payload = Arc::new(original.clone());

    let server = LocalServer::start(move |head, _body| {
        if head.starts_with("GET /br") {
            let body = b"raw-brotli-bytes";
            return simple_response("200 OK", &[("Content-Encoding", "br")], body);
        }
        let is_deflate = head.starts_with("GET /deflate");
        let algo = if is_deflate {
            Compression::Deflate
        } else {
            Compression::Gzip
        };
        let compressed = compress(&payload, algo, 6).unwrap();
        let encoding = if is_deflate { "deflate" } else { "gzip" };
        simple_response("200 OK", &[("Content-Encoding", encoding)], &compressed)
    });

    let client = Client::new();
    let gz = client.get(&server.url("/gzip")).unwrap();
    assert!(gz.compressed);
    assert_eq!(gz.body, original);

    let def = client.get(&server.url("/deflate")).unwrap();
    assert!(def.compressed);
    assert_eq!(def.body, original);

    let raw = client.get(&server.url("/br")).unwrap();
    assert!(!raw.compressed);
    assert_eq!(raw.body, b"raw-brotli-bytes");

    let again = client.get(&server.url("/gzip")).unwrap();
    assert!(again.reused_connection);
    assert_eq!(server.connections(), 1);
}

#[test]
fn redirects_are_followed_and_relative_locations_resolved() {
    let server = LocalServer::start(|head, _body| {
        if head.starts_with("GET /dir/start") {
            simple_response("302 Found", &[("Location", "next")], b"")
        } else if head.starts_with("GET /dir/next") {
            simple_response("200 OK", &[], b"landed")
        } else if head.starts_with("POST /submit") {
            simple_response("303 See Other", &[("Location", "/done")], b"")
        } else if head.starts_with("GET /done") {
            simple_response("200 OK", &[], b"done")
        } else {
            simple_response("404 Not Found", &[], b"missing")
        }
    });
    let client = Client::new();
    let response = client.get(&server.url("/dir/start")).unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"landed");
    assert_eq!(response.final_url, server.url("/dir/next"));

    let response = client.post(&server.url("/submit"), b"data").unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"done");
    assert_eq!(response.final_url, server.url("/done"));
}

#[test]
fn too_many_redirects_returns_error() {
    let server = LocalServer::start(|_head, _body| {
        simple_response("302 Found", &[("Location", "/loop")], b"")
    });
    let config = ClientConfig {
        max_redirects: 2,
        ..ClientConfig::default()
    };
    let client = Client::with_config(config);
    let err = client.get(&server.url("/loop")).unwrap_err();
    assert!(matches!(err, Error::TooManyRedirects(_)), "{err:?}");

    assert_eq!(server.requests(), 3);
}

#[test]
fn cache_respects_cache_control_headers() {
    let server = LocalServer::start(|head, _body| {
        if head.starts_with("GET /cached") {
            simple_response(
                "200 OK",
                &[("Cache-Control", "public, max-age=60")],
                b"cached-body",
            )
        } else if head.starts_with("GET /nostore") {
            simple_response("200 OK", &[("Cache-Control", "no-store")], b"secret")
        } else {
            simple_response("200 OK", &[("Cache-Control", "max-age=0")], b"fresh")
        }
    });
    let client = Client::new();

    let cached_url = server.url("/cached");
    let first = client.get(&cached_url).unwrap();
    assert!(!first.from_cache);
    let second = client.get(&cached_url).unwrap();
    assert!(second.from_cache);
    assert_eq!(second.body, b"cached-body");
    assert_eq!(second.elapsed_ms, 0.0);
    assert_eq!(server.requests(), 1);

    let no_store = server.url("/nostore");
    assert!(!client.get(&no_store).unwrap().from_cache);
    assert!(!client.get(&no_store).unwrap().from_cache);
    assert_eq!(server.requests(), 3);

    let zero = server.url("/zero");
    assert!(!client.get(&zero).unwrap().from_cache);
    assert!(!client.get(&zero).unwrap().from_cache);
    assert_eq!(server.requests(), 5);

    let snap = client.metrics_snapshot();
    assert_eq!(snap.counters["cache_hits"], 1);
    assert!(client.cache_len() >= 1);
    client.clear_cache();
    assert_eq!(client.cache_len(), 0);
}

#[test]
fn requests_with_authorization_are_not_cached_or_merged() {
    let server = LocalServer::start(|_h, _b| simple_response("200 OK", &[], b"private"));
    let client = Client::new();
    let url = server.url("/private");
    let req = || Request::get(&url).header("Authorization", "Bearer token");
    assert!(!client.send(req()).unwrap().from_cache);
    assert!(!client.send(req()).unwrap().from_cache);
    assert_eq!(server.requests(), 2);
}

#[test]
fn concurrent_identical_gets_are_coalesced() {
    let server = LocalServer::start(|_head, _body| {
        thread::sleep(Duration::from_millis(250));
        simple_response("200 OK", &[], b"slow-body")
    });
    let client = Arc::new(Client::new());
    let url = server.url("/slow");
    let barrier = Arc::new(std::sync::Barrier::new(8));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let client = Arc::clone(&client);
        let url = url.clone();
        let barrier = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            barrier.wait();
            client.get(&url).unwrap()
        }));
    }
    let responses: Vec<Response> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(server.requests(), 1);
    assert_eq!(server.connections(), 1);
    for resp in &responses {
        assert_eq!(resp.status, 200);
        assert_eq!(resp.body, b"slow-body");
    }
    let non_leaders = responses
        .iter()
        .filter(|r| r.coalesced || r.from_cache)
        .count();
    assert_eq!(non_leaders, 7);
    let leaders = responses
        .iter()
        .filter(|r| !r.coalesced && !r.from_cache)
        .count();
    assert_eq!(leaders, 1);
    let snap = client.metrics_snapshot();
    assert!(snap.counters["coalesced"] >= 1 || snap.counters["cache_hits"] >= 1);
}

#[test]
fn connection_close_response_is_not_reused() {
    let server = LocalServer::start(|_head, _body| {
        simple_response("200 OK", &[("Connection", "close")], b"bye")
    });
    let client = Client::new();
    assert_eq!(client.get(&server.url("/")).unwrap().body, b"bye");
    let second = client.get(&server.url("/")).unwrap();
    assert_eq!(second.body, b"bye");
    assert!(!second.reused_connection);
    assert_eq!(server.connections(), 2);
}

#[test]
fn stale_pooled_connection_is_retried_once() {
    let server = LocalServer::start(|_head, _body| {
        simple_response("200 OK", &[("X-Test-Close", "1")], b"alive")
    });
    let client = Client::new();
    let url = server.url("/once");
    let first = client.get(&url).unwrap();
    assert_eq!(first.body, b"alive");

    thread::sleep(Duration::from_millis(50));
    let second = client.get(&url).unwrap();
    assert_eq!(second.status, 200);
    assert_eq!(second.body, b"alive");

    assert!(!second.reused_connection);
    assert_eq!(server.connections(), 2);
    assert_eq!(server.requests(), 2);
}

#[test]
fn head_request_has_no_body_and_connection_stays_reusable() {
    let server = LocalServer::start(|head, _body| {
        if head.starts_with("HEAD ") {
            b"HTTP/1.1 200 OK\r\nContent-Length: 1234\r\n\r\n".to_vec()
        } else {
            simple_response("200 OK", &[], b"ok")
        }
    });
    let client = Client::new();
    let url = server.url("/resource");
    let head = client.head(&url).unwrap();
    assert_eq!(head.status, 200);
    assert!(head.body.is_empty());
    let get = client.get(&url).unwrap();
    assert_eq!(get.body, b"ok");
    assert!(get.reused_connection);
    assert_eq!(server.connections(), 1);
}

#[test]
fn close_delimited_body_is_read_until_eof() {
    let server = LocalServer::start(|_head, _body| {
        b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nbody-until-eof".to_vec()
    });
    let client = Client::new();
    let response = client.get(&server.url("/")).unwrap();
    assert_eq!(response.body, b"body-until-eof");
    let second = client.get(&server.url("/")).unwrap();
    assert!(!second.reused_connection);
    assert_eq!(server.connections(), 2);
}

#[test]
fn max_body_bytes_is_enforced_for_content_length_and_chunked() {
    let server = LocalServer::start(|head, _body| {
        if head.starts_with("GET /big") {
            simple_response("200 OK", &[], &[b'x'; 100])
        } else {
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n64\r\n".to_vec()
        }
    });
    let config = ClientConfig {
        max_body_bytes: Some(10),
        ..ClientConfig::default()
    };
    let client = Client::with_config(config);
    let err = client.get(&server.url("/big")).unwrap_err();
    assert_eq!(err, Error::ResponseTooLarge(10));
    let err = client.get(&server.url("/chunked")).unwrap_err();
    assert_eq!(err, Error::ResponseTooLarge(10));
}

#[test]
fn invalid_header_injection_is_rejected() {
    let server = LocalServer::start(|_h, _b| simple_response("200 OK", &[], b"ok"));
    let client = Client::new();
    let req = Request::get(server.url("/")).header("X-Bad", "a\r\nInjected: 1");
    let err = client.send(req).unwrap_err();
    assert!(matches!(err, Error::Protocol(_)), "{err:?}");
    assert_eq!(server.requests(), 0);
}

#[test]
fn informational_responses_are_skipped() {
    let server = LocalServer::start(|_head, _body| {
        b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\ndone".to_vec()
    });
    let client = Client::new();
    let response = client.get(&server.url("/")).unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"done");
}

#[test]
fn metrics_snapshot_tracks_requests_and_timings() {
    let server = LocalServer::start(|_head, _b| simple_response("200 OK", &[], b"ok"));
    let client = Client::new();
    client.get(&server.url("/")).unwrap();
    client.get(&server.url("/")).unwrap();
    let snap = client.metrics_snapshot();
    assert_eq!(snap.counters["requests"], 2);
    assert_eq!(snap.counters["responses"], 2);
    assert_eq!(snap.counters["errors"], 0);
    assert_eq!(snap.counters["pool_misses"], 1);
    assert_eq!(snap.counters["pool_hits"], 1);
    assert_eq!(snap.histograms["request_ms"].total, 2);
    assert!(snap.counters["bytes_sent"] > 0);
    assert!(snap.counters["bytes_received"] >= 2);
    assert_eq!(snap.histograms["adaptive_window"].total, 2);
}

#[test]
fn adaptive_concurrency_limits_parallel_requests() {
    let in_flight = Arc::new(AtomicUsize::new(0));
    let max_seen = Arc::new(AtomicUsize::new(0));
    let in_flight_handler = Arc::clone(&in_flight);
    let max_seen_handler = Arc::clone(&max_seen);
    let server = LocalServer::start(move |_head, _body| {
        let now = in_flight_handler.fetch_add(1, Ordering::SeqCst) + 1;
        max_seen_handler.fetch_max(now, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(40));
        in_flight_handler.fetch_sub(1, Ordering::SeqCst);
        simple_response("200 OK", &[("Cache-Control", "no-store")], b"ok")
    });
    let mut config = ClientConfig::default();
    let mut window = connectx::AdaptiveWindowConfig::new(1);
    window.max_window = 1;
    window.min_window = 1;
    config.adaptive_window = Some(window);
    let client = Arc::new(Client::with_config(config));
    assert!(client.window_stats().is_some());
    let barrier = Arc::new(std::sync::Barrier::new(4));
    let mut handles = Vec::new();
    for i in 0..4 {
        let client = Arc::clone(&client);
        let barrier = Arc::clone(&barrier);
        let url = server.url(&format!("/item/{i}"));
        handles.push(thread::spawn(move || {
            barrier.wait();
            client.get(&url).unwrap()
        }));
    }
    for handle in handles {
        assert_eq!(handle.join().unwrap().status, 200);
    }
    assert_eq!(max_seen.load(Ordering::SeqCst), 1, "窗口为 1 时不应并发");
    let stats = client.window_stats().unwrap();
    assert_eq!(stats.window, 1);
    assert!(stats.successes >= 4);
    assert_eq!(stats.failures, 0);
    assert_eq!(stats.in_flight, 0);
}

#[test]
fn adaptive_concurrency_can_be_disabled() {
    let server = LocalServer::start(|_head, _b| simple_response("200 OK", &[], b"ok"));
    let config = ClientConfig {
        adaptive_window: None,
        ..ClientConfig::default()
    };
    let client = Client::with_config(config);
    assert!(client.limiter().is_none());
    assert!(client.window_stats().is_none());
    assert_eq!(client.get(&server.url("/")).unwrap().status, 200);
}
