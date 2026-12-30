#[cfg(any(target_os = "windows", test))]
use std::collections::HashMap;
use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;
use uuid::Uuid;

use crate::clock::now_rfc3339;
use crate::model::{EndpointEvent, EventKind, Severity};
use crate::storage::truncate_text;

const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);
pub(crate) const MAX_NEW_CONNECTIONS_PER_POLL: usize = 100;
const MAX_PROCESS_NAME_CHARS: usize = 256;
const MAX_ADDRESS_CHARS: usize = 128;
const MAX_SUMMARY_CHARS: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ConnectionKey {
    pub(crate) pid: u32,
    pub(crate) process_name: String,
    pub(crate) remote_address: String,
    pub(crate) remote_port: u16,
    pub(crate) protocol: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConnectionEntry {
    pub(crate) pid: u32,
    pub(crate) process_name: String,
    pub(crate) protocol: String,
    pub(crate) local_address: String,
    pub(crate) local_port: u16,
    pub(crate) remote_address: String,
    pub(crate) remote_port: u16,
    pub(crate) state: String,
}

impl ConnectionEntry {
    fn key(&self) -> ConnectionKey {
        ConnectionKey {
            pid: self.pid,
            process_name: self.process_name.clone(),
            remote_address: self.remote_address.clone(),
            remote_port: self.remote_port,
            protocol: self.protocol.clone(),
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct ConnectionTracker {
    active: HashSet<ConnectionKey>,
}

impl ConnectionTracker {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn update(&mut self, current: Vec<ConnectionEntry>) -> Vec<ConnectionEntry> {
        self.update_limited(current, MAX_NEW_CONNECTIONS_PER_POLL)
    }

    pub(crate) fn update_limited(
        &mut self,
        current: Vec<ConnectionEntry>,
        max_per_poll: usize,
    ) -> Vec<ConnectionEntry> {
        let mut current_by_key = BTreeMap::new();
        for entry in current {
            current_by_key.entry(entry.key()).or_insert(entry);
        }
        self.active.retain(|key| current_by_key.contains_key(key));
        let mut emitted = Vec::new();
        for (key, entry) in current_by_key {
            if self.active.contains(&key) {
                continue;
            }
            if emitted.len() >= max_per_poll {
                break;
            }
            self.active.insert(key);
            emitted.push(entry);
        }
        emitted
    }
}

pub(crate) fn connection_event(entry: &ConnectionEntry) -> EndpointEvent {
    let process_name = truncate_text(&entry.process_name, MAX_PROCESS_NAME_CHARS);
    let local_address = truncate_text(&entry.local_address, MAX_ADDRESS_CHARS);
    let remote_address = truncate_text(&entry.remote_address, MAX_ADDRESS_CHARS);
    let summary = truncate_text(
        &format!(
            "软件联网：{process_name} → {remote_address}:{}",
            entry.remote_port
        ),
        MAX_SUMMARY_CHARS,
    );
    EndpointEvent {
        event_id: Uuid::new_v4().to_string(),
        kind: EventKind::Network,
        occurred_at: now_rfc3339(),
        app_name: Some(process_name.clone()),
        window_title: None,
        url: None,
        domain: None,
        pid: Some(entry.pid),
        process_name: Some(process_name),
        file_path: None,
        severity: Some(Severity::Info),
        summary,
        details: json!({
            "source": "system_connection",
            "processName": truncate_text(&entry.process_name, MAX_PROCESS_NAME_CHARS),
            "pid": entry.pid,
            "protocol": entry.protocol,
            "localAddress": local_address,
            "localPort": entry.local_port,
            "remoteAddress": remote_address,
            "remotePort": entry.remote_port,
            "state": entry.state,
        }),
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
struct CommandOutput {
    success: bool,
    code: Option<i32>,
    stdout: String,
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn run_command(program: &str, args: &[&str], timeout: Duration) -> Result<CommandOutput, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("spawn {program}: {error}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| format!("{program}: stdout pipe unavailable"))?;
    let (sender, receiver) = mpsc::channel();
    let program_name = program.to_string();
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout
            .read_to_end(&mut bytes)
            .map_err(|error| format!("read {program_name} stdout: {error}"))
            .map(|_| bytes);
        let _ = sender.send(result);
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    drop(receiver);
                    let _ = reader.join();
                    return Err(format!(
                        "{program} timed out after {}ms",
                        timeout.as_millis()
                    ));
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                drop(receiver);
                let _ = reader.join();
                return Err(format!("wait {program}: {error}"));
            }
        }
    };
    let remaining = deadline.saturating_duration_since(Instant::now());
    let bytes = match receiver.recv_timeout(remaining.max(Duration::from_millis(50))) {
        Ok(Ok(bytes)) => {
            let _ = reader.join();
            bytes
        }
        Ok(Err(error)) => {
            let _ = reader.join();
            return Err(error);
        }
        Err(_) => return Err(format!("read {program} stdout timed out")),
    };
    let stdout = String::from_utf8_lossy(&bytes).into_owned();
    Ok(CommandOutput {
        success: status.success(),
        code: status.code(),
        stdout,
    })
}

#[cfg(any(target_os = "macos", test))]
fn parse_lsof(output: &str) -> Vec<ConnectionEntry> {
    let mut entries = Vec::new();
    let mut pid: Option<u32> = None;
    let mut command: Option<String> = None;
    for raw_line in output.lines() {
        let line = raw_line.trim_end_matches('\r');
        if let Some(value) = line.strip_prefix('p') {
            pid = value.trim().parse::<u32>().ok();
            command = None;
        } else if let Some(value) = line.strip_prefix('c') {
            let value = value.trim();
            command = (!value.is_empty()).then(|| value.to_string());
        } else if let Some(value) = line.strip_prefix('n') {
            let (Some(pid), Some(command)) = (pid, command.as_deref()) else {
                continue;
            };
            let Some((local, remote)) = value.split_once("->") else {
                continue;
            };
            let Some((local_address, local_port)) = split_host_port(local) else {
                continue;
            };
            let Some((remote_address, remote_port)) = split_host_port(remote) else {
                continue;
            };
            entries.push(ConnectionEntry {
                pid,
                process_name: command.to_string(),
                protocol: "tcp".to_string(),
                local_address,
                local_port,
                remote_address,
                remote_port,
                state: "ESTABLISHED".to_string(),
            });
        }
    }
    entries
}

#[cfg(any(target_os = "linux", test))]
fn parse_ss(output: &str) -> Vec<ConnectionEntry> {
    let mut entries = Vec::new();
    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((net_id, rest)) = take_token(line) else {
            continue;
        };
        if !net_id.eq_ignore_ascii_case("tcp") && !net_id.eq_ignore_ascii_case("tcp6") {
            continue;
        }
        let Some((state, rest)) = take_token(rest) else {
            continue;
        };
        if !state.eq_ignore_ascii_case("ESTAB") && !state.eq_ignore_ascii_case("ESTABLISHED") {
            continue;
        }
        let Some((_recv_queue, rest)) = take_token(rest) else {
            continue;
        };
        let Some((_send_queue, rest)) = take_token(rest) else {
            continue;
        };
        let Some((local, rest)) = take_token(rest) else {
            continue;
        };
        let Some((peer, process_info)) = take_token(rest) else {
            continue;
        };
        let Some((local_address, local_port)) = split_host_port(local) else {
            continue;
        };
        let Some((remote_address, remote_port)) = split_host_port(peer) else {
            continue;
        };
        let users = parse_ss_users(process_info);
        if users.is_empty() {
            entries.push(ConnectionEntry {
                pid: 0,
                process_name: "unknown".to_string(),
                protocol: "tcp".to_string(),
                local_address,
                local_port,
                remote_address,
                remote_port,
                state: "ESTABLISHED".to_string(),
            });
            continue;
        }
        for (process_name, pid) in users {
            entries.push(ConnectionEntry {
                pid,
                process_name: process_name.clone(),
                protocol: "tcp".to_string(),
                local_address: local_address.clone(),
                local_port,
                remote_address: remote_address.clone(),
                remote_port,
                state: "ESTABLISHED".to_string(),
            });
        }
    }
    entries
}

#[cfg(any(target_os = "linux", test))]
fn parse_ss_users(text: &str) -> Vec<(String, u32)> {
    let mut results = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("(\"") {
        let after = &rest[start + 2..];
        let mut closing = None;
        let mut escaped = false;
        for (index, character) in after.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if character == '\\' {
                escaped = true;
                continue;
            }
            if character == '"' {
                closing = Some(index);
                break;
            }
        }
        let Some(end) = closing else {
            break;
        };
        let raw_name = &after[..end];
        let tail = &after[end + 1..];
        let next_entry = tail.find("(\"").unwrap_or(tail.len());
        let segment = &tail[..next_entry];
        if let Some(pid_index) = segment.find("pid=") {
            let digits: String = segment[pid_index + 4..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            if let Ok(pid) = digits.parse::<u32>() {
                let name = raw_name.replace("\\\"", "\"").replace("\\\\", "\\");
                let name = if name.trim().is_empty() {
                    "unknown".to_string()
                } else {
                    name
                };
                results.push((name, pid));
            }
        }
        rest = tail;
    }
    results
}

#[cfg(any(target_os = "windows", test))]
fn parse_netstat(output: &str) -> Vec<ConnectionEntry> {
    let mut entries = Vec::new();
    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 5 {
            continue;
        }
        if !tokens[0].eq_ignore_ascii_case("tcp") {
            continue;
        }
        if !tokens[3].eq_ignore_ascii_case("ESTABLISHED") {
            continue;
        }
        let Ok(pid) = tokens[4].parse::<u32>() else {
            continue;
        };
        let Some((local_address, local_port)) = split_host_port(tokens[1]) else {
            continue;
        };
        let Some((remote_address, remote_port)) = split_host_port(tokens[2]) else {
            continue;
        };
        entries.push(ConnectionEntry {
            pid,
            process_name: "unknown".to_string(),
            protocol: "tcp".to_string(),
            local_address,
            local_port,
            remote_address,
            remote_port,
            state: "ESTABLISHED".to_string(),
        });
    }
    entries
}

#[cfg(any(target_os = "windows", test))]
fn apply_process_names(entries: &mut [ConnectionEntry], names: &HashMap<u32, String>) {
    for entry in entries {
        if let Some(name) = names.get(&entry.pid) {
            entry.process_name = name.clone();
        }
    }
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_net_tcp(content: &str, ipv6: bool) -> Vec<ConnectionEntry> {
    let mut entries = Vec::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 10 {
            continue;
        }
        if fields[3] != "01" {
            continue;
        }
        let Some((local_address, local_port)) = parse_proc_endpoint(fields[1], ipv6) else {
            continue;
        };
        let Some((remote_address, remote_port)) = parse_proc_endpoint(fields[2], ipv6) else {
            continue;
        };
        entries.push(ConnectionEntry {
            pid: 0,
            process_name: "unknown".to_string(),
            protocol: "tcp".to_string(),
            local_address,
            local_port,
            remote_address,
            remote_port,
            state: "ESTABLISHED".to_string(),
        });
    }
    entries
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_endpoint(token: &str, ipv6: bool) -> Option<(String, u16)> {
    let (address_hex, port_hex) = token.split_once(':')?;
    let port = u16::from_str_radix(port_hex, 16).ok()?;
    if port == 0 {
        return None;
    }
    let address = if ipv6 {
        if address_hex.len() != 32 {
            return None;
        }
        let mut bytes = [0_u8; 16];
        for index in 0..4 {
            let start = index * 8;
            let word = u32::from_str_radix(&address_hex[start..start + 8], 16).ok()?;
            bytes[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        std::net::Ipv6Addr::from(bytes).to_string()
    } else {
        if address_hex.len() != 8 {
            return None;
        }
        let word = u32::from_str_radix(address_hex, 16).ok()?;
        std::net::Ipv4Addr::from(word.to_le_bytes()).to_string()
    };
    Some((address, port))
}

#[cfg(any(target_os = "linux", test))]
fn take_token(input: &str) -> Option<(&str, &str)> {
    let trimmed = input.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.find(char::is_whitespace) {
        Some(index) => Some((&trimmed[..index], &trimmed[index..])),
        None => Some((trimmed, "")),
    }
}

fn split_host_port(token: &str) -> Option<(String, u16)> {
    let token = token.trim();
    if token.is_empty() {
        return None;
    }
    let (host, port_text) = if let Some(rest) = token.strip_prefix('[') {
        let (host, port) = rest.split_once("]:")?;
        (host, port)
    } else {
        let (host, port) = token.rsplit_once(':')?;
        (host, port)
    };
    if host.is_empty() || host == "*" {
        return None;
    }
    let port = port_text.parse::<u16>().ok()?;
    if port == 0 {
        return None;
    }
    Some((host.to_string(), port))
}

#[cfg(target_os = "macos")]
pub(crate) fn collect_connections() -> Result<Vec<ConnectionEntry>, String> {
    let output = run_command(
        "lsof",
        &["-nP", "-iTCP", "-sTCP:ESTABLISHED", "-F", "pcn"],
        COMMAND_TIMEOUT,
    )?;
    if !output.success && output.code != Some(1) {
        return Err(format!(
            "lsof exited with status {}",
            output
                .code
                .map(|code| code.to_string())
                .unwrap_or_else(|| "signal".to_string())
        ));
    }
    Ok(parse_lsof(&output.stdout))
}

#[cfg(target_os = "linux")]
pub(crate) fn collect_connections() -> Result<Vec<ConnectionEntry>, String> {
    let ss_failure = match run_command("ss", &["-tunpH", "state", "established"], COMMAND_TIMEOUT) {
        Ok(output) if output.success => return Ok(parse_ss(&output.stdout)),
        Ok(output) => format!(
            "ss exited with status {}",
            output
                .code
                .map(|code| code.to_string())
                .unwrap_or_else(|| "signal".to_string())
        ),
        Err(error) => error,
    };
    match collect_proc_net_tcp() {
        Ok(entries) => Ok(entries),
        Err(error) => Err(format!("{ss_failure}; {error}")),
    }
}

#[cfg(target_os = "linux")]
fn collect_proc_net_tcp() -> Result<Vec<ConnectionEntry>, String> {
    let ipv4 = std::fs::read_to_string("/proc/net/tcp");
    let ipv6 = std::fs::read_to_string("/proc/net/tcp6");
    let mut entries = Vec::new();
    let mut readable = false;
    let mut errors = Vec::new();
    match ipv4 {
        Ok(content) => {
            readable = true;
            entries.extend(parse_proc_net_tcp(&content, false));
        }
        Err(error) => errors.push(format!("read /proc/net/tcp: {error}")),
    }
    match ipv6 {
        Ok(content) => {
            readable = true;
            entries.extend(parse_proc_net_tcp(&content, true));
        }
        Err(error) => errors.push(format!("read /proc/net/tcp6: {error}")),
    }
    if !readable {
        return Err(errors.join("; "));
    }
    Ok(entries)
}

#[cfg(target_os = "windows")]
pub(crate) fn collect_connections() -> Result<Vec<ConnectionEntry>, String> {
    let output = run_command("netstat", &["-ano", "-p", "tcp"], COMMAND_TIMEOUT)?;
    if !output.success {
        return Err(format!(
            "netstat exited with status {}",
            output
                .code
                .map(|code| code.to_string())
                .unwrap_or_else(|| "signal".to_string())
        ));
    }
    let mut entries = parse_netstat(&output.stdout);
    let system =
        sysinfo::System::new_all().map_err(|error| format!("refresh processes: {error}"))?;
    let names: HashMap<u32, String> = system
        .processes()
        .values()
        .map(|process| {
            (
                process.pid().as_u32(),
                process.name().to_string_lossy().into_owned(),
            )
        })
        .collect();
    apply_process_names(&mut entries, &names);
    Ok(entries)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub(crate) fn collect_connections() -> Result<Vec<ConnectionEntry>, String> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(pid: u32, name: &str, remote: &str, port: u16) -> ConnectionEntry {
        ConnectionEntry {
            pid,
            process_name: name.to_string(),
            protocol: "tcp".to_string(),
            local_address: "127.0.0.1".to_string(),
            local_port: 50000,
            remote_address: remote.to_string(),
            remote_port: port,
            state: "ESTABLISHED".to_string(),
        }
    }

    #[test]
    fn parses_lsof_established_tcp_connections_with_ipv4_ipv6_and_malformed_lines() {
        let output = "p101\ncGoogle Chrome\nn192.168.1.10:51234->93.184.216.34:443\nn[fe80::1]:55000->[2606:2800:220:1:248:1893:25c8:1946]:443\np202\nccode helper (Renderer)\nn10.0.0.2:40000->10.0.0.1:8080\nf3\np303\nnno-arrow\npbad\ncBroken\nn1.2.3.4:1->5.6.7.8:2\nn1.2.3.4:1->5.6.7.8:notaport\n";
        let entries = parse_lsof(output);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].pid, 101);
        assert_eq!(entries[0].process_name, "Google Chrome");
        assert_eq!(entries[0].local_address, "192.168.1.10");
        assert_eq!(entries[0].local_port, 51234);
        assert_eq!(entries[0].remote_address, "93.184.216.34");
        assert_eq!(entries[0].remote_port, 443);
        assert_eq!(entries[0].protocol, "tcp");
        assert_eq!(entries[0].state, "ESTABLISHED");
        assert_eq!(
            entries[1].remote_address,
            "2606:2800:220:1:248:1893:25c8:1946"
        );
        assert_eq!(entries[1].local_address, "fe80::1");
        assert_eq!(entries[2].pid, 202);
        assert_eq!(entries[2].process_name, "code helper (Renderer)");
        assert_eq!(entries[2].remote_port, 8080);
    }

    #[test]
    fn parses_ss_established_tcp_connections_with_process_names_spaces_and_parens() {
        let output = "tcp ESTAB 0 0 127.0.0.1:8080 127.0.0.1:54321 users:((\"My App (Helper)\",pid=4321,fd=7))\ntcp6 ESTAB 0 0 [::1]:443 [2001:db8::1]:51000 users:((\"nginx worker\",pid=100,fd=3),(\"helper (x)\",pid=101,fd=4))\nudp ESTAB 0 0 127.0.0.1:53 127.0.0.1:50000 users:((\"systemd-resolve\",pid=2,fd=5))\ntcp TIME-WAIT 0 0 127.0.0.1:80 127.0.0.1:50001 users:((\"curl\",pid=3,fd=6))\ntcp ESTAB 0 0 10.0.0.1:22 10.0.0.2:443\ngarbage line\ntcp ESTAB 0 0 127.0.0.1:8080 127.0.0.1:bad users:((\"NoPid\",fd=1))";
        let entries = parse_ss(output);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].pid, 4321);
        assert_eq!(entries[0].process_name, "My App (Helper)");
        assert_eq!(entries[0].remote_address, "127.0.0.1");
        assert_eq!(entries[0].remote_port, 54321);
        assert_eq!(entries[1].pid, 100);
        assert_eq!(entries[1].process_name, "nginx worker");
        assert_eq!(entries[1].local_address, "::1");
        assert_eq!(entries[1].remote_address, "2001:db8::1");
        assert_eq!(entries[2].pid, 101);
        assert_eq!(entries[2].process_name, "helper (x)");
        assert_eq!(entries[2].remote_port, 51000);
        assert_eq!(entries[3].pid, 0);
        assert_eq!(entries[3].process_name, "unknown");
        assert_eq!(entries[3].remote_port, 443);
    }

    #[test]
    fn parses_windows_netstat_established_tcp_and_applies_process_names() {
        let output = "\r\nActive Connections\r\n\r\n  Proto  Local Address          Foreign Address        State           PID\r\n  TCP    127.0.0.1:50000        93.184.216.34:443      ESTABLISHED     1234\r\n  TCP    [::1]:50001            [2001:db8::1]:443      ESTABLISHED     5678\r\n  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       4\r\n  TCP    malformed\r\n  UDP    127.0.0.1:53           *:*                                    100\r\n";
        let mut entries = parse_netstat(output);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].pid, 1234);
        assert_eq!(entries[0].local_address, "127.0.0.1");
        assert_eq!(entries[0].local_port, 50000);
        assert_eq!(entries[0].remote_address, "93.184.216.34");
        assert_eq!(entries[0].remote_port, 443);
        assert_eq!(entries[0].state, "ESTABLISHED");
        assert_eq!(entries[1].pid, 5678);
        assert_eq!(entries[1].local_address, "::1");
        assert_eq!(entries[1].remote_address, "2001:db8::1");
        let names = HashMap::from([
            (1234_u32, "chrome.exe".to_string()),
            (5678_u32, "msedge.exe".to_string()),
        ]);
        apply_process_names(&mut entries, &names);
        assert_eq!(entries[0].process_name, "chrome.exe");
        assert_eq!(entries[1].process_name, "msedge.exe");
        assert_eq!(entries[0].protocol, "tcp");
    }

    #[test]
    fn parses_proc_net_tcp_established_entries_for_ipv4_and_ipv6() {
        let ipv4 = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 0100007F:0050 0101A8C0:01BB 01 00000000:00000000 00:00000000 00000000  1000        0 12345 1 0000000000000000 100 0 0 10 0\n   1: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 12346 1 0000000000000000 100 0 0 10 0\n";
        let entries = parse_proc_net_tcp(ipv4, false);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].local_address, "127.0.0.1");
        assert_eq!(entries[0].local_port, 80);
        assert_eq!(entries[0].remote_address, "192.168.1.1");
        assert_eq!(entries[0].remote_port, 443);
        assert_eq!(entries[0].process_name, "unknown");
        assert_eq!(entries[0].pid, 0);
        let ipv6 = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 00000000000000000000000001000000:0050 00000000000000000000000000000000:0000 01 00000000:00000000 00:00000000 00000000  1000        0 22345 1 0000000000000000 100 0 0 10 0\n";
        let entries = parse_proc_net_tcp(ipv6, true);
        assert_eq!(entries.len(), 0);
        let ipv6_established = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 00000000000000000000000001000000:0050 0000000000000000FFFF00000100007F:01BB 01 00000000:00000000 00:00000000 00000000  1000        0 22345 1 0000000000000000 100 0 0 10 0\n";
        let entries = parse_proc_net_tcp(ipv6_established, true);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].local_address, "::1");
        assert_eq!(entries[0].remote_address, "::ffff:127.0.0.1");
        assert_eq!(entries[0].remote_port, 443);
    }

    #[test]
    fn tracker_emits_only_new_connections_and_reemits_after_removal() {
        let mut tracker = ConnectionTracker::new();
        let first = tracker.update(vec![
            entry(10, "curl", "93.184.216.34", 443),
            entry(11, "ssh", "10.0.0.5", 22),
        ]);
        assert_eq!(first.len(), 2);
        let second = tracker.update(vec![
            entry(10, "curl", "93.184.216.34", 443),
            entry(11, "ssh", "10.0.0.5", 22),
        ]);
        assert!(second.is_empty());
        let gone = tracker.update(vec![entry(11, "ssh", "10.0.0.5", 22)]);
        assert!(gone.is_empty());
        let reappeared = tracker.update(vec![
            entry(11, "ssh", "10.0.0.5", 22),
            entry(10, "curl", "93.184.216.34", 443),
        ]);
        assert_eq!(reappeared.len(), 1);
        assert_eq!(reappeared[0].pid, 10);
        assert_eq!(reappeared[0].remote_address, "93.184.216.34");
        assert_eq!(reappeared[0].remote_port, 443);
    }

    #[test]
    fn tracker_caps_new_connections_per_poll_without_dropping_the_rest() {
        let mut tracker = ConnectionTracker::new();
        let current = || {
            vec![
                entry(1, "a", "10.0.0.1", 443),
                entry(2, "b", "10.0.0.2", 443),
                entry(3, "c", "10.0.0.3", 443),
            ]
        };
        let first = tracker.update_limited(current(), 2);
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].pid, 1);
        assert_eq!(first[1].pid, 2);
        let second = tracker.update_limited(current(), 2);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].pid, 3);
        let third = tracker.update_limited(current(), 2);
        assert!(third.is_empty());
    }

    #[test]
    fn maps_connection_to_network_event_with_process_and_endpoint_details() {
        let mut value = entry(4321, "curl", "93.184.216.34", 443);
        value.local_address = "192.168.1.20".to_string();
        value.local_port = 51234;
        let event = connection_event(&value);
        assert_eq!(event.kind, EventKind::Network);
        assert_eq!(event.severity, Some(Severity::Info));
        assert_eq!(event.app_name.as_deref(), Some("curl"));
        assert_eq!(event.window_title, None);
        assert_eq!(event.url, None);
        assert_eq!(event.domain, None);
        assert_eq!(event.pid, Some(4321));
        assert_eq!(event.process_name.as_deref(), Some("curl"));
        assert_eq!(event.summary, "软件联网：curl → 93.184.216.34:443");
        assert_eq!(event.details["source"], "system_connection");
        assert_eq!(event.details["processName"], "curl");
        assert_eq!(event.details["pid"], 4321);
        assert_eq!(event.details["protocol"], "tcp");
        assert_eq!(event.details["localAddress"], "192.168.1.20");
        assert_eq!(event.details["localPort"], 51234);
        assert_eq!(event.details["remoteAddress"], "93.184.216.34");
        assert_eq!(event.details["remotePort"], 443);
        assert_eq!(event.details["state"], "ESTABLISHED");
        assert_eq!(event.event_id.len(), 36);
    }
}
