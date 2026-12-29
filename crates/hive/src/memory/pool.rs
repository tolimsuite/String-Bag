use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferPoolStats {
    pub acquired: u64,

    pub reused: u64,

    pub allocated: u64,

    pub idle: usize,
}

#[derive(Debug)]
struct BufferPoolInner {
    buffer_capacity: usize,
    max_pooled: usize,
    idle: Mutex<Vec<Vec<u8>>>,
    acquired: AtomicU64,
    reused: AtomicU64,
    allocated: AtomicU64,
}

#[derive(Debug, Clone)]
pub struct BufferPool {
    inner: Arc<BufferPoolInner>,
}

impl BufferPool {
    pub fn new(buffer_capacity: usize, max_pooled: usize) -> Self {
        Self {
            inner: Arc::new(BufferPoolInner {
                buffer_capacity,
                max_pooled,
                idle: Mutex::new(Vec::with_capacity(max_pooled.min(1024))),
                acquired: AtomicU64::new(0),
                reused: AtomicU64::new(0),
                allocated: AtomicU64::new(0),
            }),
        }
    }

    pub fn acquire(&self) -> PooledBuffer {
        self.inner.acquired.fetch_add(1, Ordering::Relaxed);
        let popped = {
            let mut idle = self.inner.idle.lock().unwrap_or_else(|e| e.into_inner());
            idle.pop()
        };
        let buf = match popped {
            Some(buf) => {
                self.inner.reused.fetch_add(1, Ordering::Relaxed);
                buf
            }
            None => {
                self.inner.allocated.fetch_add(1, Ordering::Relaxed);
                Vec::with_capacity(self.inner.buffer_capacity)
            }
        };
        PooledBuffer {
            buf: Some(buf),
            pool: Arc::clone(&self.inner),
        }
    }

    pub fn stats(&self) -> BufferPoolStats {
        let idle = self
            .inner
            .idle
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .len();
        BufferPoolStats {
            acquired: self.inner.acquired.load(Ordering::Relaxed),
            reused: self.inner.reused.load(Ordering::Relaxed),
            allocated: self.inner.allocated.load(Ordering::Relaxed),
            idle,
        }
    }

    pub fn idle_len(&self) -> usize {
        self.inner
            .idle
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .len()
    }
}

#[derive(Debug)]
pub struct PooledBuffer {
    buf: Option<Vec<u8>>,
    pool: Arc<BufferPoolInner>,
}

impl PooledBuffer {
    pub fn standard_capacity(&self) -> usize {
        self.pool.buffer_capacity
    }

    pub fn len(&self) -> usize {
        self.buf.as_ref().map_or(0, Vec::len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn capacity(&self) -> usize {
        self.buf.as_ref().map_or(0, Vec::capacity)
    }

    pub fn into_vec(mut self) -> Vec<u8> {
        self.buf.take().unwrap_or_default()
    }
}

impl Deref for PooledBuffer {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        self.buf.as_ref().expect("PooledBuffer 已归还")
    }
}

impl DerefMut for PooledBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.buf.as_mut().expect("PooledBuffer 已归还")
    }
}

impl Drop for PooledBuffer {
    fn drop(&mut self) {
        if let Some(mut buf) = self.buf.take() {
            buf.clear();

            let max_keep = self.pool.buffer_capacity.saturating_mul(2);
            if buf.capacity() <= max_keep {
                let mut idle = self.pool.idle.lock().unwrap_or_else(|e| e.into_inner());
                if idle.len() < self.pool.max_pooled {
                    idle.push(buf);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_buffers_and_tracks_stats() {
        let pool = BufferPool::new(4096, 2);
        {
            let mut a = pool.acquire();
            assert_eq!(a.capacity(), 4096);
            a.extend_from_slice(b"hello");
            assert_eq!(&a[..], b"hello");
        }
        let stats = pool.stats();
        assert_eq!(stats.acquired, 1);
        assert_eq!(stats.allocated, 1);
        assert_eq!(stats.reused, 0);
        assert_eq!(stats.idle, 1);

        let b = pool.acquire();
        assert_eq!(b.len(), 0, "归还时应被清空");
        assert_eq!(b.capacity(), 4096);
        assert_eq!(pool.stats().reused, 1);
        assert_eq!(pool.stats().allocated, 1);
    }

    #[test]
    fn respects_max_pooled() {
        let pool = BufferPool::new(1024, 2);
        let bufs: Vec<_> = (0..5).map(|_| pool.acquire()).collect();
        drop(bufs);
        assert_eq!(pool.idle_len(), 2);
        assert_eq!(pool.stats().acquired, 5);
        assert_eq!(pool.stats().allocated, 5);
    }

    #[test]
    fn oversized_buffers_are_not_pooled() {
        let pool = BufferPool::new(64, 4);
        {
            let mut big = pool.acquire();
            big.reserve(8192);
        }
        assert_eq!(pool.idle_len(), 0);
    }

    #[test]
    fn into_vec_detaches_from_pool() {
        let pool = BufferPool::new(128, 2);
        let mut b = pool.acquire();
        b.extend_from_slice(b"abc");
        let v = b.into_vec();
        assert_eq!(v, b"abc");
        assert_eq!(pool.idle_len(), 0);
    }
}
