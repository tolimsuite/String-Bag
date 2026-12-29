#![allow(
    clippy::module_name_repetitions,
    clippy::cast_possible_truncation,
    clippy::cast_lossless,
    clippy::doc_markdown,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    clippy::similar_names,
    clippy::uninlined_format_args,
    clippy::wildcard_imports,
    clippy::ignored_unit_patterns,
    clippy::unnested_or_patterns,
    clippy::semicolon_if_nothing_returned,
    clippy::let_and_return,
    clippy::single_match_else,
    clippy::needless_continue,
    clippy::unused_async
)]

pub use crate::kcp::{Clock, Kcp, KcpError, KcpOutput, Result, Segment, SendHandle, current};
pub use futures_util;

pub mod crypto;
pub mod transport;

mod async_kcp;
mod buffer_pool;
mod config;
mod connection;
mod connector;
mod conv_generator;
mod listener;
mod reaper;

pub use async_kcp::AsyncKcp;
pub use config::KcpConfig;
pub use connection::KcpConnection;
pub use connector::{KcpConnector, KcpSession};
pub use conv_generator::ConvGenerator;
pub use listener::KcpListener;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn futures_util_is_linked() {
        let _ = core::any::type_name::<futures_util::future::Ready<()>>();
    }

    #[tokio::test]
    async fn loopback_connector_listener_send_recv() {
        let listener = KcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let connector = KcpConnector::new(&addr)
            .unwrap()
            .conv(0x2468)
            .timeout(Duration::ZERO);
        let session = connector.connect().await.unwrap();
        let client = session.connection().clone();

        let (send_result, accept_result) = tokio::join!(
            client.send(b"hello kcp2 std loopback"),
            tokio::time::timeout(Duration::from_secs(3), listener.accept())
        );
        assert_eq!(send_result.unwrap(), 23);
        let (server, peer) = accept_result
            .expect("accept timed out")
            .expect("accept failed");
        assert_eq!(server.conv(), 0x2468);
        assert!(peer.ip().is_loopback());
        assert_ne!(peer.port(), 0);

        let mut buf = [0u8; 128];
        let n = tokio::time::timeout(Duration::from_secs(3), server.recv(&mut buf))
            .await
            .expect("server recv timed out")
            .unwrap();
        assert_eq!(&buf[..n], b"hello kcp2 std loopback");

        server.send(b"pong").await.unwrap();
        let n = tokio::time::timeout(Duration::from_secs(3), client.recv(&mut buf))
            .await
            .expect("client recv timed out")
            .unwrap();
        assert_eq!(&buf[..n], b"pong");
        session.close().await;
    }
}
