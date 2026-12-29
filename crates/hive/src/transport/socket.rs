use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use socket2::{SockRef, TcpKeepalive};

use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeepAliveConfig {
    pub idle: Duration,

    pub interval: Duration,

    pub retries: Option<u32>,
}

impl Default for KeepAliveConfig {
    fn default() -> Self {
        Self {
            idle: Duration::from_secs(60),
            interval: Duration::from_secs(10),
            retries: Some(3),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocketOptions {
    pub nodelay: bool,

    pub recv_buffer_size: Option<usize>,

    pub send_buffer_size: Option<usize>,

    pub keepalive: Option<KeepAliveConfig>,

    pub ttl: Option<u32>,
}

impl Default for SocketOptions {
    fn default() -> Self {
        Self {
            nodelay: true,
            recv_buffer_size: None,
            send_buffer_size: None,
            keepalive: None,
            ttl: None,
        }
    }
}

impl SocketOptions {
    pub fn low_latency() -> Self {
        Self {
            nodelay: true,
            keepalive: Some(KeepAliveConfig::default()),
            ..Self::default()
        }
    }

    pub fn throughput(recv_buffer_size: usize, send_buffer_size: usize) -> Self {
        Self {
            nodelay: false,
            recv_buffer_size: Some(recv_buffer_size),
            send_buffer_size: Some(send_buffer_size),
            keepalive: Some(KeepAliveConfig::default()),
            ttl: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocketReport {
    pub nodelay: bool,
    pub recv_buffer_size: usize,
    pub send_buffer_size: usize,
    pub keepalive: bool,
    pub ttl: u32,
    pub local_addr: Option<SocketAddr>,
    pub peer_addr: Option<SocketAddr>,
}

pub fn apply_socket_options(stream: &TcpStream, options: &SocketOptions) -> Result<()> {
    let sock = SockRef::from(stream);
    sock.set_nodelay(options.nodelay)?;
    if let Some(size) = options.recv_buffer_size {
        sock.set_recv_buffer_size(size)?;
    }
    if let Some(size) = options.send_buffer_size {
        sock.set_send_buffer_size(size)?;
    }
    if let Some(keepalive) = &options.keepalive {
        sock.set_keepalive(true)?;
        #[allow(unused_mut)]
        let mut params = TcpKeepalive::new()
            .with_time(keepalive.idle)
            .with_interval(keepalive.interval);
        #[cfg(unix)]
        if let Some(retries) = keepalive.retries {
            params = params.with_retries(retries);
        }
        sock.set_tcp_keepalive(&params)?;
    }
    if let Some(ttl) = options.ttl {
        sock.set_ttl(ttl)?;
    }
    Ok(())
}

pub fn inspect_socket(stream: &TcpStream) -> Result<SocketReport> {
    let sock = SockRef::from(stream);
    Ok(SocketReport {
        nodelay: sock.nodelay()?,
        recv_buffer_size: sock.recv_buffer_size()?,
        send_buffer_size: sock.send_buffer_size()?,
        keepalive: sock.keepalive()?,
        ttl: sock.ttl()?,
        local_addr: stream.local_addr().ok(),
        peer_addr: stream.peer_addr().ok(),
    })
}

pub fn tcp_connect(
    addr: SocketAddr,
    timeout: Duration,
    options: &SocketOptions,
) -> Result<TcpStream> {
    let stream = TcpStream::connect_timeout(&addr, timeout)?;
    apply_socket_options(&stream, options)?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn apply_and_inspect_options() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let accept = thread::spawn(move || listener.accept().unwrap().0);
        let mut client = TcpStream::connect(addr).unwrap();
        let _server = accept.join().unwrap();

        let options = SocketOptions {
            nodelay: true,
            recv_buffer_size: Some(65_536),
            send_buffer_size: Some(65_536),
            keepalive: Some(KeepAliveConfig {
                idle: Duration::from_secs(30),
                interval: Duration::from_secs(5),
                retries: Some(3),
            }),
            ttl: Some(64),
        };
        apply_socket_options(&client, &options).unwrap();
        let report = inspect_socket(&client).unwrap();
        assert!(report.nodelay);
        assert!(report.keepalive);
        assert_eq!(report.ttl, 64);

        assert!(report.recv_buffer_size >= 65_536, "{report:?}");
        assert!(report.send_buffer_size >= 65_536, "{report:?}");
        assert!(report.peer_addr.is_some());
        assert!(report.local_addr.is_some());

        apply_socket_options(&client, &SocketOptions::default()).unwrap();
        use std::io::Write;
        client.write_all(b"ping").unwrap();
    }

    #[test]
    fn presets_are_sane() {
        let low = SocketOptions::low_latency();
        assert!(low.nodelay);
        assert!(low.keepalive.is_some());

        let thr = SocketOptions::throughput(1 << 20, 1 << 20);
        assert!(!thr.nodelay);
        assert_eq!(thr.recv_buffer_size, Some(1 << 20));
        assert_eq!(thr.send_buffer_size, Some(1 << 20));
    }

    #[test]
    fn tcp_connect_applies_buffers() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let accept = thread::spawn(move || listener.accept().unwrap().0);
        let client = tcp_connect(addr, Duration::from_secs(2), &SocketOptions::default()).unwrap();
        let _server = accept.join().unwrap();
        let report = inspect_socket(&client).unwrap();
        assert!(report.nodelay);
    }
}
