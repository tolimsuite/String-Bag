






























































use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dashmap::DashMap;
use tokio::net::UdpSocket;
use tokio::sync::{Mutex as TokioMutex, mpsc};
use tokio::task::JoinHandle;
use webrtc_dtls::conn::DTLSConn;
use webrtc_util::conn::{Conn as UtilConn, Listener as UtilListener};

pub use webrtc_dtls::cipher_suite::CipherSuiteId;
pub use webrtc_dtls::config::{ClientAuthType, Config as DtlsRawConfig, ExtendedMasterSecretType};
pub use webrtc_dtls::crypto::Certificate as DtlsCertificate;

use super::KcpTransport;











pub const DEFAULT_DTLS_OVERHEAD: usize = 64;


const DEFAULT_HANDSHAKE_TIMEOUT_SECS: u64 = 10;


const DEFAULT_SEND_QUEUE_SIZE: usize = 256;


const DEFAULT_RECV_BUF_SIZE: usize = 4096;


const DEFAULT_MAX_DTLS_SESSIONS: usize = 1024;





#[derive(Clone)]
pub struct DtlsConfig {

    pub inner: DtlsRawConfig,

    pub handshake_timeout: Duration,

    pub overhead: usize,

    pub send_queue_size: usize,

    pub recv_buf_size: usize,

    pub max_sessions: usize,
}

impl Default for DtlsConfig {
    fn default() -> Self {
        Self {
            inner: DtlsRawConfig::default(),
            handshake_timeout: Duration::from_secs(DEFAULT_HANDSHAKE_TIMEOUT_SECS),
            overhead: DEFAULT_DTLS_OVERHEAD,
            send_queue_size: DEFAULT_SEND_QUEUE_SIZE,
            recv_buf_size: DEFAULT_RECV_BUF_SIZE,
            max_sessions: DEFAULT_MAX_DTLS_SESSIONS,
        }
    }
}

impl DtlsConfig {



    pub fn client_psk(psk: &[u8], identity_hint: impl Into<Vec<u8>>) -> Self {
        let psk_clone = psk.to_owned();
        let inner = DtlsRawConfig {
            psk: Some(Arc::new(move |_hint: &[u8]| Ok(psk_clone.clone()))),
            psk_identity_hint: Some(identity_hint.into()),
            cipher_suites: vec![CipherSuiteId::Tls_Psk_With_Aes_128_Ccm_8],
            extended_master_secret: ExtendedMasterSecretType::Require,
            ..DtlsRawConfig::default()
        };
        Self {
            inner,
            ..Self::default()
        }
    }


    pub fn server_psk(psk: &[u8], identity_hint: impl Into<Vec<u8>>) -> Self {
        let psk_clone = psk.to_owned();
        let inner = DtlsRawConfig {
            psk: Some(Arc::new(move |_hint: &[u8]| Ok(psk_clone.clone()))),
            psk_identity_hint: Some(identity_hint.into()),
            cipher_suites: vec![CipherSuiteId::Tls_Psk_With_Aes_128_Ccm_8],
            extended_master_secret: ExtendedMasterSecretType::Require,
            ..DtlsRawConfig::default()
        };
        Self {
            inner,
            ..Self::default()
        }
    }


    pub fn handshake_timeout(mut self, t: Duration) -> Self {
        self.handshake_timeout = t;
        self
    }


    pub fn overhead(mut self, n: usize) -> Self {
        self.overhead = n;
        self
    }


    pub fn send_queue_size(mut self, n: usize) -> Self {
        self.send_queue_size = n.max(1);
        self
    }


    pub fn recv_buf_size(mut self, n: usize) -> Self {
        self.recv_buf_size = n.max(512);
        self
    }


    pub fn max_sessions(mut self, n: usize) -> Self {
        self.max_sessions = n.max(1);
        self
    }
}

impl std::fmt::Debug for DtlsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DtlsConfig")
            .field("handshake_timeout", &self.handshake_timeout)
            .field("overhead", &self.overhead)
            .field("send_queue_size", &self.send_queue_size)
            .field("recv_buf_size", &self.recv_buf_size)
            .field("max_sessions", &self.max_sessions)
            .field("cipher_suites", &self.inner.cipher_suites)
            .finish()
    }
}







pub struct DtlsClientTransport {
    send_tx: mpsc::Sender<Vec<u8>>,
    decrypted_rx: TokioMutex<mpsc::Receiver<Vec<u8>>>,
    local_addr: SocketAddr,
    remote_addr: SocketAddr,
    overhead: usize,
    closed: Arc<AtomicBool>,
    send_task: JoinHandle<()>,
    recv_task: JoinHandle<()>,
}

impl DtlsClientTransport {

    pub async fn connect(remote: &str, config: DtlsConfig) -> io::Result<Self> {
        let remote_addr: SocketAddr = remote.parse().map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid remote addr `{}`: {}", remote, e),
            )
        })?;
        let socket = UdpSocket::bind("0.0.0.0:0").await?;
        socket.connect(remote_addr).await?;
        Self::from_socket(socket, remote_addr, config).await
    }


    pub async fn from_socket(
        socket: UdpSocket,
        remote_addr: SocketAddr,
        config: DtlsConfig,
    ) -> io::Result<Self> {
        let local_addr = socket.local_addr()?;
        let socket_arc: Arc<dyn UtilConn + Send + Sync> = Arc::new(socket);

        let DtlsConfig {
            inner,
            handshake_timeout,
            overhead,
            send_queue_size,
            recv_buf_size,
            max_sessions: _,
        } = config;

        let conn = tokio::time::timeout(
            handshake_timeout,
            DTLSConn::new(socket_arc, inner, true, None),
        )
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "DTLS handshake timeout"))?
        .map_err(|e| io::Error::other(format!("DTLS handshake failed: {}", e)))?;

        let conn: Arc<dyn UtilConn + Send + Sync> = Arc::new(conn);
        let (send_tx, send_rx) = mpsc::channel::<Vec<u8>>(send_queue_size);
        let (decrypted_tx, decrypted_rx) = mpsc::channel::<Vec<u8>>(send_queue_size);
        let closed = Arc::new(AtomicBool::new(false));

        let send_task = spawn_writer_task(conn.clone(), send_rx, closed.clone(), remote_addr);
        let recv_task = spawn_reader_task(
            conn,
            decrypted_tx,
            closed.clone(),
            remote_addr,
            recv_buf_size,
        );

        Ok(Self {
            send_tx,
            decrypted_rx: TokioMutex::new(decrypted_rx),
            local_addr,
            remote_addr,
            overhead,
            closed,
            send_task,
            recv_task,
        })
    }

    pub fn remote_addr(&self) -> SocketAddr {
        self.remote_addr
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}

impl Drop for DtlsClientTransport {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        self.send_task.abort();
        self.recv_task.abort();
    }
}

impl KcpTransport for DtlsClientTransport {
    fn try_send(&self, buf: &[u8]) -> io::Result<usize> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(io::Error::new(io::ErrorKind::NotConnected, "DTLS conn closed"));
        }
        match self.send_tx.try_send(buf.to_vec()) {
            Ok(()) => Ok(buf.len()),
            Err(mpsc::error::TrySendError::Full(_)) => Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "DTLS send queue full",
            )),
            Err(mpsc::error::TrySendError::Closed(_)) => Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "DTLS conn closed",
            )),
        }
    }

    fn try_send_to(&self, buf: &[u8], target: SocketAddr) -> io::Result<usize> {
        if target != self.remote_addr {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "DtlsClientTransport: target {} differs from remote {}",
                    target, self.remote_addr
                ),
            ));
        }
        self.try_send(buf)
    }

    fn recv<'a>(
        &'a self,
        buf: &'a mut [u8],
    ) -> Pin<Box<dyn Future<Output = io::Result<usize>> + Send + 'a>> {
        Box::pin(async move {
            let mut rx = self.decrypted_rx.lock().await;
            match rx.recv().await {
                Some(data) => {
                    if data.len() > buf.len() {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!(
                                "DTLS recv buffer too small: {} bytes needed, {} available",
                                data.len(),
                                buf.len()
                            ),
                        ));
                    }
                    buf[..data.len()].copy_from_slice(&data);
                    Ok(data.len())
                }
                None => Err(io::Error::new(
                    io::ErrorKind::NotConnected,
                    "DTLS recv channel closed",
                )),
            }
        })
    }

    fn recv_from<'a>(
        &'a self,
        buf: &'a mut [u8],
    ) -> Pin<Box<dyn Future<Output = io::Result<(usize, SocketAddr)>> + Send + 'a>> {
        let remote = self.remote_addr;
        Box::pin(async move {
            let n = self.recv(buf).await?;
            Ok((n, remote))
        })
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.local_addr)
    }

    fn overhead(&self) -> usize {
        self.overhead
    }
}



struct DtlsSession {
    send_tx: mpsc::Sender<Vec<u8>>,
    send_task: JoinHandle<()>,
    recv_task: JoinHandle<()>,
}

impl Drop for DtlsSession {
    fn drop(&mut self) {
        self.send_task.abort();
        self.recv_task.abort();
    }
}





pub struct DtlsServerTransport {
    sessions: Arc<DashMap<SocketAddr, Arc<DtlsSession>>>,
    decrypted_rx: TokioMutex<mpsc::Receiver<(Vec<u8>, SocketAddr)>>,
    local_addr: SocketAddr,
    overhead: usize,
    closed: Arc<AtomicBool>,
    accept_task: JoinHandle<()>,
}

impl DtlsServerTransport {

    pub async fn bind(addr: &str, config: DtlsConfig) -> io::Result<Self> {
        let local: SocketAddr = addr.parse().map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid bind addr `{}`: {}", addr, e),
            )
        })?;

        let DtlsConfig {
            inner,
            handshake_timeout,
            overhead,
            send_queue_size,
            recv_buf_size,
            max_sessions,
        } = config;

        let raw_listener = webrtc_dtls::listener::listen(local, inner)
            .await
            .map_err(|e| io::Error::other(format!("DTLS listen failed: {}", e)))?;

        let listener: Arc<dyn UtilListener + Send + Sync> = Arc::new(raw_listener);

        let local_addr = listener
            .addr()
            .await
            .map_err(|e| io::Error::other(format!("listener.addr failed: {}", e)))?;

        let sessions: Arc<DashMap<SocketAddr, Arc<DtlsSession>>> = Arc::new(DashMap::new());
        let (decrypted_tx, decrypted_rx) =
            mpsc::channel::<(Vec<u8>, SocketAddr)>(send_queue_size);
        let closed = Arc::new(AtomicBool::new(false));

        let accept_task = {
            let sessions = sessions.clone();
            let closed = closed.clone();
            let listener = listener;
            tokio::spawn(async move {
                run_accept_loop(
                    listener,
                    sessions,
                    decrypted_tx,
                    closed,
                    handshake_timeout,
                    send_queue_size,
                    recv_buf_size,
                    max_sessions,
                )
                .await;
            })
        };

        Ok(Self {
            sessions,
            decrypted_rx: TokioMutex::new(decrypted_rx),
            local_addr,
            overhead,
            closed,
            accept_task,
        })
    }


    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }


    pub fn close_session(&self, peer: SocketAddr) -> bool {
        self.sessions.remove(&peer).is_some()
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}

impl Drop for DtlsServerTransport {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        self.accept_task.abort();
        self.sessions.clear();
    }
}

impl KcpTransport for DtlsServerTransport {
    fn try_send(&self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "DtlsServerTransport: use try_send_to with peer address",
        ))
    }

    fn try_send_to(&self, buf: &[u8], target: SocketAddr) -> io::Result<usize> {
        let session = self
            .sessions
            .get(&target)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotConnected,
                    format!("DTLS session not found for peer {}", target),
                )
            })?
            .value()
            .clone();

        match session.send_tx.try_send(buf.to_vec()) {
            Ok(()) => Ok(buf.len()),
            Err(mpsc::error::TrySendError::Full(_)) => Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "DTLS session send queue full",
            )),
            Err(mpsc::error::TrySendError::Closed(_)) => {
                self.sessions.remove(&target);
                Err(io::Error::new(
                    io::ErrorKind::NotConnected,
                    "DTLS session closed",
                ))
            }
        }
    }

    fn recv<'a>(
        &'a self,
        _buf: &'a mut [u8],
    ) -> Pin<Box<dyn Future<Output = io::Result<usize>> + Send + 'a>> {
        Box::pin(async move {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "DtlsServerTransport: use recv_from",
            ))
        })
    }

    fn recv_from<'a>(
        &'a self,
        buf: &'a mut [u8],
    ) -> Pin<Box<dyn Future<Output = io::Result<(usize, SocketAddr)>> + Send + 'a>> {
        Box::pin(async move {
            let mut rx = self.decrypted_rx.lock().await;
            match rx.recv().await {
                Some((data, peer)) => {
                    if data.len() > buf.len() {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!(
                                "DTLS recv buffer too small: {} bytes needed, {} available",
                                data.len(),
                                buf.len()
                            ),
                        ));
                    }
                    buf[..data.len()].copy_from_slice(&data);
                    Ok((data.len(), peer))
                }
                None => Err(io::Error::new(
                    io::ErrorKind::NotConnected,
                    "DTLS server closed",
                )),
            }
        })
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.local_addr)
    }

    fn overhead(&self) -> usize {
        self.overhead
    }
}



fn spawn_writer_task(
    conn: Arc<dyn UtilConn + Send + Sync>,
    mut send_rx: mpsc::Receiver<Vec<u8>>,
    closed: Arc<AtomicBool>,
    peer: SocketAddr,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(buf) = send_rx.recv().await {
            if closed.load(Ordering::SeqCst) {
                break;
            }
            if let Err(e) = conn.send(&buf).await {
                log::warn!("DTLS send error to {}: {}", peer, e);
                closed.store(true, Ordering::SeqCst);
                break;
            }
        }
    })
}

fn spawn_reader_task(
    conn: Arc<dyn UtilConn + Send + Sync>,
    decrypted_tx: mpsc::Sender<Vec<u8>>,
    closed: Arc<AtomicBool>,
    peer: SocketAddr,
    buf_size: usize,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut buf = vec![0u8; buf_size];
        loop {
            if closed.load(Ordering::SeqCst) {
                break;
            }
            match conn.recv(&mut buf).await {
                Ok(n) => {
                    if decrypted_tx.send(buf[..n].to_vec()).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    log::warn!("DTLS recv error from {}: {}", peer, e);
                    closed.store(true, Ordering::SeqCst);
                    break;
                }
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
async fn run_accept_loop(
    listener: Arc<dyn UtilListener + Send + Sync>,
    sessions: Arc<DashMap<SocketAddr, Arc<DtlsSession>>>,
    decrypted_tx: mpsc::Sender<(Vec<u8>, SocketAddr)>,
    closed: Arc<AtomicBool>,
    handshake_timeout: Duration,
    send_queue_size: usize,
    recv_buf_size: usize,
    max_sessions: usize,
) {
    while !closed.load(Ordering::SeqCst) {

        if sessions.len() >= max_sessions {
            let accept_fut = listener.accept();
            let result = tokio::time::timeout(
                Duration::from_secs(1),
                accept_fut,
            )
            .await;
            match result {
                Ok(Ok((_conn, peer))) => {
                    log::warn!(
                        "DTLS max sessions ({}) reached, rejecting connection from {}",
                        max_sessions,
                        peer
                    );
                }
                Ok(Err(e)) => {
                    log::warn!("DTLS accept error: {}", e);
                }
                Err(_) => {

                }
            }
            continue;
        }

        let accept_fut = listener.accept();
        let result = tokio::time::timeout(handshake_timeout, accept_fut).await;
        match result {
            Ok(Ok((conn, peer))) => {
                let (send_tx, send_rx) = mpsc::channel::<Vec<u8>>(send_queue_size);
                let session_closed = Arc::new(AtomicBool::new(false));

                let send_task = spawn_writer_task(conn.clone(), send_rx, session_closed.clone(), peer);

                let decrypted_tx_clone = decrypted_tx.clone();
                let sessions_for_cleanup = sessions.clone();
                let session_closed_recv = session_closed.clone();
                let recv_task = tokio::spawn(async move {
                    let mut buf = vec![0u8; recv_buf_size];
                    loop {
                        if session_closed_recv.load(Ordering::SeqCst) {
                            break;
                        }
                        match conn.recv(&mut buf).await {
                            Ok(n) => {
                                let pt = buf[..n].to_vec();
                                if decrypted_tx_clone.send((pt, peer)).await.is_err() {
                                    break;
                                }
                            }
                            Err(e) => {
                                log::warn!("DTLS server recv error from {}: {}", peer, e);
                                break;
                            }
                        }
                    }
                    session_closed_recv.store(true, Ordering::SeqCst);
                    sessions_for_cleanup.remove(&peer);
                });

                sessions.insert(
                    peer,
                    Arc::new(DtlsSession {
                        send_tx,
                        send_task,
                        recv_task,
                    }),
                );
                log::info!("DTLS handshake completed: peer={}", peer);
            }
            Ok(Err(e)) => {
                log::warn!("DTLS accept error: {}", e);
            }
            Err(_) => {

                log::trace!("DTLS accept timeout, retrying");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dtls_config_psk_client() {
        let cfg = DtlsConfig::client_psk(b"secret", "kcp2");
        assert!(!cfg.inner.cipher_suites.is_empty());
        assert!(cfg.inner.psk.is_some());
        assert_eq!(cfg.overhead, DEFAULT_DTLS_OVERHEAD);
    }

    #[test]
    fn test_dtls_config_psk_server() {
        let cfg = DtlsConfig::server_psk(b"secret", "kcp2");
        assert!(cfg.inner.psk.is_some());
    }

    #[test]
    fn test_dtls_config_builder() {
        let cfg = DtlsConfig::client_psk(b"secret", "kcp2")
            .handshake_timeout(Duration::from_secs(3))
            .overhead(40)
            .send_queue_size(128)
            .recv_buf_size(2048);
        assert_eq!(cfg.handshake_timeout, Duration::from_secs(3));
        assert_eq!(cfg.overhead, 40);
        assert_eq!(cfg.send_queue_size, 128);
        assert_eq!(cfg.recv_buf_size, 2048);
    }

    fn find_free_addr() -> String {
        let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = sock.local_addr().unwrap();
        drop(sock);
        format!("127.0.0.1:{}", addr.port())
    }

    #[tokio::test]
    async fn test_dtls_handshake_psk() {
        let server_addr = find_free_addr();

        let server_cfg = DtlsConfig::server_psk(b"shared-secret", "kcp2")
            .handshake_timeout(Duration::from_secs(5));
        let server = DtlsServerTransport::bind(&server_addr, server_cfg)
            .await
            .expect("server bind");
        let server_addr_resolved = server.local_addr().unwrap();

        assert_eq!(server.overhead(), DEFAULT_DTLS_OVERHEAD, "server overhead");
        assert!(!server.is_closed(), "server not closed initially");
        assert_eq!(server.session_count(), 0, "initial session count");
        assert!(server.local_addr().is_ok(), "server has local addr");

        let server = Arc::new(server);

        let client_cfg = DtlsConfig::client_psk(b"shared-secret", "kcp2")
            .handshake_timeout(Duration::from_secs(5));
        let client = DtlsClientTransport::connect(&server_addr_resolved.to_string(), client_cfg)
            .await
            .expect("client handshake");

        assert_eq!(client.overhead(), DEFAULT_DTLS_OVERHEAD, "client overhead");
        assert!(!client.is_closed(), "client not closed initially");
        assert_eq!(client.remote_addr(), server_addr_resolved, "client remote addr");
        assert!(client.local_addr().is_ok(), "client has local addr");


        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if server.session_count() == 1 {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("server should have accepted session within 5s");
        assert_eq!(server.session_count(), 1, "session count after client connect");


        let payload = b"hello dtls";
        client.try_send(payload).expect("client try_send");

        let mut buf = vec![0u8; 4096];
        let recv_result = tokio::time::timeout(
            Duration::from_secs(3),
            server.recv_from(&mut buf),
        )
        .await
        .expect("server recv_from timeout")
        .expect("server recv_from error");

        let (n, peer) = recv_result;
        assert_eq!(&buf[..n], payload);


        let pong = b"pong";
        server.try_send_to(pong, peer).expect("server try_send_to");
        let mut cbuf = vec![0u8; 4096];
        let n = tokio::time::timeout(Duration::from_secs(3), client.recv(&mut cbuf))
            .await
            .expect("client recv timeout")
            .expect("client recv error");
        assert_eq!(&cbuf[..n], pong);


        assert!(server.close_session(peer), "close_session should succeed");
        assert!(!server.close_session(peer), "close_session on closed session should return false");
        assert_eq!(server.session_count(), 0, "session count after close");
    }
}
