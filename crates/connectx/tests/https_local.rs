use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use connectx::{Client, ClientConfig, PoolConfig, TlsConfig};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    #[allow(deprecated)]
    {
        Arc::new(rustls::crypto::ring::default_provider())
    }
}

#[test]
fn https_handshake_keep_alive_and_pooling_work_end_to_end() {
    let certified = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let cert_der = certified.cert.der().clone();
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        certified.signing_key.serialize_der(),
    ));

    let server_config = ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert_der.clone()], key_der)
        .unwrap();
    let server_config = Arc::new(server_config);

    let mut roots = rustls::RootCertStore::empty();
    roots.add(cert_der).unwrap();
    let mut client_config = rustls::ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    client_config.alpn_protocols = vec![b"http/1.1".to_vec()];
    let tls = TlsConfig::from_config(client_config);

    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();

    thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(tcp) = incoming else { break };
            let cfg = Arc::clone(&server_config);
            thread::spawn(move || {
                let Ok(conn) = ServerConnection::new(cfg) else {
                    return;
                };
                let mut tls = StreamOwned::new(conn, tcp);
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 4096];
                loop {
                    let head_end = loop {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            break Some(pos + 4);
                        }
                        match tls.read(&mut tmp) {
                            Ok(0) | Err(_) => break None,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    };
                    let Some(head_end) = head_end else {
                        return;
                    };
                    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
                    buf.drain(..head_end);
                    let body = if head.starts_with("GET /secure ") {
                        b"secure-hello".as_slice()
                    } else {
                        b"other".as_slice()
                    };
                    let response =
                        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
                    if tls.write_all(response.as_bytes()).is_err()
                        || tls.write_all(body).is_err()
                        || tls.flush().is_err()
                    {
                        return;
                    }
                }
            });
        }
    });

    let config = ClientConfig {
        pool: PoolConfig {
            tls: Some(tls),
            ..PoolConfig::default()
        },
        ..ClientConfig::default()
    };
    let client = Client::with_config(config);
    let url = format!("https://localhost:{}/secure", addr.port());

    let first = client.get(&url).unwrap();
    assert_eq!(first.status, 200);
    assert_eq!(first.body, b"secure-hello");

    let second = client.get(&url).unwrap();
    assert_eq!(second.status, 200);
    assert_eq!(second.body, b"secure-hello");
    assert!(second.reused_connection, "TLS 连接应被连接池复用");

    let stats = client.pool().stats();
    assert_eq!(stats.created, 1);
    assert_eq!(stats.hits, 1);
}

#[test]
fn https_rejects_untrusted_certificate() {
    let certified = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let cert_der = certified.cert.der().clone();
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        certified.signing_key.serialize_der(),
    ));
    let server_config = ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)
        .unwrap();
    let server_config = Arc::new(server_config);

    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        if let Ok((tcp, _)) = listener.accept() {
            let cfg = Arc::clone(&server_config);
            thread::spawn(move || {
                if let Ok(conn) = ServerConnection::new(cfg) {
                    let mut tls = StreamOwned::new(conn, tcp);
                    let mut tmp = [0u8; 1024];
                    let _ = tls.read(&mut tmp);
                }
            });
        }
    });

    let client = Client::with_config(ClientConfig {
        pool: PoolConfig {
            connect_timeout: std::time::Duration::from_secs(2),
            ..PoolConfig::default()
        },
        ..ClientConfig::default()
    });
    let url = format!("https://localhost:{}/secure", addr.port());
    let err = client.get(&url).unwrap_err();
    assert!(
        matches!(err, connectx::Error::Tls(_)),
        "应因证书不受信任而失败: {err:?}"
    );
}
