use std::fmt::Debug;
use std::sync::Arc;

pub trait BufFactory: Clone + Default + Debug {
    type Buf: Clone + Debug + AsRef<[u8]>;

    type DgramBuf: AsRef<[u8]> + From<Vec<u8>>;

    fn buf_from_slice(buf: &[u8]) -> Self::Buf;

    fn dgram_buf_from_slice(buf: &[u8]) -> Self::DgramBuf;
}

pub trait BufSplit {
    fn split_at(&mut self, at: usize) -> Self;

    fn try_add_prefix(&mut self, _prefix: &[u8]) -> bool {
        false
    }
}

#[derive(Debug, Clone, Default)]
pub struct DefaultBufFactory;

#[derive(Debug, Clone, Default)]
pub struct DefaultBuf(Arc<[u8]>);

impl BufFactory for DefaultBufFactory {
    type Buf = DefaultBuf;
    type DgramBuf = Vec<u8>;

    fn buf_from_slice(buf: &[u8]) -> DefaultBuf {
        DefaultBuf(Arc::from(buf))
    }

    fn dgram_buf_from_slice(buf: &[u8]) -> Vec<u8> {
        buf.into()
    }
}

impl AsRef<[u8]> for DefaultBuf {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl BufSplit for bytes::Bytes {
    fn split_at(&mut self, at: usize) -> Self {
        self.split_off(at)
    }
}

impl BufSplit for bytes::BytesMut {
    fn split_at(&mut self, at: usize) -> Self {
        self.split_off(at)
    }
}
