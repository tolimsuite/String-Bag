use std::net::TcpStream;
use std::sync::Arc;

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, StreamOwned};

use crate::error::{Error, Result};

#[derive(Clone)]
pub struct TlsConfig {
    inner: Arc<ClientConfig>,
}

impl std::fmt::Debug for TlsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TlsConfig")
            .field("alpn", &self.inner.alpn_protocols)
            .finish()
    }
}

impl Default for TlsConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl TlsConfig {
    pub fn new() -> Self {
        let roots: rustls::RootCertStore = webpki_roots::TLS_SERVER_ROOTS.iter().cloned().collect();

        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("ring 加密提供者支持默认 TLS 版本")
            .with_root_certificates(roots)
            .with_no_client_auth();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Self {
            inner: Arc::new(config),
        }
    }

    pub fn from_config(config: ClientConfig) -> Self {
        Self {
            inner: Arc::new(config),
        }
    }

    pub fn inner(&self) -> Arc<ClientConfig> {
        Arc::clone(&self.inner)
    }
}

pub(crate) fn handshake(
    mut tcp: TcpStream,
    host: &str,
    tls: &TlsConfig,
) -> Result<StreamOwned<ClientConnection, TcpStream>> {
    let server_name = ServerName::try_from(host.to_string())
        .map_err(|e| Error::Tls(format!("非法服务器名 `{host}`: {e}")))?;
    let mut conn = ClientConnection::new(Arc::clone(&tls.inner), server_name)
        .map_err(|e| Error::Tls(format!("创建 TLS 会话失败: {e}")))?;
    while conn.is_handshaking() {
        conn.complete_io(&mut tcp)
            .map_err(|e| Error::Tls(format!("TLS 握手失败（{host}）: {e}")))?;
    }
    Ok(StreamOwned::new(conn, tcp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_http11_alpn_and_roots() {
        let tls = TlsConfig::new();
        let config = tls.inner();
        assert_eq!(config.alpn_protocols, vec![b"http/1.1".to_vec()]);
        assert!(!webpki_roots::TLS_SERVER_ROOTS.is_empty());
    }

    #[test]
    fn handshake_rejects_invalid_server_name() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let accept = std::thread::spawn(move || {
            let _ = listener.accept();
        });
        let tcp = TcpStream::connect(addr).unwrap();
        let tls = TlsConfig::new();
        let err = handshake(tcp, "bad name with spaces", &tls).unwrap_err();
        assert!(matches!(err, Error::Tls(_)));
        drop(accept);
    }
}
