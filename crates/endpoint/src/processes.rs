use serde::Serialize;
use serde_json::{Value, json};
use sysinfo::System;

use crate::storage::truncate_text;

const MAX_PROCESS_ENTRIES: usize = 40;
const MAX_NAME_CHARS: usize = 128;
const MAX_EXE_CHARS: usize = 512;
const MAX_DETAILS_BYTES: usize = 16_000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub exe_path: Option<String>,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

pub(crate) fn collect_process_snapshot() -> Result<(String, Value), String> {
    let system = System::new_all().map_err(|error| format!("refresh processes: {error}"))?;
    let total = system.processes().len();
    let mut entries: Vec<ProcessEntry> = system
        .processes()
        .values()
        .map(|process| ProcessEntry {
            pid: process.pid().as_u32(),
            name: process.name().to_string_lossy().into_owned(),
            exe_path: process
                .exe()
                .map(|path| path.to_string_lossy().into_owned()),
            memory_bytes: process.memory(),
            cpu_percent: finite_or_zero(process.cpu_usage()),
        })
        .collect();
    entries.sort_by(|left, right| {
        right
            .memory_bytes
            .cmp(&left.memory_bytes)
            .then_with(|| left.pid.cmp(&right.pid))
    });
    entries.truncate(MAX_PROCESS_ENTRIES);
    Ok((
        format!("进程快照：{total} 个进程"),
        build_process_details(&entries),
    ))
}

pub(crate) fn build_process_details(entries: &[ProcessEntry]) -> Value {
    let mut kept: Vec<ProcessEntry> = entries
        .iter()
        .take(MAX_PROCESS_ENTRIES)
        .map(|entry| ProcessEntry {
            pid: entry.pid,
            name: truncate_text(&entry.name, MAX_NAME_CHARS),
            exe_path: entry
                .exe_path
                .as_deref()
                .map(|path| truncate_text(path, MAX_EXE_CHARS)),
            memory_bytes: entry.memory_bytes,
            cpu_percent: finite_or_zero(entry.cpu_percent),
        })
        .collect();
    loop {
        let details = json!({ "processes": kept });
        let size = serde_json::to_vec(&details)
            .map(|bytes| bytes.len())
            .unwrap_or(0);
        if size <= MAX_DETAILS_BYTES || kept.is_empty() {
            return details;
        }
        if kept.len() == 1 {
            if let Some(single) = kept.first_mut() {
                if single.exe_path.take().is_some() {
                    continue;
                }
                single.name = truncate_text(&single.name, 32);
            }
            let details = json!({ "processes": kept });
            if serde_json::to_vec(&details)
                .map(|bytes| bytes.len())
                .unwrap_or(0)
                <= MAX_DETAILS_BYTES
            {
                return details;
            }
            return json!({ "processes": [] });
        }
        kept.pop();
    }
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() && value >= 0.0 {
        value
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn details_stay_within_protocol_limits() {
        let entries: Vec<ProcessEntry> = (0..80)
            .map(|index| ProcessEntry {
                pid: index,
                name: "x".repeat(500),
                exe_path: Some("/very/long/path/".repeat(100)),
                memory_bytes: u64::from(u32::MAX - index) * 1024,
                cpu_percent: 1.5,
            })
            .collect();
        let details = build_process_details(&entries);
        let processes = details["processes"].as_array().unwrap();
        assert!(processes.len() <= MAX_PROCESS_ENTRIES);
        let encoded = serde_json::to_vec(&details).unwrap();
        assert!(encoded.len() <= 16_384, "encoded size {}", encoded.len());
    }

    #[test]
    fn collects_current_process_snapshot() {
        let (summary, details) = collect_process_snapshot().unwrap();
        assert!(summary.starts_with("进程快照："));
        assert!(summary.ends_with(" 个进程"));
        let processes = details["processes"].as_array().unwrap();
        assert!(!processes.is_empty());
        let encoded = serde_json::to_vec(&details).unwrap();
        assert!(encoded.len() <= 16_384);
        let first = &processes[0];
        assert!(first.get("pid").is_some());
        assert!(first.get("memoryBytes").is_some());
        assert!(first.get("cpuPercent").is_some());
    }
}
