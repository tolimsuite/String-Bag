use bytes::BytesMut;
use crossbeam_queue::ArrayQueue;

pub(crate) struct BufferPool {
    pool: ArrayQueue<BytesMut>,
    buf_size: usize,
}

impl BufferPool {
    pub fn new(capacity: usize, buf_size: usize) -> Self {
        let pool = ArrayQueue::new(capacity);

        Self { pool, buf_size }
    }

    pub fn get(&self) -> BytesMut {
        self.pool
            .pop()
            .unwrap_or_else(|| BytesMut::zeroed(self.buf_size))
    }

    pub fn put(&self, buf: BytesMut) {
        let _ = self.pool.push(buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_pool_reuse() {
        let pool = BufferPool::new(4, 1024);

        let mut bufs = Vec::new();
        for _ in 0..4 {
            let buf = pool.get();
            assert_eq!(buf.capacity(), 1024);
            bufs.push(buf);
        }

        let fallback = pool.get();
        assert_eq!(fallback.capacity(), 1024);

        pool.put(bufs.pop().unwrap());

        let reused = pool.get();
        assert_eq!(reused.capacity(), 1024);

        for buf in bufs {
            pool.put(buf);
        }
        pool.put(reused);

        pool.put(BytesMut::zeroed(1024));
    }
}
