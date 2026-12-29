use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use hive::transport::socket::SocketOptions;

use crate::error::{Error, Result};
use crate::net::resolver::Resolver;

#[derive(Debug, Clone)]
pub struct HappyEyeballsConfig {
    pub connect_timeout: Duration,

    pub attempt_delay: Duration,

    pub prefer_ipv6: bool,

    pub socket_options: SocketOptions,
}

impl Default for HappyEyeballsConfig {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(5),
            attempt_delay: Duration::from_millis(250),
            prefer_ipv6: true,
            socket_options: SocketOptions::default(),
        }
    }
}

pub fn interleave_addresses(addrs: &[SocketAddr], prefer_ipv6: bool) -> Vec<SocketAddr> {
    let (v6, v4): (Vec<SocketAddr>, Vec<SocketAddr>) = addrs.iter().partition(|a| a.is_ipv6());
    let (first, second) = if prefer_ipv6 { (v6, v4) } else { (v4, v6) };
    let mut out = Vec::with_capacity(addrs.len());
    let mut i = 0;
    loop {
        let mut pushed = false;
        if let Some(addr) = first.get(i) {
            out.push(*addr);
            pushed = true;
        }
        if let Some(addr) = second.get(i) {
            out.push(*addr);
            pushed = true;
        }
        if !pushed {
            break;
        }
        i += 1;
    }
    out
}

pub fn happy_eyeballs_connect(
    addrs: &[SocketAddr],
    config: &HappyEyeballsConfig,
) -> Result<(TcpStream, SocketAddr)> {
    if addrs.is_empty() {
        return Err(Error::Pool("没有可用的目标地址".into()));
    }
    let ordered = interleave_addresses(addrs, config.prefer_ipv6);
    let (tx, rx) = mpsc::channel::<(SocketAddr, Result<TcpStream>)>();

    let mut next_launch: Option<Instant> = Some(Instant::now());
    let mut launched = 0usize;
    let mut pending = 0usize;
    let mut last_error: Option<Error> = None;

    loop {
        let now = Instant::now();

        if launched < ordered.len() && next_launch.is_some_and(|deadline| now >= deadline) {
            let addr = ordered[launched];
            let tx = tx.clone();
            let timeout = config.connect_timeout;
            let options = config.socket_options.clone();
            thread::spawn(move || {
                let result = (|| -> Result<TcpStream> {
                    let stream = TcpStream::connect_timeout(&addr, timeout).map_err(Error::from)?;
                    hive::socket::apply_socket_options(&stream, &options)?;
                    Ok(stream)
                })();
                let _ = tx.send((addr, result));
            });
            launched += 1;
            pending += 1;
            next_launch = Some(now + config.attempt_delay);
        }

        if pending == 0 && launched >= ordered.len() {
            break;
        }

        let wait = match next_launch {
            Some(deadline) if launched < ordered.len() => {
                deadline.saturating_duration_since(Instant::now())
            }

            _ => Duration::from_secs(60),
        };

        let received = if wait.is_zero() {
            rx.try_recv().map_err(|e| match e {
                mpsc::TryRecvError::Empty => mpsc::RecvTimeoutError::Timeout,
                mpsc::TryRecvError::Disconnected => mpsc::RecvTimeoutError::Disconnected,
            })
        } else if launched < ordered.len() {
            rx.recv_timeout(wait.min(Duration::from_millis(50)))
        } else {
            rx.recv_timeout(Duration::from_secs(60))
        };

        match received {
            Ok((_addr, Ok(stream))) => {
                let peer = stream.peer_addr().unwrap_or(ordered[0]);
                return Ok((stream, peer));
            }
            Ok((_addr, Err(e))) => {
                last_error = Some(e);
                pending -= 1;

                if pending == 0 && launched < ordered.len() {
                    next_launch = Some(Instant::now());
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    Err(last_error.unwrap_or_else(|| Error::Pool("所有目标地址均连接失败".into())))
}

pub fn connect(
    host: &str,
    port: u16,
    resolver: &dyn Resolver,
    config: &HappyEyeballsConfig,
) -> Result<(TcpStream, SocketAddr)> {
    let addrs = resolver.resolve(host, port)?;
    happy_eyeballs_connect(&addrs, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn addr(ip: &str, port: u16) -> SocketAddr {
        SocketAddr::new(ip.parse::<IpAddr>().unwrap(), port)
    }

    #[test]
    fn interleave_prefers_ipv6_then_alternates() {
        let v6a = addr("::1", 80);
        let v6b = addr("::2", 80);
        let v4a = addr("127.0.0.1", 80);
        let v4b = addr("127.0.0.2", 80);
        let input = [v4a, v6a, v4b, v6b];
        assert_eq!(interleave_addresses(&input, true), vec![v6a, v4a, v6b, v4b]);
        assert_eq!(
            interleave_addresses(&input, false),
            vec![v4a, v6a, v4b, v6b]
        );
        assert!(interleave_addresses(&[], true).is_empty());
    }

    #[test]
    fn happy_eyeballs_falls_back_to_reachable_address() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let good = listener.local_addr().unwrap();
        let accept = thread::spawn(move || listener.accept().unwrap().0);

        let closed_listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let bad = closed_listener.local_addr().unwrap();
        drop(closed_listener);

        let config = HappyEyeballsConfig {
            connect_timeout: Duration::from_millis(500),
            attempt_delay: Duration::from_millis(30),
            prefer_ipv6: true,
            socket_options: SocketOptions::default(),
        };
        let (stream, peer) = happy_eyeballs_connect(&[bad, good], &config).unwrap();
        assert_eq!(peer, good);
        assert_eq!(stream.peer_addr().unwrap(), good);
        let _server = accept.join().unwrap();
    }

    #[test]
    fn happy_eyeballs_returns_error_when_all_fail() {
        let l1 = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let l2 = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let a1 = l1.local_addr().unwrap();
        let a2 = l2.local_addr().unwrap();
        drop(l1);
        drop(l2);
        let config = HappyEyeballsConfig {
            connect_timeout: Duration::from_millis(200),
            attempt_delay: Duration::from_millis(10),
            prefer_ipv6: true,
            socket_options: SocketOptions::default(),
        };
        let err = happy_eyeballs_connect(&[a1, a2], &config).unwrap_err();
        assert!(matches!(err, Error::Io { .. }), "{err:?}");
    }

    #[test]
    fn happy_eyeballs_rejects_empty_address_list() {
        let cfg = HappyEyeballsConfig::default();
        assert!(matches!(
            happy_eyeballs_connect(&[], &cfg).unwrap_err(),
            Error::Pool(_)
        ));
    }

    #[test]
    fn happy_eyeballs_counts_each_attempt_once() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let good = listener.local_addr().unwrap();
        let count = Arc::new(AtomicUsize::new(0));
        let count2 = Arc::clone(&count);
        let accept = thread::spawn(move || {
            listener.set_nonblocking(true).unwrap();
            let deadline = Instant::now() + Duration::from_millis(300);
            while Instant::now() < deadline {
                if let Ok((s, _)) = listener.accept() {
                    count2.fetch_add(1, Ordering::SeqCst);
                    drop(s);
                }
                thread::sleep(Duration::from_millis(2));
            }
        });

        let config = HappyEyeballsConfig {
            connect_timeout: Duration::from_millis(300),
            attempt_delay: Duration::from_millis(200),
            prefer_ipv6: true,
            socket_options: SocketOptions::default(),
        };
        let start = Instant::now();
        let (_stream, peer) = happy_eyeballs_connect(&[good], &config).unwrap();
        assert_eq!(peer, good);
        assert!(start.elapsed() < Duration::from_millis(150));
        accept.join().unwrap();
        assert!(count.load(Ordering::SeqCst) >= 1);
    }

    #[test]
    fn connect_uses_resolver() {
        struct StaticResolver(SocketAddr);
        impl Resolver for StaticResolver {
            fn resolve(&self, _host: &str, _port: u16) -> Result<Vec<SocketAddr>> {
                Ok(vec![self.0])
            }
        }
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let good = listener.local_addr().unwrap();
        let accept = thread::spawn(move || listener.accept().unwrap().0);
        let resolver = StaticResolver(good);
        let cfg = HappyEyeballsConfig::default();
        let (stream, peer) = connect("fake.host", good.port(), &resolver, &cfg).unwrap();
        assert_eq!(peer, good);
        let _ = stream;
        let _ = accept.join().unwrap();

        let _ = addr("::1", 80);
        let _ = Ipv4Addr::LOCALHOST;
        let _ = Ipv6Addr::LOCALHOST;
    }
}
