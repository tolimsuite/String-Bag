use std::net::UdpSocket;

use connectx::PoolStats;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::alloc;
use crate::state::{AppState, DnsRecord, RequestRecord};

pub use super::acceleration::AccelerationInfo;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub app_bytes: u64,
    pub kernel_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficCounters {
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OverviewSnapshot {
    pub uptime_secs: u64,
    pub hostname: String,
    pub local_ip: Option<String>,
    pub gateway: Option<String>,
    pub platform: String,
    pub platform_supported: bool,
    pub app_version: String,
    pub memory: MemoryInfo,
    pub traffic: Option<TrafficCounters>,
    pub pool: PoolStats,
    pub acceleration: AccelerationInfo,
    pub requests_total: u64,
    pub dns_queries_total: u64,
    pub recent_requests: Vec<RequestRecord>,
    pub recent_dns_queries: Vec<DnsRecord>,
}

pub fn local_ip_impl() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn hostname_impl() -> String {
    let mut buffer = [0u8; 256];
    let code = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
    if code != 0 {
        return "localhost".to_string();
    }
    let end = buffer
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(buffer.len());
    let name = String::from_utf8_lossy(&buffer[..end]).trim().to_string();
    if name.is_empty() {
        "localhost".to_string()
    } else {
        name
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn hostname_impl() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "localhost".to_string())
}

#[cfg(target_os = "macos")]
fn process_total_bytes() -> Option<u64> {
    let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
    let code = unsafe {
        libc::proc_pid_rusage(
            std::process::id() as libc::c_int,
            libc::RUSAGE_INFO_V4,
            (&mut info as *mut libc::rusage_info_v4).cast::<libc::rusage_info_t>(),
        )
    };
    if code != 0 {
        return None;
    }
    let total = info.ri_phys_footprint.max(info.ri_resident_size);
    (total > 0).then_some(total)
}

#[cfg(target_os = "linux")]
fn process_total_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kilobytes: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return (kilobytes > 0).then_some(kilobytes * 1024);
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn process_total_bytes() -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: counters is writable with cb initialized and GetCurrentProcess returns a valid pseudo-handle.
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut counters,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
    };
    if ok == 0 {
        return None;
    }
    let total = counters.WorkingSetSize as u64;
    (total > 0).then_some(total)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn process_total_bytes() -> Option<u64> {
    None
}

pub fn process_memory_impl() -> MemoryInfo {
    let kernel_bytes = alloc::allocated_bytes();
    let total_bytes = process_total_bytes().unwrap_or(kernel_bytes);
    let kernel_bytes = kernel_bytes.min(total_bytes);
    MemoryInfo {
        total_bytes,
        app_bytes: total_bytes - kernel_bytes,
        kernel_bytes,
    }
}

#[cfg(target_os = "macos")]
pub fn system_traffic_impl() -> Option<TrafficCounters> {
    let mut mib = [libc::CTL_NET, libc::PF_ROUTE, 0, 0, libc::NET_RT_IFLIST2, 0];
    let mut len: libc::size_t = 0;
    let code = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            mib.len() as libc::c_uint,
            std::ptr::null_mut(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if code != 0 || len == 0 {
        return None;
    }
    let mut buffer = vec![0u8; len];
    let code = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            mib.len() as libc::c_uint,
            buffer.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if code != 0 {
        return None;
    }
    let total = buffer.len().min(len);
    let header_size = std::mem::size_of::<libc::if_msghdr2>();
    let mut received_bytes = 0u64;
    let mut transmitted_bytes = 0u64;
    let mut offset = 0usize;
    while offset + 4 <= total {
        let message_len = u16::from_ne_bytes([buffer[offset], buffer[offset + 1]]) as usize;
        let message_type = buffer[offset + 3];
        if message_len < 4 || offset + message_len > total {
            break;
        }
        if message_type == libc::RTM_IFINFO2 as u8 && message_len >= header_size {
            let header = unsafe {
                std::ptr::read_unaligned(buffer.as_ptr().add(offset).cast::<libc::if_msghdr2>())
            };
            let flags = header.ifm_flags;
            if flags & libc::IFF_UP != 0 && flags & libc::IFF_LOOPBACK == 0 {
                received_bytes = received_bytes.saturating_add(header.ifm_data.ifi_ibytes);
                transmitted_bytes = transmitted_bytes.saturating_add(header.ifm_data.ifi_obytes);
            }
        }
        offset += message_len;
    }
    Some(TrafficCounters {
        received_bytes,
        transmitted_bytes,
    })
}

#[cfg(target_os = "linux")]
pub fn system_traffic_impl() -> Option<TrafficCounters> {
    let content = std::fs::read_to_string("/proc/net/dev").ok()?;
    let mut received_bytes = 0u64;
    let mut transmitted_bytes = 0u64;
    for line in content.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        if name.trim() == "lo" {
            continue;
        }
        let fields: Vec<&str> = rest.split_whitespace().collect();
        if fields.len() < 9 {
            continue;
        }
        received_bytes = received_bytes.saturating_add(fields[0].parse().ok()?);
        transmitted_bytes = transmitted_bytes.saturating_add(fields[8].parse().ok()?);
    }
    Some(TrafficCounters {
        received_bytes,
        transmitted_bytes,
    })
}

#[cfg(target_os = "windows")]
pub fn system_traffic_impl() -> Option<TrafficCounters> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIfTable2, IF_TYPE_SOFTWARE_LOOPBACK, MIB_IF_TABLE2,
    };

    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: GetIfTable2 writes an allocated table pointer to the out-pointer on success.
    let status = unsafe { GetIfTable2(&mut table) };
    if status != 0 || table.is_null() {
        if !table.is_null() {
            // SAFETY: the table pointer was allocated by GetIfTable2 and is freed exactly once.
            unsafe { FreeMibTable(table.cast::<std::ffi::c_void>()) };
        }
        return None;
    }
    // SAFETY: GetIfTable2 returned a valid table with NumEntries initialized rows.
    let table_ref = unsafe { &*table };
    // SAFETY: the table's flexible array holds NumEntries initialized MIB_IF_ROW2 rows.
    let rows = unsafe {
        std::slice::from_raw_parts(table_ref.Table.as_ptr(), table_ref.NumEntries as usize)
    };
    let mut received_bytes = 0u64;
    let mut transmitted_bytes = 0u64;
    for row in rows {
        if row.Type == IF_TYPE_SOFTWARE_LOOPBACK {
            continue;
        }
        let description = String::from_utf16_lossy(&row.Description).to_ascii_lowercase();
        if description.contains("loopback") {
            continue;
        }
        received_bytes = received_bytes.saturating_add(row.InOctets);
        transmitted_bytes = transmitted_bytes.saturating_add(row.OutOctets);
    }
    // SAFETY: the table pointer was allocated by GetIfTable2 and has not been freed yet.
    unsafe { FreeMibTable(table.cast::<std::ffi::c_void>()) };
    Some(TrafficCounters {
        received_bytes,
        transmitted_bytes,
    })
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub fn system_traffic_impl() -> Option<TrafficCounters> {
    None
}

pub fn overview_snapshot_impl(state: &AppState) -> OverviewSnapshot {
    let activity = state.activity().snapshot();
    OverviewSnapshot {
        uptime_secs: state.uptime().as_secs(),
        hostname: hostname_impl(),
        local_ip: local_ip_impl(),
        gateway: hive::diagnostics::probe::default_gateway(),
        platform: hive::platform::platform_name().to_string(),
        platform_supported: hive::platform::platform_supported(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        memory: process_memory_impl(),
        traffic: system_traffic_impl(),
        pool: state.client().pool().stats(),
        acceleration: state.acceleration().info(),
        requests_total: activity.requests_total,
        dns_queries_total: activity.dns_queries_total,
        recent_requests: activity.recent_requests,
        recent_dns_queries: activity.recent_dns_queries,
    }
}

#[tauri::command]
pub fn overview_snapshot(state: State<'_, AppState>) -> OverviewSnapshot {
    overview_snapshot_impl(state.inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn overview_snapshot_reports_runtime_metrics() {
        let state = AppState::new();
        let snapshot = overview_snapshot_impl(&state);
        assert_eq!(snapshot.platform, hive::platform::platform_name());
        assert_eq!(
            snapshot.platform_supported,
            hive::platform::platform_supported()
        );
        assert_eq!(snapshot.app_version, env!("CARGO_PKG_VERSION"));
        assert!(!snapshot.hostname.is_empty());
        assert_eq!(snapshot.requests_total, 0);
        assert_eq!(snapshot.dns_queries_total, 0);
        assert!(!snapshot.acceleration.active);
        assert_eq!(snapshot.acceleration.uptime_secs, 0);
        assert!(snapshot.recent_requests.is_empty());
        assert!(snapshot.recent_dns_queries.is_empty());
        assert_eq!(
            snapshot.memory.app_bytes + snapshot.memory.kernel_bytes,
            snapshot.memory.total_bytes
        );
        if let Some(ip) = &snapshot.local_ip {
            assert!(ip.parse::<std::net::IpAddr>().is_ok());
        }
        assert!(serde_json::to_value(&snapshot).is_ok());
    }

    #[test]
    fn process_memory_reports_live_usage() {
        let memory = process_memory_impl();
        if cfg!(any(
            target_os = "macos",
            target_os = "linux",
            target_os = "windows"
        )) {
            assert!(memory.total_bytes > 0);
            assert!(memory.kernel_bytes > 0);
        }
        assert_eq!(memory.app_bytes + memory.kernel_bytes, memory.total_bytes);
    }

    #[test]
    fn system_traffic_is_available_on_supported_platforms() {
        let traffic = system_traffic_impl();
        if cfg!(any(
            target_os = "macos",
            target_os = "linux",
            target_os = "windows"
        )) {
            assert!(traffic.is_some());
        }
        if let Some(traffic) = &traffic {
            assert!(serde_json::to_value(traffic).is_ok());
        }
    }

    #[test]
    fn overview_snapshot_includes_recorded_activity() {
        let state = AppState::new();
        state.activity().record_dns(
            "127.0.0.1",
            Duration::from_millis(1),
            &Ok(vec!["127.0.0.1:80".to_string()]),
        );
        let snapshot = overview_snapshot_impl(&state);
        assert_eq!(snapshot.dns_queries_total, 1);
        assert_eq!(snapshot.recent_dns_queries.len(), 1);
        assert_eq!(snapshot.recent_dns_queries[0].host, "127.0.0.1");
    }
}
