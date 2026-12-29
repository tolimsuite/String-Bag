use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
struct CacheEntry<V> {
    value: V,
    inserted_at: Instant,
    expires_at: Instant,
}

#[derive(Debug)]
pub struct TtlCache<K, V> {
    inner: Mutex<HashMap<K, CacheEntry<V>>>,
    capacity: usize,
    default_ttl: Duration,
}

impl<K: Eq + Hash + Clone, V: Clone> TtlCache<K, V> {
    pub fn new(capacity: usize, default_ttl: Duration) -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
            capacity,
            default_ttl,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn default_ttl(&self) -> Duration {
        self.default_ttl
    }

    pub fn put(&self, key: K, value: V) {
        self.put_with_ttl(key, value, self.default_ttl);
    }

    pub fn put_with_ttl(&self, key: K, value: V, ttl: Duration) {
        if self.capacity == 0 || ttl.is_zero() {
            return;
        }
        let now = Instant::now();
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, e| e.expires_at > now);
        if !map.contains_key(&key)
            && map.len() >= self.capacity
            && let Some(victim) = map
                .iter()
                .min_by_key(|(_, e)| e.expires_at)
                .map(|(k, _)| k.clone())
        {
            map.remove(&victim);
        }
        map.insert(
            key,
            CacheEntry {
                value,
                inserted_at: now,
                expires_at: now + ttl,
            },
        );
    }

    pub fn get(&self, key: &K) -> Option<V> {
        let now = Instant::now();
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(key) {
            Some(entry) if entry.expires_at > now => Some(entry.value.clone()),
            Some(_) => {
                map.remove(key);
                None
            }
            None => None,
        }
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(key)
            .map(|e| e.value)
    }

    pub fn clear(&self) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn purge_expired(&self) -> usize {
        let now = Instant::now();
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let before = map.len();
        map.retain(|_, e| e.expires_at > now);
        before - map.len()
    }

    pub fn inserted_at(&self, key: &K) -> Option<Instant> {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
            .map(|e| e.inserted_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_and_expire() {
        let cache: TtlCache<String, u32> = TtlCache::new(4, Duration::from_millis(30));
        cache.put("a".into(), 1);
        assert_eq!(cache.get(&"a".into()), Some(1));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(cache.get(&"a".into()), None);
        assert!(cache.is_empty());
    }

    #[test]
    fn zero_ttl_and_zero_capacity_do_not_store() {
        let cache: TtlCache<&str, u32> = TtlCache::new(4, Duration::from_secs(1));
        cache.put_with_ttl("a", 1, Duration::ZERO);
        assert!(cache.is_empty());

        let cache: TtlCache<&str, u32> = TtlCache::new(0, Duration::from_secs(1));
        cache.put("a", 1);
        assert!(cache.is_empty());
        assert_eq!(cache.get(&"a"), None);
    }

    #[test]
    fn capacity_evicts_earliest_expiring_entry() {
        let cache: TtlCache<&str, u32> = TtlCache::new(2, Duration::from_secs(60));
        cache.put_with_ttl("a", 1, Duration::from_secs(10));
        cache.put_with_ttl("b", 2, Duration::from_secs(30));
        cache.put_with_ttl("c", 3, Duration::from_secs(20));
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), Some(2));
        assert_eq!(cache.get(&"c"), Some(3));

        cache.put_with_ttl("b", 22, Duration::from_secs(30));
        assert_eq!(cache.get(&"b"), Some(22));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn remove_clear_and_purge() {
        let cache: TtlCache<&str, u32> = TtlCache::new(4, Duration::from_millis(20));
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.remove(&"a"), Some(1));
        assert_eq!(cache.len(), 1);
        std::thread::sleep(Duration::from_millis(35));
        assert_eq!(cache.purge_expired(), 1);
        cache.put("c", 3);
        cache.clear();
        assert!(cache.is_empty());
    }
}
