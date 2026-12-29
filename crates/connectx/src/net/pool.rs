use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::net::dialer::{HappyEyeballsConfig, happy_eyeballs_connect};
use crate::net::resolver::{Resolver, SystemResolver};
use crate::net::tls::{self, TlsConfig};
use crate::net::transport::{Connection, Stream};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scheme {
    Http,
    Https,
}

impl Scheme {
    pub fn default_port(self) -> u16 {
        match self {
            Scheme::Http => 80,
            Scheme::Https => 443,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Scheme::Http => "http",
            Scheme::Https => "https",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PoolKey {
    pub scheme: Scheme,
    pub host: String,
    pub port: u16,
}

impl PoolKey {
    pub fn new(scheme: Scheme, host: &str, port: u16) -> Self {
        Self {
            scheme,
            host: host.to_ascii_lowercase(),
            port,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PoolConfig {
    pub connect: hive::socket::SocketOptions,

    pub connect_timeout: Duration,

    pub happy_eyeballs_delay: Duration,

    pub max_idle_per_host: usize,

    pub max_idle_total: usize,

    pub idle_timeout: Duration,

    pub max_lifetime: Option<Duration>,

    pub tls: Option<TlsConfig>,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            connect: hive::socket::SocketOptions::default(),
            connect_timeout: Duration::from_secs(5),
            happy_eyeballs_delay: Duration::from_millis(250),
            max_idle_per_host: 8,
            max_idle_total: 128,
            idle_timeout: Duration::from_secs(60),
            max_lifetime: Some(Duration::from_secs(300)),
            tls: Some(TlsConfig::new()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolStats {
    pub hits: u64,

    pub misses: u64,

    pub created: u64,

    pub evicted: u64,

    pub expired: u64,

    pub idle: usize,

    pub idle_hosts: usize,
}

struct IdleEntry {
    conn: Connection,
    created_at: Instant,
    last_used: Instant,
}

struct PoolInner {
    config: PoolConfig,
    resolver: Box<dyn Resolver>,
    idle: Mutex<HashMap<PoolKey, VecDeque<IdleEntry>>>,
    hits: AtomicU64,
    misses: AtomicU64,
    created: AtomicU64,
    evicted: AtomicU64,
    expired: AtomicU64,
}

impl PoolInner {
    fn is_expired(&self, entry: &IdleEntry, now: Instant) -> bool {
        now.saturating_duration_since(entry.last_used) >= self.config.idle_timeout
            || self
                .config
                .max_lifetime
                .is_some_and(|max| now.saturating_duration_since(entry.created_at) >= max)
    }

    fn evict_expired_locked(
        &self,
        map: &mut HashMap<PoolKey, VecDeque<IdleEntry>>,
        now: Instant,
    ) -> usize {
        let mut removed = 0usize;
        for queue in map.values_mut() {
            let before = queue.len();
            queue.retain(|entry| !self.is_expired(entry, now));
            removed += before - queue.len();
        }
        map.retain(|_, queue| !queue.is_empty());
        if removed > 0 {
            self.expired.fetch_add(removed as u64, Ordering::Relaxed);
        }
        removed
    }

    fn evict_expired(&self) -> usize {
        let now = Instant::now();
        let mut map = self.idle.lock().unwrap_or_else(|e| e.into_inner());
        self.evict_expired_locked(&mut map, now)
    }

    fn pop_idle(&self, key: &PoolKey) -> Option<IdleEntry> {
        let now = Instant::now();
        let mut map = self.idle.lock().unwrap_or_else(|e| e.into_inner());
        let mut expired_now = 0usize;
        let mut found = None;
        if let Some(queue) = map.get_mut(key) {
            while let Some(entry) = queue.pop_back() {
                if self.is_expired(&entry, now) {
                    expired_now += 1;
                } else {
                    found = Some(entry);
                    break;
                }
            }
            if queue.is_empty() {
                map.remove(key);
            }
        }
        if expired_now > 0 {
            self.expired
                .fetch_add(expired_now as u64, Ordering::Relaxed);
        }
        found
    }

    fn put_idle(&self, key: PoolKey, conn: Connection, created_at: Instant) {
        let limit_per_host = self.config.max_idle_per_host;
        let limit_total = self.config.max_idle_total;
        if limit_per_host == 0 || limit_total == 0 {
            self.evicted.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let now = Instant::now();
        let mut map = self.idle.lock().unwrap_or_else(|e| e.into_inner());
        self.evict_expired_locked(&mut map, now);
        let total: usize = map.values().map(VecDeque::len).sum();
        if total >= limit_total {
            self.evicted.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let queue = map.entry(key).or_default();
        if queue.len() >= limit_per_host {
            queue.pop_front();
            self.evicted.fetch_add(1, Ordering::Relaxed);
        }
        queue.push_back(IdleEntry {
            conn,
            created_at,
            last_used: now,
        });
    }
}

fn create_connection(
    inner: &PoolInner,
    scheme: Scheme,
    host: &str,
    port: u16,
) -> Result<Connection> {
    let addrs = inner.resolver.resolve(host, port)?;
    let eyeglass = HappyEyeballsConfig {
        connect_timeout: inner.config.connect_timeout,
        attempt_delay: inner.config.happy_eyeballs_delay,
        prefer_ipv6: true,
        socket_options: inner.config.connect.clone(),
    };
    let (tcp, _peer) = happy_eyeballs_connect(&addrs, &eyeglass)?;
    inner.created.fetch_add(1, Ordering::Relaxed);
    match scheme {
        Scheme::Http => Ok(Connection::new(Stream::Plain(tcp))),
        Scheme::Https => {
            let tls_config = inner
                .config
                .tls
                .clone()
                .ok_or_else(|| Error::Tls("未配置 TLS，无法建立 HTTPS 连接".into()))?;

            tcp.set_read_timeout(Some(inner.config.connect_timeout))?;
            tcp.set_write_timeout(Some(inner.config.connect_timeout))?;
            let stream = tls::handshake(tcp, host, &tls_config)?;
            let _ = stream.sock.set_read_timeout(None);
            let _ = stream.sock.set_write_timeout(None);
            Ok(Connection::new(Stream::Tls(Box::new(stream))))
        }
    }
}

#[derive(Clone)]
pub struct ConnectionPool {
    inner: Arc<PoolInner>,
}

impl ConnectionPool {
    pub fn new(config: PoolConfig) -> Self {
        Self::with_resolver(config, SystemResolver)
    }

    pub fn with_resolver(config: PoolConfig, resolver: impl Resolver + 'static) -> Self {
        Self {
            inner: Arc::new(PoolInner {
                config,
                resolver: Box::new(resolver),
                idle: Mutex::new(HashMap::new()),
                hits: AtomicU64::new(0),
                misses: AtomicU64::new(0),
                created: AtomicU64::new(0),
                evicted: AtomicU64::new(0),
                expired: AtomicU64::new(0),
            }),
        }
    }

    pub fn config(&self) -> &PoolConfig {
        &self.inner.config
    }

    pub fn checkout(&self, scheme: Scheme, host: &str, port: u16) -> Result<PooledConnection> {
        let key = PoolKey::new(scheme, host, port);
        self.inner.evict_expired();
        if let Some(entry) = self.inner.pop_idle(&key) {
            self.inner.hits.fetch_add(1, Ordering::Relaxed);
            return Ok(PooledConnection {
                conn: Some(entry.conn),
                key,
                inner: Arc::downgrade(&self.inner),
                reused: true,
                broken: false,
                created_at: entry.created_at,
            });
        }
        self.inner.misses.fetch_add(1, Ordering::Relaxed);
        let conn = create_connection(&self.inner, key.scheme, &key.host, key.port)?;
        Ok(PooledConnection {
            conn: Some(conn),
            key,
            inner: Arc::downgrade(&self.inner),
            reused: false,
            broken: false,
            created_at: Instant::now(),
        })
    }

    pub fn preconnect(&self, scheme: Scheme, host: &str, port: u16, count: usize) -> Result<usize> {
        let mut established = 0usize;
        for _ in 0..count {
            let conn = create_connection(&self.inner, scheme, host, port)?;
            self.inner
                .put_idle(PoolKey::new(scheme, host, port), conn, Instant::now());
            established += 1;
        }
        Ok(established)
    }

    pub fn preconnect_background(
        self: &Arc<Self>,
        scheme: Scheme,
        host: String,
        port: u16,
        count: usize,
    ) -> JoinHandle<Result<usize>> {
        let pool = Arc::clone(self);
        thread::spawn(move || pool.preconnect(scheme, &host, port, count))
    }

    pub fn evict_expired(&self) -> usize {
        self.inner.evict_expired()
    }

    pub fn close(&self) {
        self.inner
            .idle
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    pub fn stats(&self) -> PoolStats {
        let now = Instant::now();
        let mut map = self.inner.idle.lock().unwrap_or_else(|e| e.into_inner());
        self.inner.evict_expired_locked(&mut map, now);
        PoolStats {
            hits: self.inner.hits.load(Ordering::Relaxed),
            misses: self.inner.misses.load(Ordering::Relaxed),
            created: self.inner.created.load(Ordering::Relaxed),
            evicted: self.inner.evicted.load(Ordering::Relaxed),
            expired: self.inner.expired.load(Ordering::Relaxed),
            idle: map.values().map(VecDeque::len).sum(),
            idle_hosts: map.len(),
        }
    }
}

pub struct PooledConnection {
    conn: Option<Connection>,
    key: PoolKey,
    inner: Weak<PoolInner>,
    reused: bool,
    broken: bool,
    created_at: Instant,
}

impl PooledConnection {
    pub fn reused(&self) -> bool {
        self.reused
    }

    pub fn is_broken(&self) -> bool {
        self.broken
    }

    pub fn mark_broken(&mut self) {
        self.broken = true;
    }

    pub fn key(&self) -> &PoolKey {
        &self.key
    }

    pub fn peer_addr(&self) -> Option<SocketAddr> {
        self.conn.as_ref().and_then(|c| c.peer_addr().ok())
    }

    pub fn age(&self) -> Duration {
        self.created_at.elapsed()
    }

    pub fn into_inner(mut self) -> Connection {
        self.broken = true;
        self.conn.take().expect("PooledConnection 连接已被取出")
    }
}

impl Deref for PooledConnection {
    type Target = Connection;

    fn deref(&self) -> &Self::Target {
        self.conn.as_ref().expect("PooledConnection 连接已被取出")
    }
}

impl DerefMut for PooledConnection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.conn.as_mut().expect("PooledConnection 连接已被取出")
    }
}

impl Drop for PooledConnection {
    fn drop(&mut self) {
        let Some(conn) = self.conn.take() else {
            return;
        };
        if self.broken || conn.has_buffered() {
            return;
        }
        let Some(inner) = self.inner.upgrade() else {
            return;
        };
        inner.put_idle(self.key.clone(), conn, self.created_at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::sync::atomic::AtomicBool;

    struct CountingServer {
        addr: SocketAddr,
        connections: Arc<AtomicU64>,
        stop: Arc<AtomicBool>,
        handle: Option<JoinHandle<()>>,
    }

    impl CountingServer {
        fn start() -> Self {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            listener.set_nonblocking(true).unwrap();
            let addr = listener.local_addr().unwrap();
            let connections = Arc::new(AtomicU64::new(0));
            let stop = Arc::new(AtomicBool::new(false));
            let c = Arc::clone(&connections);
            let s = Arc::clone(&stop);
            let handle = thread::spawn(move || {
                while !s.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            c.fetch_add(1, Ordering::SeqCst);
                            thread::spawn(move || {
                                let mut stream = stream;
                                let mut buf = [0u8; 256];
                                loop {
                                    match stream.read(&mut buf) {
                                        Ok(0) | Err(_) => break,
                                        Ok(_) => {}
                                    }
                                }
                            });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(2));
                        }
                        Err(_) => break,
                    }
                }
            });
            Self {
                addr,
                connections,
                stop,
                handle: Some(handle),
            }
        }

        fn connections(&self) -> u64 {
            self.connections.load(Ordering::SeqCst)
        }

        fn wait_connections(&self, expected: u64) {
            let deadline = Instant::now() + Duration::from_secs(2);
            while self.connections() < expected && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(2));
            }
            assert_eq!(self.connections(), expected);
        }

        fn host(&self) -> String {
            "127.0.0.1".into()
        }

        fn port(&self) -> u16 {
            self.addr.port()
        }
    }

    impl Drop for CountingServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    #[test]
    fn pool_reuses_idle_connection() {
        let server = CountingServer::start();
        let pool = ConnectionPool::new(PoolConfig::default());

        let first = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(!first.reused());
        assert!(first.peer_addr().is_some());
        drop(first);

        let second = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(second.reused());
        drop(second);

        let stats = pool.stats();
        assert_eq!(stats.created, 1);
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.idle, 1);
        server.wait_connections(1);
    }

    #[test]
    fn broken_connection_is_not_returned_to_pool() {
        let server = CountingServer::start();
        let pool = ConnectionPool::new(PoolConfig::default());

        let mut conn = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        conn.mark_broken();
        assert!(conn.is_broken());
        drop(conn);
        assert_eq!(pool.stats().idle, 0);

        let next = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(!next.reused());
        assert_eq!(pool.stats().created, 2);
        server.wait_connections(2);
    }

    #[test]
    fn idle_timeout_evicts_connections() {
        let server = CountingServer::start();
        let config = PoolConfig {
            idle_timeout: Duration::from_millis(30),
            ..PoolConfig::default()
        };
        let pool = ConnectionPool::new(config);
        let conn = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        drop(conn);
        thread::sleep(Duration::from_millis(60));
        let next = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(!next.reused());
        let stats = pool.stats();
        assert_eq!(stats.created, 2);
        assert_eq!(stats.expired, 1);
    }

    #[test]
    fn max_lifetime_evicts_connections() {
        let server = CountingServer::start();
        let config = PoolConfig {
            max_lifetime: Some(Duration::from_millis(25)),
            idle_timeout: Duration::from_secs(60),
            ..PoolConfig::default()
        };
        let pool = ConnectionPool::new(config);
        let conn = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        drop(conn);
        thread::sleep(Duration::from_millis(50));
        let next = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(!next.reused());
        assert_eq!(pool.stats().expired, 1);
    }

    #[test]
    fn preconnect_warms_the_pool() {
        let server = CountingServer::start();
        let pool = ConnectionPool::new(PoolConfig::default());
        let created = pool
            .preconnect(Scheme::Http, &server.host(), server.port(), 2)
            .unwrap();
        assert_eq!(created, 2);
        let stats = pool.stats();
        assert_eq!(stats.idle, 2);
        assert_eq!(stats.created, 2);

        let a = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        let b = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(a.reused());
        assert!(b.reused());
        assert_eq!(pool.stats().misses, 0);
        server.wait_connections(2);
    }

    #[test]
    fn preconnect_respects_idle_capacity() {
        let server = CountingServer::start();
        let config = PoolConfig {
            max_idle_per_host: 2,
            ..PoolConfig::default()
        };
        let pool = ConnectionPool::new(config);
        let created = pool
            .preconnect(Scheme::Http, &server.host(), server.port(), 4)
            .unwrap();
        assert_eq!(created, 4);
        let stats = pool.stats();
        assert_eq!(stats.idle, 2);
        assert_eq!(stats.evicted, 2);
        assert_eq!(stats.created, 4);
    }

    #[test]
    fn background_preconnect_runs_and_reports() {
        let server = CountingServer::start();
        let pool = Arc::new(ConnectionPool::new(PoolConfig::default()));
        let handle = pool.preconnect_background(Scheme::Http, server.host(), server.port(), 3);
        assert_eq!(handle.join().unwrap().unwrap(), 3);
        assert_eq!(pool.stats().idle, 3);
    }

    #[test]
    fn separate_keys_do_not_share_connections() {
        let a = CountingServer::start();
        let b = CountingServer::start();
        let pool = ConnectionPool::new(PoolConfig::default());
        let c1 = pool.checkout(Scheme::Http, &a.host(), a.port()).unwrap();
        let c2 = pool.checkout(Scheme::Http, &b.host(), b.port()).unwrap();
        drop((c1, c2));
        assert_eq!(pool.stats().idle_hosts, 2);
        assert_eq!(pool.stats().idle, 2);
        let c3 = pool.checkout(Scheme::Http, &a.host(), a.port()).unwrap();
        assert!(c3.reused());
    }

    #[test]
    fn https_without_tls_config_fails() {
        let server = CountingServer::start();
        let config = PoolConfig {
            tls: None,
            ..PoolConfig::default()
        };
        let pool = ConnectionPool::new(config);
        let err = pool
            .checkout(Scheme::Https, &server.host(), server.port())
            .err()
            .unwrap();
        assert!(matches!(err, Error::Tls(_)), "{err:?}");
    }

    #[test]
    fn close_clears_idle_connections() {
        let server = CountingServer::start();
        let pool = ConnectionPool::new(PoolConfig::default());
        pool.preconnect(Scheme::Http, &server.host(), server.port(), 2)
            .unwrap();
        assert_eq!(pool.stats().idle, 2);
        pool.close();
        assert_eq!(pool.stats().idle, 0);
        let conn = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        assert!(!conn.reused());
    }

    #[test]
    fn into_inner_detaches_from_pool() {
        let server = CountingServer::start();
        let pool = ConnectionPool::new(PoolConfig::default());
        let conn = pool
            .checkout(Scheme::Http, &server.host(), server.port())
            .unwrap();
        let inner = conn.into_inner();
        assert_eq!(pool.stats().idle, 0);
        assert_eq!(inner.tcp().peer_addr().unwrap(), server.addr);
    }

    #[test]
    fn checkout_with_custom_resolver() {
        struct StaticResolver(SocketAddr);
        impl Resolver for StaticResolver {
            fn resolve(&self, _host: &str, _port: u16) -> Result<Vec<SocketAddr>> {
                Ok(vec![self.0])
            }
        }
        let server = CountingServer::start();
        let pool =
            ConnectionPool::with_resolver(PoolConfig::default(), StaticResolver(server.addr));
        let conn = pool.checkout(Scheme::Http, "service.internal", 80).unwrap();
        assert!(conn.peer_addr().is_some());
    }
}
