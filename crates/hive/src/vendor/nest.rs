use std::ffi::CStr;
use std::os::raw::c_char;

use crate::error::{Error, Result};

pub mod codes {
    pub const OK: i32 = 0;
    pub const ERR_INVALID: i32 = -1;
    pub const ERR_NOMEM: i32 = -2;
    pub const ERR_BUFFER: i32 = -3;
}

#[repr(C)]
pub struct NestKcp {
    _private: [u8; 0],
}

pub(crate) mod ffi {
    use super::NestKcp;
    use std::os::raw::{c_char, c_int};

    unsafe extern "C" {
        pub fn nest_version() -> *const c_char;
        pub fn nest_kcp_impl_version() -> *const c_char;
        pub fn nest_msquic_impl_version() -> *const c_char;
        pub fn nest_netfast_impl_version() -> *const c_char;
        pub fn nest_msquic_toeplitz_hash(
            key: *const u8,
            key_len: usize,
            data: *const u8,
            len: usize,
        ) -> u32;
        pub fn nest_msquic_self_test() -> c_int;
        pub fn nest_netfast_hash(data: *const u8, len: usize) -> u32;
        pub fn nest_netfast_self_test() -> c_int;
        pub fn nest_kcp_create(
            conv: u32,
            mtu: i32,
            send_window: u32,
            recv_window: u32,
        ) -> *mut NestKcp;
        pub fn nest_kcp_destroy(session: *mut NestKcp);
        pub fn nest_kcp_set_nodelay(
            session: *mut NestKcp,
            nodelay: c_int,
            interval_ms: i32,
            resend: i32,
            nc: c_int,
        );
        pub fn nest_kcp_send(session: *mut NestKcp, data: *const u8, len: usize) -> c_int;
        pub fn nest_kcp_recv(
            session: *mut NestKcp,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> c_int;
        pub fn nest_kcp_update(session: *mut NestKcp, now_ms: u32) -> c_int;
        pub fn nest_kcp_input(session: *mut NestKcp, data: *const u8, len: usize) -> c_int;
        pub fn nest_kcp_flush(
            session: *mut NestKcp,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> c_int;
        pub fn nest_kcp_peek_size(session: *const NestKcp) -> c_int;
        pub fn nest_kcp_pending_bytes(session: *const NestKcp) -> usize;
        pub fn nest_kcp_pending_packets(session: *const NestKcp) -> usize;
        #[allow(dead_code)]
        pub fn nest_kcp_pending_output(session: *const NestKcp) -> c_int;
    }
}

fn static_str(ptr: *const c_char) -> &'static str {
    if ptr.is_null() {
        return "";
    }

    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

pub fn version() -> &'static str {
    static_str(unsafe { ffi::nest_version() })
}

pub fn kcp_impl_version() -> &'static str {
    static_str(unsafe { ffi::nest_kcp_impl_version() })
}

pub fn msquic_impl_version() -> &'static str {
    static_str(unsafe { ffi::nest_msquic_impl_version() })
}

pub fn netfast_impl_version() -> &'static str {
    static_str(unsafe { ffi::nest_netfast_impl_version() })
}

pub fn msquic_toeplitz_hash(key: &[u8], data: &[u8]) -> u32 {
    if data.len() > 38 || key.len() < data.len() + 4 {
        return 0;
    }
    unsafe { ffi::nest_msquic_toeplitz_hash(key.as_ptr(), key.len(), data.as_ptr(), data.len()) }
}

pub fn msquic_self_test() -> Result<()> {
    let rc = unsafe { ffi::nest_msquic_self_test() };
    if rc == 0 {
        Ok(())
    } else {
        Err(Error::Other(format!(
            "nest_msquic_self_test 失败（错误码 {rc}）"
        )))
    }
}

pub fn netfast_hash(data: &[u8]) -> u32 {
    unsafe { ffi::nest_netfast_hash(data.as_ptr(), data.len()) }
}

pub fn netfast_self_test() -> Result<()> {
    let rc = unsafe { ffi::nest_netfast_self_test() };
    if rc == 0 {
        Ok(())
    } else {
        Err(Error::Other(format!(
            "nest_netfast_self_test 失败（错误码 {rc}）"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msquic_and_netfast_self_tests_pass() {
        assert!(!msquic_impl_version().is_empty());
        assert!(!netfast_impl_version().is_empty());
        msquic_self_test().unwrap();
        netfast_self_test().unwrap();
    }

    #[test]
    fn toeplitz_and_netfast_hash_work() {
        let key: [u8; 40] = [
            0x28, 0x7a, 0x2f, 0x43, 0x2b, 0x8e, 0xa5, 0x1f, 0x33, 0x9c, 0x40, 0x16, 0x57, 0x9d,
            0x6a, 0x34, 0x0e, 0x2f, 0x1b, 0x6d, 0x31, 0x31, 0x41, 0x8e, 0x2c, 0x10, 0x53, 0x3c,
            0x91, 0x7c, 0x1c, 0x5d, 0x04, 0x7d, 0x35, 0x2c, 0x60, 0x2f, 0x0a, 0x9c,
        ];
        let data = [1u8, 2, 3, 4, 5, 6];
        let hash = msquic_toeplitz_hash(&key, &data);
        assert_ne!(hash, 0);
        assert_eq!(msquic_toeplitz_hash(&key[..4], &data), 0);
        assert_eq!(
            netfast_hash(b"hello nest netfast"),
            netfast_hash(b"hello nest netfast")
        );
        assert_ne!(netfast_hash(b"a"), netfast_hash(b"b"));
    }
}
