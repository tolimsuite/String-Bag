use alloc::vec::Vec;

pub trait EmbKcpCrypto {
    fn encrypt(&self, conv: u32, plaintext: &[u8]) -> Option<Vec<u8>>;

    fn decrypt(&self, buf: &[u8]) -> Option<Vec<u8>>;

    fn overhead(&self) -> usize;
}

impl EmbKcpCrypto for () {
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

#[cfg(feature = "aead")]
mod aead_impl {
    use core::cell::Cell;

    use aes_gcm::aead::Aead;
    use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
    use alloc::vec::Vec;

    use super::EmbKcpCrypto;

    const NONCE_SIZE: usize = 12;
    const TAG_SIZE: usize = 16;
    const CONV_SIZE: usize = 4;

    const AEAD_OVERHEAD: usize = CONV_SIZE + NONCE_SIZE + TAG_SIZE;

    pub struct Aes256GcmCrypto {
        cipher: Aes256Gcm,
        nonce_counter: Cell<u64>,
    }

    impl Aes256GcmCrypto {
        pub fn new(key: &[u8; 32]) -> Self {
            let key = aes_gcm::Key::<Aes256Gcm>::from_slice(key);
            Self {
                cipher: Aes256Gcm::new(key),
                nonce_counter: Cell::new(0),
            }
        }
    }

    impl EmbKcpCrypto for Aes256GcmCrypto {
        fn encrypt(&self, conv: u32, plaintext: &[u8]) -> Option<Vec<u8>> {
            let counter = self.nonce_counter.get();
            let next = counter.wrapping_add(1);
            if next == 0 {
                log::error!("AES-256-GCM nonce counter overflow! Key may be compromised.");
                return None;
            }
            self.nonce_counter.set(next);
            let mut nonce_bytes = [0u8; NONCE_SIZE];
            nonce_bytes[..8].copy_from_slice(&counter.to_le_bytes());
            nonce_bytes[8..12].copy_from_slice(&conv.to_le_bytes());
            let nonce = Nonce::from_slice(&nonce_bytes);

            let mut ciphertext = match self.cipher.encrypt(nonce, plaintext) {
                Ok(ct) => ct,
                Err(e) => {
                    log::error!("AES-256-GCM encrypt failed: {:?}", e);
                    return None;
                }
            };

            if ciphertext.len() != plaintext.len() + TAG_SIZE {
                log::error!(
                    "AES-256-GCM ciphertext size mismatch: got {}, expected {}",
                    ciphertext.len(),
                    plaintext.len() + TAG_SIZE
                );
                return None;
            }

            let mut packet = Vec::with_capacity(CONV_SIZE + NONCE_SIZE + ciphertext.len());
            packet.extend_from_slice(&conv.to_le_bytes());
            packet.extend_from_slice(&nonce_bytes);
            packet.append(&mut ciphertext);

            Some(packet)
        }

        fn decrypt(&self, buf: &[u8]) -> Option<Vec<u8>> {
            if buf.len() < CONV_SIZE + NONCE_SIZE + TAG_SIZE {
                return None;
            }
            let nonce_bytes = &buf[CONV_SIZE..CONV_SIZE + NONCE_SIZE];
            let nonce = Nonce::from_slice(nonce_bytes);
            let ciphertext = &buf[CONV_SIZE + NONCE_SIZE..];

            self.cipher.decrypt(nonce, ciphertext).ok()
        }

        fn overhead(&self) -> usize {
            AEAD_OVERHEAD
        }
    }

    impl core::fmt::Debug for Aes256GcmCrypto {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_struct("Aes256GcmCrypto").finish_non_exhaustive()
        }
    }

    pub struct ChaCha20Poly1305Crypto {
        cipher: chacha20poly1305::ChaCha20Poly1305,
        nonce_counter: Cell<u64>,
    }

    impl ChaCha20Poly1305Crypto {
        pub fn new(key: &[u8; 32]) -> Self {
            use chacha20poly1305::KeyInit as _;
            let key = chacha20poly1305::Key::from_slice(key);
            Self {
                cipher: chacha20poly1305::ChaCha20Poly1305::new(key),
                nonce_counter: Cell::new(0),
            }
        }
    }

    impl EmbKcpCrypto for ChaCha20Poly1305Crypto {
        fn encrypt(&self, conv: u32, plaintext: &[u8]) -> Option<Vec<u8>> {
            let counter = self.nonce_counter.get();
            let next = counter.wrapping_add(1);
            if next == 0 {
                log::error!("ChaCha20-Poly1305 nonce counter overflow! Key may be compromised.");
                return None;
            }
            self.nonce_counter.set(next);
            let mut nonce_bytes = [0u8; NONCE_SIZE];
            nonce_bytes[..8].copy_from_slice(&counter.to_le_bytes());
            nonce_bytes[8..12].copy_from_slice(&conv.to_le_bytes());
            let nonce = chacha20poly1305::Nonce::from_slice(&nonce_bytes);

            let mut ciphertext = match self.cipher.encrypt(nonce, plaintext) {
                Ok(ct) => ct,
                Err(e) => {
                    log::error!("ChaCha20-Poly1305 encrypt failed: {:?}", e);
                    return None;
                }
            };

            let mut packet = Vec::with_capacity(CONV_SIZE + NONCE_SIZE + ciphertext.len());
            packet.extend_from_slice(&conv.to_le_bytes());
            packet.extend_from_slice(&nonce_bytes);
            packet.append(&mut ciphertext);

            Some(packet)
        }

        fn decrypt(&self, buf: &[u8]) -> Option<Vec<u8>> {
            if buf.len() < CONV_SIZE + NONCE_SIZE + TAG_SIZE {
                return None;
            }
            let nonce_bytes = &buf[CONV_SIZE..CONV_SIZE + NONCE_SIZE];
            let nonce = chacha20poly1305::Nonce::from_slice(nonce_bytes);
            let ciphertext = &buf[CONV_SIZE + NONCE_SIZE..];

            self.cipher.decrypt(nonce, ciphertext).ok()
        }

        fn overhead(&self) -> usize {
            AEAD_OVERHEAD
        }
    }

    impl core::fmt::Debug for ChaCha20Poly1305Crypto {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_struct("ChaCha20Poly1305Crypto")
                .finish_non_exhaustive()
        }
    }
}

#[cfg(feature = "aead")]
pub use aead_impl::{Aes256GcmCrypto, ChaCha20Poly1305Crypto};
