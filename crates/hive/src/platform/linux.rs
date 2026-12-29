use std::fs;
use std::io;
use std::path::PathBuf;

use super::{TunableBackend, TunableSpec, ValueKind};
use crate::error::{Error, Result};

pub(super) const THROUGHPUT: &[(&str, &str)] = &[
    ("net.ipv4.tcp_rmem", "4096 131072 16777216"),
    ("net.ipv4.tcp_wmem", "4096 65536 16777216"),
    ("net.core.rmem_max", "16777216"),
    ("net.core.wmem_max", "16777216"),
    ("net.ipv4.tcp_congestion_control", "bbr"),
    ("net.ipv4.tcp_mtu_probing", "1"),
    ("net.ipv4.tcp_slow_start_after_idle", "0"),
];

pub(super) const LOW_LATENCY: &[(&str, &str)] = &[
    ("net.ipv4.tcp_fastopen", "3"),
    ("net.ipv4.tcp_mtu_probing", "1"),
    ("net.ipv4.tcp_slow_start_after_idle", "0"),
];

pub(super) static SPECS: &[TunableSpec] = &[
    TunableSpec {
        key: "net.ipv4.tcp_rmem",
        description: "TCP 接收缓冲自动调节范围（最小 默认 最大，字节）",
        kind: ValueKind::IntegerList(3),
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_wmem",
        description: "TCP 发送缓冲自动调节范围（最小 默认 最大，字节）",
        kind: ValueKind::IntegerList(3),
        requires_root: true,
    },
    TunableSpec {
        key: "net.core.rmem_max",
        description: "socket 接收缓冲区上限（字节）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.core.wmem_max",
        description: "socket 发送缓冲区上限（字节）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_congestion_control",
        description: "TCP 拥塞控制算法（需内核支持）",
        kind: ValueKind::Choice,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_fastopen",
        description: "TCP Fast Open 位掩码（1 客户端 / 2 服务端 / 3 两者）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_mtu_probing",
        description: "路径 MTU 探测（0 关闭 / 1 默认启用 / 2 始终探测）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_slow_start_after_idle",
        description: "空闲后是否重新慢启动（0 关闭）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_keepalive_time",
        description: "TCP keepalive 开始探测前的空闲时间（秒）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_keepalive_intvl",
        description: "TCP keepalive 探测间隔（秒）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.ipv4.tcp_keepalive_probes",
        description: "TCP keepalive 断开前最大探测次数",
        kind: ValueKind::Integer,
        requires_root: true,
    },
];

const AVAILABLE_CC_PATH: &str = "/proc/sys/net/ipv4/tcp_available_congestion_control";

fn spec_of(key: &str) -> Option<&'static TunableSpec> {
    SPECS.iter().find(|s| s.key == key)
}

fn proc_path(key: &str) -> PathBuf {
    PathBuf::from("/proc/sys").join(key.replace('.', "/"))
}

pub(super) struct LinuxBackend;

impl TunableBackend for LinuxBackend {
    fn platform(&self) -> &'static str {
        "linux"
    }

    fn specs(&self) -> Vec<TunableSpec> {
        SPECS.to_vec()
    }

    fn read(&self, key: &str) -> Result<Option<String>> {
        if spec_of(key).is_none() {
            return Ok(None);
        }
        match fs::read_to_string(proc_path(key)) {
            Ok(content) => {
                let value = content.split_whitespace().collect::<Vec<_>>().join(" ");
                Ok(Some(value))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Error::Io(e)),
        }
    }

    fn write(&self, key: &str, value: &str) -> Result<()> {
        if spec_of(key).is_none() {
            return Err(Error::Unsupported(format!("未知参数: {key}")));
        }
        if key == "net.ipv4.tcp_congestion_control" {
            let available = fs::read_to_string(AVAILABLE_CC_PATH).unwrap_or_default();
            if !available.split_whitespace().any(|cc| cc == value) {
                return Err(Error::Unsupported(format!(
                    "内核不支持拥塞控制算法 `{value}`（可用: {}）",
                    available.trim()
                )));
            }
        }
        match fs::write(proc_path(key), format!("{value}\n")) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Err(Error::Permission(
                format!("写入 {key} 需要管理员权限（例如使用 sudo 或提权助手）: {e}"),
            )),
            Err(e) => Err(Error::Platform(format!("写入 {key} 失败: {e}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proc_path_maps_dots_to_directories() {
        assert_eq!(
            proc_path("net.ipv4.tcp_rmem"),
            PathBuf::from("/proc/sys/net/ipv4/tcp_rmem")
        );
    }

    #[test]
    fn profile_values_reference_known_specs() {
        for (key, _) in THROUGHPUT.iter().chain(LOW_LATENCY.iter()) {
            assert!(spec_of(key).is_some(), "未声明的键: {key}");
        }
    }

    #[test]
    fn read_unknown_key_returns_none() {
        let backend = LinuxBackend;
        assert_eq!(backend.read("net.ipv4.not_real").unwrap(), None);
    }
}
