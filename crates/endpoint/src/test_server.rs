use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use uuid::Uuid;

pub(crate) fn disabled_collectors_policy() -> Value {
    json!({
        "captureEnabled": true,
        "activityEnabled": false,
        "activityIntervalSecs": 10,
        "processTrackingEnabled": false,
        "communicationTrackingEnabled": false,
        "internetTrackingEnabled": true,
        "domainPolicyEnabled": false,
        "blockedDomains": [],
        "allowedDomains": [],
        "screenRecordingEnabled": false,
        "recordingFrameIntervalSecs": 10,
        "dlpEnabled": false,
        "clipboardDlpEnabled": false,
        "blockSensitiveClipboard": false,
        "sensitiveExtensions": ["doc", "pdf"],
        "sensitiveKeywords": [],
        "watchedDirectories": [],
        "remoteAssistanceEnabled": true
    })
}

pub(crate) struct MockState {
    pub(crate) requests: Vec<(String, String)>,
    pub(crate) register_requests: Vec<Value>,
    pub(crate) heartbeat_requests: Vec<Value>,
    pub(crate) control_requests: usize,
    pub(crate) event_batches: Vec<Vec<Value>>,
    pub(crate) events: Vec<Value>,
    pub(crate) screenshots: Vec<Value>,
    pub(crate) command_results: Vec<(String, Value)>,
    pub(crate) register_status: u16,
    pub(crate) register_error_code: String,
    pub(crate) events_status: u16,
    pub(crate) screenshots_status: u16,
    pub(crate) device_id: String,
    pub(crate) device_code: String,
    pub(crate) device_token: String,
    pub(crate) binding: Value,
    pub(crate) control_binding: Option<Value>,
    pub(crate) policy: Value,
    pub(crate) policy_revision: u64,
    pub(crate) commands: Vec<Value>,
}

impl Default for MockState {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            register_requests: Vec::new(),
            heartbeat_requests: Vec::new(),
            control_requests: 0,
            event_batches: Vec::new(),
            events: Vec::new(),
            screenshots: Vec::new(),
            command_results: Vec::new(),
            register_status: 200,
            register_error_code: "INVALID_ENROLLMENT_TOKEN".to_string(),
            events_status: 200,
            screenshots_status: 201,
            device_id: "0190a0b0-0000-7000-8000-000000000001".to_string(),
            device_code: "SB-AB12CD".to_string(),
            device_token: "a".repeat(64),
            binding: json!({"kind": "unbound", "employee": null, "room": null}),
            control_binding: None,
            policy: disabled_collectors_policy(),
            policy_revision: 3,
            commands: Vec::new(),
        }
    }
}

pub(crate) struct MockServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    state: Arc<Mutex<MockState>>,
}

impl MockServer {
    pub(crate) fn start_ephemeral(state: MockState) -> Self {
        let addr: SocketAddr = "127.0.0.1:0".parse().expect("loopback addr");
        Self::start(addr, state).expect("bind mock server")
    }

    pub(crate) fn start(addr: SocketAddr, state: MockState) -> std::io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let shared = Arc::new(Mutex::new(state));
        let thread_shared = Arc::clone(&shared);
        let join = thread::Builder::new()
            .name("endpoint-mock-server".to_string())
            .spawn(move || {
                while !thread_stop.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((stream, _)) => handle_connection(stream, &thread_shared),
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            })?;
        Ok(Self {
            addr,
            stop,
            join: Some(join),
            state: shared,
        })
    }

    pub(crate) fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub(crate) fn state(&self) -> std::sync::MutexGuard<'_, MockState> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub(crate) fn wait_until(timeout: Duration, mut predicate: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if predicate() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

struct MockResponse {
    status: u16,
    body: String,
}

fn json_response(status: u16, value: Value) -> MockResponse {
    MockResponse {
        status,
        body: value.to_string(),
    }
}

fn handle_connection(mut stream: TcpStream, state: &Arc<Mutex<MockState>>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    let response = dispatch(&request, state);
    let reason = match response.status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        503 => "Service Unavailable",
        _ => "OK",
    };
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response.status,
        reason,
        response.body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(response.body.as_bytes());
    let _ = stream.flush();
}

struct MockRequest {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

fn read_request(stream: &mut TcpStream) -> Option<MockRequest> {
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 4096];
    let header_end = loop {
        if let Some(position) = find_bytes(&buffer, b"\r\n\r\n") {
            break position;
        }
        if buffer.len() > 64 * 1024 {
            return None;
        }
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(count) => buffer.extend_from_slice(&chunk[..count]),
            Err(_) => return None,
        }
    };
    let header_text = String::from_utf8_lossy(&buffer[..header_end]);
    let mut lines = header_text.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }
    let content_length = headers
        .get("content-length")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let body_start = header_end + 4;
    while buffer.len() < body_start + content_length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => buffer.extend_from_slice(&chunk[..count]),
            Err(_) => break,
        }
    }
    let body_end = buffer.len().min(body_start + content_length);
    let body = buffer[body_start..body_end].to_vec();
    Some(MockRequest {
        method,
        path,
        headers,
        body,
    })
}

fn dispatch(request: &MockRequest, state: &Arc<Mutex<MockState>>) -> MockResponse {
    let body_json: Option<Value> = serde_json::from_slice(&request.body).ok();
    let mut guard = state.lock().unwrap_or_else(|error| error.into_inner());
    guard
        .requests
        .push((request.method.clone(), request.path.clone()));

    if request.method == "POST" && request.path == "/agent/register" {
        if let Some(body) = body_json.clone() {
            guard.register_requests.push(body);
        }
        if guard.register_status != 200 {
            return json_response(
                guard.register_status,
                json!({"code": guard.register_error_code}),
            );
        }
        return json_response(
            200,
            json!({
                "deviceId": guard.device_id,
                "deviceCode": guard.device_code,
                "deviceNumber": null,
                "deviceToken": guard.device_token,
                "binding": guard.binding,
                "policy": guard.policy,
                "policyRevision": guard.policy_revision,
                "serverTime": "2026-12-30T09:00:00Z"
            }),
        );
    }

    let expected_authorization = format!("Bearer {}", guard.device_token);
    let authorized = request
        .headers
        .get("authorization")
        .is_some_and(|value| value == &expected_authorization);
    if !authorized {
        return json_response(401, json!({"code": "UNAUTHORIZED"}));
    }

    if request.method == "POST" && request.path == "/agent/heartbeat" {
        if let Some(body) = body_json {
            guard.heartbeat_requests.push(body);
        }
        return json_response(
            200,
            json!({"ok": true, "serverTime": "2026-12-30T09:00:00Z"}),
        );
    }
    if request.method == "GET" && request.path == "/agent/control" {
        guard.control_requests += 1;
        let commands = std::mem::take(&mut guard.commands);
        let binding = guard
            .control_binding
            .clone()
            .unwrap_or_else(|| guard.binding.clone());
        return json_response(
            200,
            json!({
                "device": {
                    "id": guard.device_id,
                    "deviceCode": guard.device_code,
                    "deviceNumber": null,
                    "name": null
                },
                "binding": binding,
                "policy": guard.policy,
                "policyRevision": guard.policy_revision,
                "commands": commands
            }),
        );
    }
    if request.method == "POST" && request.path == "/agent/events" {
        if guard.events_status != 200 {
            return json_response(400, json!({"code": "INVALID_AGENT_EVENTS"}));
        }
        let events = body_json
            .as_ref()
            .and_then(|value| value.get("events"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let count = events.len();
        guard.event_batches.push(events.clone());
        guard.events.extend(events);
        return json_response(200, json!({"accepted": count, "duplicates": 0}));
    }
    if request.method == "POST" && request.path == "/agent/screenshots" {
        if guard.screenshots_status != 200 && guard.screenshots_status != 201 {
            return json_response(
                guard.screenshots_status,
                json!({"code": "INVALID_AGENT_SCREENSHOT"}),
            );
        }
        let status = guard.screenshots_status;
        let frame_id = body_json
            .as_ref()
            .and_then(|value| value.get("frameId"))
            .and_then(Value::as_str)
            .unwrap_or("missing")
            .to_string();
        if let Some(body) = body_json {
            guard.screenshots.push(body);
        }
        return json_response(
            status,
            json!({
                "id": Uuid::new_v4().to_string(),
                "frameId": frame_id,
                "capturedAt": "2026-12-30T09:00:00Z"
            }),
        );
    }
    if request.method == "POST"
        && request.path.starts_with("/agent/commands/")
        && request.path.ends_with("/result")
    {
        let command_id = request
            .path
            .trim_start_matches("/agent/commands/")
            .trim_end_matches("/result")
            .to_string();
        guard
            .command_results
            .push((command_id, body_json.unwrap_or_else(|| json!({}))));
        return json_response(200, json!({"ok": true}));
    }
    json_response(404, json!({"code": "NOT_FOUND"}))
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
