use std::ffi::CStr;
use std::os::raw::{c_char, c_int};

use crate::error::{Error, Result};

unsafe extern "C" {
    fn trochilus_version() -> *const c_char;
    fn trochilus_brynet_version() -> *const c_char;
    fn trochilus_loopback_echo(
        input: *const u8,
        len: usize,
        out: *mut u8,
        out_cap: usize,
        out_len: *mut usize,
    ) -> c_int;
    fn trochilus_xtcp_version() -> *const c_char;
    fn trochilus_xtcp_self_test() -> c_int;
}

fn static_str(ptr: *const c_char) -> &'static str {
    if ptr.is_null() {
        return "";
    }

    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

pub fn version() -> &'static str {
    static_str(unsafe { trochilus_version() })
}

pub fn brynet_version() -> &'static str {
    static_str(unsafe { trochilus_brynet_version() })
}

pub fn xtcp_version() -> &'static str {
    static_str(unsafe { trochilus_xtcp_version() })
}

pub fn xtcp_self_test() -> Result<()> {
    let rc = unsafe { trochilus_xtcp_self_test() };
    if rc == 0 {
        Ok(())
    } else {
        Err(Error::Other(format!(
            "trochilus_xtcp_self_test 失败（错误码 {rc}）"
        )))
    }
}

pub fn loopback_echo(input: &[u8]) -> Result<Vec<u8>> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = vec![0u8; input.len()];
    let mut out_len = 0usize;

    let rc = unsafe {
        trochilus_loopback_echo(
            input.as_ptr(),
            input.len(),
            out.as_mut_ptr(),
            out.len(),
            &mut out_len,
        )
    };
    if rc != 0 {
        return Err(Error::Other(format!(
            "trochilus_loopback_echo 失败（错误码 {rc}）"
        )));
    }
    if out_len > out.len() {
        return Err(Error::Other(format!(
            "trochilus_loopback_echo 返回长度 {out_len} 超过缓冲区 {}",
            out.len()
        )));
    }
    out.truncate(out_len);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_strings_are_available() {
        assert!(!version().is_empty());
        assert!(!brynet_version().is_empty());
    }

    #[test]
    fn cpp_xtcp_stack_self_test_passes() {
        assert!(!xtcp_version().is_empty());
        xtcp_self_test().unwrap();
        xtcp_self_test().unwrap();
    }

    #[test]
    fn cpp_brynet_loopback_echo_roundtrip() {
        let payload = b"hello trochilus from hive";
        let echoed = loopback_echo(payload).unwrap();
        assert_eq!(echoed, payload);

        let echoed = loopback_echo(b"second round").unwrap();
        assert_eq!(echoed, b"second round");
        assert!(loopback_echo(&[]).unwrap().is_empty());
    }
}
