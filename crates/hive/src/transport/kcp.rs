use std::os::raw::c_int;
use std::ptr::NonNull;

use crate::error::{Error, Result};
use crate::vendor::nest::{NestKcp, codes, ffi};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KcpNoDelay {
    pub nodelay: bool,

    pub interval_ms: i32,

    pub fast_resend: i32,

    pub no_congestion_control: bool,
}

impl KcpNoDelay {
    pub fn normal() -> Self {
        Self {
            nodelay: false,
            interval_ms: 40,
            fast_resend: 0,
            no_congestion_control: false,
        }
    }

    pub fn fast() -> Self {
        Self {
            nodelay: true,
            interval_ms: 10,
            fast_resend: 2,
            no_congestion_control: true,
        }
    }
}

impl Default for KcpNoDelay {
    fn default() -> Self {
        Self::normal()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KcpConfig {
    pub conv: u32,

    pub mtu: i32,

    pub send_window: u32,

    pub recv_window: u32,

    pub nodelay: KcpNoDelay,
}

impl KcpConfig {
    pub fn new(conv: u32) -> Self {
        Self {
            conv,
            mtu: 1400,
            send_window: 128,
            recv_window: 128,
            nodelay: KcpNoDelay::normal(),
        }
    }

    pub fn fast(conv: u32) -> Self {
        Self {
            nodelay: KcpNoDelay::fast(),
            ..Self::new(conv)
        }
    }
}

fn map_rc(rc: c_int, operation: &str) -> Error {
    match rc {
        codes::ERR_INVALID => Error::InvalidInput(format!("nest_kcp_{operation} 参数非法")),
        codes::ERR_NOMEM => Error::Other(format!("nest_kcp_{operation} 内存不足")),
        codes::ERR_BUFFER => Error::Other(format!("nest_kcp_{operation} 缓冲区不足")),
        other => Error::Other(format!("nest_kcp_{operation} 失败（错误码 {other}）")),
    }
}

pub struct KcpSession {
    ptr: NonNull<NestKcp>,
    config: KcpConfig,
}

unsafe impl Send for KcpSession {}

impl std::fmt::Debug for KcpSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KcpSession")
            .field("conv", &self.config.conv)
            .field("mtu", &self.config.mtu)
            .field("send_window", &self.config.send_window)
            .field("recv_window", &self.config.recv_window)
            .field("nodelay", &self.config.nodelay)
            .finish()
    }
}

impl KcpSession {
    pub fn new(config: KcpConfig) -> Result<Self> {
        if config.mtu <= 0 || config.send_window == 0 || config.recv_window == 0 {
            return Err(Error::InvalidConfig(
                "KCP 配置非法：mtu/send_window/recv_window 必须为正数".into(),
            ));
        }

        let raw = unsafe {
            ffi::nest_kcp_create(
                config.conv,
                config.mtu,
                config.send_window,
                config.recv_window,
            )
        };
        let ptr = NonNull::new(raw)
            .ok_or_else(|| Error::Other("nest_kcp_create 返回空指针（内存不足）".into()))?;
        let session = Self {
            ptr,
            config: config.clone(),
        };
        session.apply_nodelay(&config.nodelay);
        Ok(session)
    }

    fn apply_nodelay(&self, nodelay: &KcpNoDelay) {
        unsafe {
            ffi::nest_kcp_set_nodelay(
                self.ptr.as_ptr(),
                nodelay.nodelay as c_int,
                nodelay.interval_ms,
                nodelay.fast_resend,
                nodelay.no_congestion_control as c_int,
            );
        }
    }

    pub fn set_nodelay(&mut self, nodelay: KcpNoDelay) {
        self.apply_nodelay(&nodelay);
        self.config.nodelay = nodelay;
    }

    pub fn conv(&self) -> u32 {
        self.config.conv
    }

    pub fn config(&self) -> &KcpConfig {
        &self.config
    }

    pub fn send(&mut self, payload: &[u8]) -> Result<()> {
        if payload.is_empty() {
            return Err(Error::InvalidInput("KCP 不允许发送空消息".into()));
        }

        let rc = unsafe { ffi::nest_kcp_send(self.ptr.as_ptr(), payload.as_ptr(), payload.len()) };
        if rc == codes::OK {
            Ok(())
        } else {
            Err(map_rc(rc, "send"))
        }
    }

    pub fn recv(&mut self) -> Result<Option<Vec<u8>>> {
        let size = unsafe { ffi::nest_kcp_peek_size(self.ptr.as_ptr()) };
        if size <= 0 {
            return Ok(None);
        }
        let mut buf = vec![0u8; size as usize];
        let mut out_len = 0usize;

        let rc = unsafe {
            ffi::nest_kcp_recv(self.ptr.as_ptr(), buf.as_mut_ptr(), buf.len(), &mut out_len)
        };
        match rc {
            1 => {
                if out_len > buf.len() {
                    return Err(Error::Other(format!(
                        "nest_kcp_recv 返回长度 {out_len} 超出缓冲区 {}",
                        buf.len()
                    )));
                }
                buf.truncate(out_len);
                Ok(Some(buf))
            }
            0 => Ok(None),
            other => Err(map_rc(other, "recv")),
        }
    }

    pub fn update(&mut self, now_ms: u32) -> Result<()> {
        let rc = unsafe { ffi::nest_kcp_update(self.ptr.as_ptr(), now_ms) };
        if rc == codes::OK {
            Ok(())
        } else {
            Err(map_rc(rc, "update"))
        }
    }

    pub fn input(&mut self, data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let rc = unsafe { ffi::nest_kcp_input(self.ptr.as_ptr(), data.as_ptr(), data.len()) };
        if rc == codes::OK {
            Ok(())
        } else {
            Err(map_rc(rc, "input"))
        }
    }

    pub fn pending_bytes(&self) -> usize {
        unsafe { ffi::nest_kcp_pending_bytes(self.ptr.as_ptr()) }
    }

    pub fn pending_packets(&self) -> usize {
        unsafe { ffi::nest_kcp_pending_packets(self.ptr.as_ptr()) }
    }

    pub fn has_pending_output(&self) -> bool {
        self.pending_packets() > 0
    }

    pub fn flush_packet(&mut self) -> Result<Option<Vec<u8>>> {
        let pending_packets = self.pending_packets();
        if pending_packets == 0 {
            return Ok(None);
        }
        let pending_bytes = self.pending_bytes();
        let mut cap = pending_bytes.max(64);
        loop {
            let mut buf = vec![0u8; cap];
            let mut out_len = 0usize;

            let rc = unsafe {
                ffi::nest_kcp_flush(self.ptr.as_ptr(), buf.as_mut_ptr(), buf.len(), &mut out_len)
            };
            match rc {
                1 => {
                    if out_len > buf.len() {
                        return Err(Error::Other(format!(
                            "nest_kcp_flush 返回长度 {out_len} 超出缓冲区 {}",
                            buf.len()
                        )));
                    }
                    buf.truncate(out_len);
                    return Ok(Some(buf));
                }
                0 => return Ok(None),
                codes::ERR_BUFFER => {
                    if cap >= 8 * 1024 * 1024 {
                        return Err(Error::Other("nest_kcp_flush 缓冲区持续不足".into()));
                    }
                    cap = (cap * 2).min(8 * 1024 * 1024);
                }
                other => return Err(map_rc(other, "flush")),
            }
        }
    }

    pub fn flush_all(&mut self) -> Result<Vec<Vec<u8>>> {
        let mut packets = Vec::with_capacity(self.pending_packets());
        while let Some(packet) = self.flush_packet()? {
            packets.push(packet);
        }
        Ok(packets)
    }
}

impl Drop for KcpSession {
    fn drop(&mut self) {
        unsafe { ffi::nest_kcp_destroy(self.ptr.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_config_is_rejected() {
        let mut cfg = KcpConfig::new(1);
        cfg.mtu = 0;
        assert!(matches!(
            KcpSession::new(cfg).unwrap_err(),
            Error::InvalidConfig(_)
        ));
        let mut cfg = KcpConfig::new(1);
        cfg.send_window = 0;
        assert!(KcpSession::new(cfg).is_err());
        let mut cfg = KcpConfig::new(1);
        cfg.recv_window = 0;
        assert!(KcpSession::new(cfg).is_err());
    }

    #[test]
    fn empty_message_is_rejected() {
        let mut session = KcpSession::new(KcpConfig::new(1)).unwrap();
        assert!(matches!(
            session.send(&[]).unwrap_err(),
            Error::InvalidInput(_)
        ));
    }

    #[test]
    fn two_sessions_exchange_messages_in_memory() {
        let mut a = KcpSession::new(KcpConfig::fast(0x1122_3344)).unwrap();
        let mut b = KcpSession::new(KcpConfig::fast(0x1122_3344)).unwrap();
        assert_eq!(a.conv(), 0x1122_3344);
        assert!(!a.has_pending_output());

        a.send(b"hello nest kcp").unwrap();
        a.update(0).unwrap();
        assert!(a.pending_packets() > 0);
        assert!(a.pending_bytes() > 0);

        let mut now = 0u32;
        let mut delivered = None;
        for _ in 0..100 {
            for packet in a.flush_all().unwrap() {
                b.input(&packet).unwrap();
            }
            b.update(now).unwrap();

            for packet in b.flush_all().unwrap() {
                a.input(&packet).unwrap();
            }
            a.update(now).unwrap();
            if delivered.is_none() {
                delivered = b.recv().unwrap();
            }
            if delivered.is_some() && a.pending_packets() == 0 {
                break;
            }
            now += 10;
        }
        assert_eq!(delivered.as_deref(), Some(b"hello nest kcp".as_slice()));
        assert!(b.recv().unwrap().is_none());
    }

    #[test]
    fn multiple_messages_keep_boundaries_and_order() {
        let mut a = KcpSession::new(KcpConfig::fast(7)).unwrap();
        let mut b = KcpSession::new(KcpConfig::fast(7)).unwrap();
        let messages: Vec<Vec<u8>> = (0..5)
            .map(|i| format!("message-{i}-{}", "x".repeat(i * 7)).into_bytes())
            .collect();
        for msg in &messages {
            a.send(msg).unwrap();
        }
        let mut received = Vec::new();
        let mut now = 0u32;
        for _ in 0..200 {
            a.update(now).unwrap();
            for packet in a.flush_all().unwrap() {
                b.input(&packet).unwrap();
            }
            b.update(now).unwrap();
            for packet in b.flush_all().unwrap() {
                a.input(&packet).unwrap();
            }
            while let Some(msg) = b.recv().unwrap() {
                received.push(msg);
            }
            if received.len() == messages.len() {
                break;
            }
            now += 10;
        }
        assert_eq!(received, messages);
    }

    #[test]
    fn flush_packet_returns_one_datagram_at_a_time() {
        let mut session = KcpSession::new(KcpConfig::fast(9)).unwrap();
        session.send(&[7u8; 100]).unwrap();
        session.send(&[8u8; 100]).unwrap();
        session.update(0).unwrap();
        let total_packets = session.pending_packets();
        assert!(total_packets >= 1);
        let mut seen = 0;
        while let Some(packet) = session.flush_packet().unwrap() {
            seen += 1;
            assert!(!packet.is_empty());
            assert!(
                packet.len() <= 1400,
                "单条报文不应超过 MTU: {}",
                packet.len()
            );
        }
        assert_eq!(seen, total_packets);
        assert!(!session.has_pending_output());
        assert_eq!(session.flush_packet().unwrap(), None);
    }
}
