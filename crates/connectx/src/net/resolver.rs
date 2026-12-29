use std::collections::HashMap;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::error::{Error, Result};

pub trait Resolver: Send + Sync {
    fn resolve(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemResolver;

impl Resolver for SystemResolver {
    fn resolve(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>> {
        let addrs = (host, port)
            .to_socket_addrs()
            .map_err(|e| Error::Io {
                kind: e.kind(),
                message: format!("系统解析器无法解析 `{host}:{port}`: {e}"),
            })?
            .collect::<Vec<_>>();
        let mut unique = Vec::with_capacity(addrs.len());
        for addr in addrs {
            if !unique.contains(&addr) {
                unique.push(addr);
            }
        }
        if unique.is_empty() {
            return Err(Error::Io {
                kind: std::io::ErrorKind::NotFound,
                message: format!("`{host}:{port}` 没有解析到任何地址"),
            });
        }
        Ok(unique)
    }
}

#[derive(Debug, Clone)]
struct CacheEntry {
    addrs: Vec<SocketAddr>,
    expires_at: Instant,
}

#[derive(Debug)]
pub struct CachedResolver<R> {
    inner: R,
    ttl: Duration,
    max_entries: usize,
    cache: Mutex<HashMap<(String, u16), CacheEntry>>,
}

impl<R: Resolver> CachedResolver<R> {
    pub fn new(inner: R, ttl: Duration, max_entries: usize) -> Self {
        Self {
            inner,
            ttl,
            max_entries: max_entries.max(1),
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn invalidate(&self, host: &str, port: u16) {
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        cache.remove(&(host.to_string(), port));
    }

    pub fn clear(&self) {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    pub fn len(&self) -> usize {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn ttl(&self) -> Duration {
        self.ttl
    }
}

impl<R: Resolver> Resolver for CachedResolver<R> {
    fn resolve(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>> {
        let key = (host.to_string(), port);
        let now = Instant::now();
        {
            let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(entry) = cache.get(&key) {
                if entry.expires_at > now {
                    return Ok(entry.addrs.clone());
                }
                cache.remove(&key);
            }
        }
        let addrs = self.inner.resolve(host, port)?;
        if !self.ttl.is_zero() {
            let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if cache.len() >= self.max_entries {
                cache.retain(|_, e| e.expires_at > now);
                if cache.len() >= self.max_entries
                    && let Some(oldest) = cache
                        .iter()
                        .min_by_key(|(_, e)| e.expires_at)
                        .map(|(k, _)| k.clone())
                {
                    cache.remove(&oldest);
                }
            }
            cache.insert(
                key,
                CacheEntry {
                    addrs: addrs.clone(),
                    expires_at: now + self.ttl,
                },
            );
        }
        Ok(addrs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CountingResolver {
        calls: AtomicUsize,
        result: Result<Vec<SocketAddr>>,
    }

    impl Resolver for CountingResolver {
        fn resolve(&self, _host: &str, _port: u16) -> Result<Vec<SocketAddr>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.result.clone()
        }
    }

    #[test]
    fn system_resolver_resolves_localhost() {
        let addrs = SystemResolver.resolve("127.0.0.1", 8080).unwrap();
        assert!(addrs.iter().all(|a| a.port() == 8080));
        assert!(addrs.iter().any(|a| a.ip().to_string() == "127.0.0.1"));
    }

    #[test]
    fn cached_resolver_caches_until_ttl_expires() {
        let inner = CountingResolver {
            calls: AtomicUsize::new(0),
            result: Ok(vec!["127.0.0.1:80".parse().unwrap()]),
        };
        let cached = CachedResolver::new(inner, Duration::from_millis(40), 8);
        let a = cached.resolve("example.test", 80).unwrap();
        let b = cached.resolve("example.test", 80).unwrap();
        assert_eq!(a, b);
        assert_eq!(cached.len(), 1);

        std::thread::sleep(Duration::from_millis(60));
        cached.resolve("example.test", 80).unwrap();
        assert_eq!(cached.len(), 1);
    }

    #[test]
    fn cached_resolver_respects_capacity_and_invalidate() {
        let inner = CountingResolver {
            calls: AtomicUsize::new(0),
            result: Ok(vec!["127.0.0.1:80".parse().unwrap()]),
        };
        let cached = CachedResolver::new(inner, Duration::from_secs(60), 2);
        cached.resolve("a.test", 80).unwrap();
        cached.resolve("b.test", 80).unwrap();
        cached.resolve("c.test", 80).unwrap();
        assert_eq!(cached.len(), 2);

        cached.invalidate("c.test", 80);
        assert_eq!(cached.len(), 1);
        cached.clear();
        assert!(cached.is_empty());
    }

    #[test]
    fn cached_resolver_does_not_cache_errors() {
        let inner = CountingResolver {
            calls: AtomicUsize::new(0),
            result: Err(Error::Io {
                kind: std::io::ErrorKind::NotFound,
                message: "boom".into(),
            }),
        };
        let cached = CachedResolver::new(inner, Duration::from_secs(60), 8);
        assert!(cached.resolve("x.test", 80).is_err());
        assert!(cached.resolve("x.test", 80).is_err());
        assert_eq!(cached.len(), 0);
    }
}
