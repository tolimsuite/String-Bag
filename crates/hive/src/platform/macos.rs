use std::ffi::CString;
use std::io;
use std::mem::size_of;

use super::{TunableBackend, TunableSpec, ValueKind};
use crate::error::{Error, Result};

pub(super) const THROUGHPUT: &[(&str, &str)] = &[
    ("net.inet.tcp.sendspace", "1048576"),
    ("net.inet.tcp.recvspace", "1048576"),
    ("net.inet.tcp.autosndbufmax", "16777216"),
    ("net.inet.tcp.autorcvbufmax", "16777216"),
    ("net.inet.tcp.tso", "1"),
    ("net.inet.tcp.fastopen", "3"),
];

pub(super) const LOW_LATENCY: &[(&str, &str)] = &[
    ("net.inet.tcp.delayed_ack", "0"),
    ("net.inet.tcp.tso", "1"),
    ("net.inet.tcp.keepidle", "600000"),
    ("net.inet.tcp.keepintvl", "30000"),
    ("net.inet.tcp.keepcnt", "5"),
];

pub(super) static SPECS: &[TunableSpec] = &[
    TunableSpec {
        key: "net.inet.tcp.sendspace",
        description: "TCP 默认发送缓冲区大小（字节）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.recvspace",
        description: "TCP 默认接收缓冲区大小（字节）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.autosndbufmax",
        description: "TCP 自动发送缓冲区上限（字节）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.autorcvbufmax",
        description: "TCP 自动接收缓冲区上限（字节）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.tso",
        description: "TCP 分段卸载（TSO），1 为开启",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.fastopen",
        description: "TCP Fast Open 位掩码（1 客户端 / 2 服务端 / 3 两者）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.delayed_ack",
        description: "延迟确认模式（0 关闭延迟确认，3 为系统默认）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.keepidle",
        description: "TCP keepalive 空闲多久后开始探测（毫秒）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.keepintvl",
        description: "TCP keepalive 两次探测的间隔（毫秒）",
        kind: ValueKind::Integer,
        requires_root: true,
    },
    TunableSpec {
        key: "net.inet.tcp.keepcnt",
        description: "TCP keepalive 断开前最大探测次数",
        kind: ValueKind::Integer,
        requires_root: true,
    },
];

fn spec_of(key: &str) -> Option<&'static TunableSpec> {
    SPECS.iter().find(|s| s.key == key)
}

pub(super) struct MacosBackend;

impl TunableBackend for MacosBackend {
    fn platform(&self) -> &'static str {
        "macos"
    }

    fn specs(&self) -> Vec<TunableSpec> {
        SPECS.to_vec()
    }

    fn read(&self, key: &str) -> Result<Option<String>> {
        if spec_of(key).is_none() {
            return Ok(None);
        }
        match sysctl_read_i32(key) {
            Ok(value) => Ok(Some(value.to_string())),
            Err(e) if is_unknown_oid(&e) => Ok(None),
            Err(e) => Err(Error::Io(e)),
        }
    }

    fn write(&self, key: &str, value: &str) -> Result<()> {
        let Some(spec) = spec_of(key) else {
            return Err(Error::Unsupported(format!("未知参数: {key}")));
        };
        if spec.kind != ValueKind::Integer {
            return Err(Error::Unsupported(format!("参数 {key} 不是整数类型")));
        }
        let parsed: i32 = value
            .parse()
            .map_err(|_| Error::InvalidInput(format!("{key} 需要 32 位整数，得到 `{value}`")))?;
        sysctl_write_i32(key, parsed).map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied
                || matches!(e.raw_os_error(), Some(libc::EPERM) | Some(libc::EACCES))
            {
                Error::Permission(format!(
                    "写入 {key} 需要管理员权限（例如使用 sudo 或提权助手）: {e}"
                ))
            } else {
                Error::Platform(format!("写入 {key} 失败: {e}"))
            }
        })
    }
}

fn is_unknown_oid(e: &io::Error) -> bool {
    matches!(
        e.raw_os_error(),
        Some(code)
            if code == libc::ENOENT || code == libc::ENOTSUP || code == libc::EINVAL
    )
}

fn c_name(name: &str) -> io::Result<CString> {
    CString::new(name)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "非法的 sysctl 名称"))
}

fn sysctl_read_i32(name: &str) -> io::Result<i32> {
    let cname = c_name(name)?;
    let mut value: libc::c_int = 0;
    let mut len = size_of::<libc::c_int>() as libc::size_t;

    let rc = unsafe {
        libc::sysctlbyname(
            cname.as_ptr(),
            (&mut value as *mut libc::c_int).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    if len as usize != size_of::<libc::c_int>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("sysctl {name} 返回了 {} 字节，期望 4 字节", len),
        ));
    }
    Ok(value)
}

fn sysctl_write_i32(name: &str, value: i32) -> io::Result<()> {
    let cname = c_name(name)?;
    let mut raw: libc::c_int = value;

    let rc = unsafe {
        libc::sysctlbyname(
            cname.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            (&mut raw as *mut libc::c_int).cast(),
            size_of::<libc::c_int>() as libc::size_t,
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_known_sysctl_value() {
        let value = sysctl_read_i32("net.inet.tcp.sendspace").unwrap();
        assert!(value > 0);
        let backend = MacosBackend;
        let read = backend.read("net.inet.tcp.sendspace").unwrap();
        assert_eq!(read, Some(value.to_string()));
    }

    #[test]
    fn unknown_or_missing_keys_are_skipped() {
        let backend = MacosBackend;
        assert_eq!(backend.read("net.inet.tcp.not_a_real_key").unwrap(), None);

        assert!(matches!(
            backend.read("net.inet.tcp.delayed_ack"),
            Ok(Some(_)) | Ok(None)
        ));
    }

    #[test]
    fn write_rejects_unknown_key_and_bad_value() {
        let backend = MacosBackend;
        let err = backend
            .write("net.inet.tcp.not_a_real_key", "1")
            .unwrap_err();
        assert!(matches!(err, Error::Unsupported(_)));
        let err = backend.write("net.inet.tcp.sendspace", "abc").unwrap_err();
        assert!(matches!(err, Error::InvalidInput(_)));
    }

    #[test]
    fn sysctl_write_to_unknown_key_fails() {
        let err = sysctl_write_i32("net.inet.tcp.not_a_real_key_xyz", 1).unwrap_err();
        assert!(is_unknown_oid(&err), "{err:?}");
    }

    #[test]
    fn profile_values_reference_known_specs() {
        for (key, _) in THROUGHPUT.iter().chain(LOW_LATENCY.iter()) {
            assert!(spec_of(key).is_some(), "未声明的键: {key}");
        }
    }
}
