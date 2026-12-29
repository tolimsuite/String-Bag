#![allow(clippy::module_name_repetitions)]

use std::sync::Arc;

#[cfg(feature = "aead")]
mod aead;

#[cfg(feature = "aead")]
pub use self::aead::{Aes256GcmCrypto, ChaCha20Poly1305Crypto};

pub trait KcpCrypto: Send + Sync {
    fn encrypt(&self, conv: u32, plaintext: &[u8]) -> Option<Vec<u8>>;

    fn decrypt(&self, buf: &[u8]) -> Option<Vec<u8>>;

    fn overhead(&self) -> usize;
}

impl KcpCrypto for () {
    fn encrypt(&self, _conv: u32, plaintext: &[u8]) -> Option<Vec<u8>> {
        Some(plaintext.to_vec())
    }

    fn decrypt(&self, buf: &[u8]) -> Option<Vec<u8>> {
        Some(buf.to_vec())
    }

    fn overhead(&self) -> usize {
        0
    }
}

impl<T: KcpCrypto + ?Sized> KcpCrypto for Arc<T> {
    fn encrypt(&self, conv: u32, plaintext: &[u8]) -> Option<Vec<u8>> {
        (**self).encrypt(conv, plaintext)
    }

    fn decrypt(&self, buf: &[u8]) -> Option<Vec<u8>> {
        (**self).decrypt(buf)
    }

    fn overhead(&self) -> usize {
        (**self).overhead()
    }
}
