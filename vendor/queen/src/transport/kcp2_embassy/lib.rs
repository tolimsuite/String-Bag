#![allow(
    clippy::doc_markdown,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::let_and_return
)]

use crate::kcp::Clock;
use embassy_time::Instant;

pub mod config;
pub mod crypto;
mod session;

pub use config::EmbKcpConfig;
pub use crypto::EmbKcpCrypto;
pub use session::EmbKcpSession;

pub use embassy_executor;
pub use embassy_sync;
pub use static_cell;

pub struct EmbassyClock;

impl Clock for EmbassyClock {
    fn now_ms(&self) -> u32 {
        Instant::now().as_millis() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kcp::Clock;

    #[test]
    fn config_presets_and_builders() {
        let default = EmbKcpConfig::default();
        assert_eq!(default.mtu, 1400);
        assert_eq!(default.rcvwnd, 128);

        let built = EmbKcpConfig::new()
            .nodelay(true, 10, 2, true)
            .wndsize(64, 256)
            .mtu(1200)
            .timeout_ms(5_000);
        assert!(built.nodelay);
        assert_eq!(built.interval, 10);
        assert_eq!(built.sndwnd, 64);
        assert_eq!(built.rcvwnd, 256);
        assert_eq!(built.mtu, 1200);
        assert_eq!(built.timeout_ms, 5_000);

        assert_eq!(EmbKcpConfig::high_latency().mtu, 1400);
        assert_eq!(EmbKcpConfig::high_loss().rcvwnd, 256);
        assert_eq!(EmbKcpConfig::low_latency().interval, 10);
        assert_eq!(EmbKcpConfig::embedded_constrained().mtu, 512);
    }

    #[test]
    fn embassy_dependencies_are_linked() {
        let _ = core::any::type_name::<embassy_executor::Executor>();
        let _ = core::any::type_name::<
            embassy_sync::signal::Signal<embassy_sync::blocking_mutex::raw::NoopRawMutex, ()>,
        >();
        let _ = core::any::type_name::<static_cell::StaticCell<u8>>();
        let _ = core::any::type_name::<heapless::Vec<u8, 4>>();
    }

    #[test]
    fn noop_crypto_and_clock_work() {
        let crypto = ();
        let cipher = crypto.encrypt(7, b"plain").unwrap();
        assert_eq!(cipher, b"plain");
        assert_eq!(crypto.decrypt(&cipher).unwrap(), b"plain");
        assert_eq!(crypto.overhead(), 0);

        let clock = EmbassyClock;
        let _now = clock.now_ms();
        let _session_type = core::any::type_name::<EmbKcpSession<'static>>();
        assert!(core::mem::size_of::<EmbKcpSession<'static>>() > 0);
    }

    #[cfg(feature = "aead")]
    #[test]
    fn aead_crypto_roundtrip() {
        let key = [9u8; 32];
        let aes = crypto::Aes256GcmCrypto::new(&key);
        let encrypted = aes.encrypt(1, b"secret").unwrap();
        assert_eq!(aes.decrypt(&encrypted).unwrap(), b"secret");
        assert_eq!(aes.overhead(), 32);

        let chacha = crypto::ChaCha20Poly1305Crypto::new(&key);
        let encrypted = chacha.encrypt(1, b"secret").unwrap();
        assert_eq!(chacha.decrypt(&encrypted).unwrap(), b"secret");
    }
}
