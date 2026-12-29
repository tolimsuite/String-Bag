use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;

pub trait KcpTransport: Send + Sync + 'static {
    fn try_send(&self, data: &[u8], addr: SocketAddr) -> io::Result<usize>;

    fn process_outgoing(&self, data: &[u8], _addr: SocketAddr) -> Vec<u8> {
        data.to_vec()
    }

    fn process_incoming(&self, data: &[u8], _addr: SocketAddr) -> Option<Vec<u8>> {
        Some(data.to_vec())
    }
}

pub async fn bind_udp_socket_pair<A: tokio::net::ToSocketAddrs>(
    addr: A,
) -> super::error::KcpTokioResult<(Arc<UdpSocket>, Arc<std::net::UdpSocket>)> {
    use super::error::KcpTokioError;

    let addrs: Vec<SocketAddr> = tokio::net::lookup_host(addr).await?.collect();
    let mut last_err = None;
    for addr in addrs {
        match bind_pair_at(addr) {
            Ok(pair) => return Ok(pair),
            Err(e) => last_err = Some(e),
        }
    }
    Err(match last_err {
        Some(e) => KcpTokioError::Io(e),
        None => KcpTokioError::ConnectionFailed("could not resolve address".to_string()),
    })
}

fn bind_pair_at(addr: SocketAddr) -> io::Result<(Arc<UdpSocket>, Arc<std::net::UdpSocket>)> {
    let std_socket = std::net::UdpSocket::bind(addr)?;
    std_socket.set_nonblocking(true)?;
    let send_socket = Arc::new(std_socket.try_clone()?);
    let socket = Arc::new(UdpSocket::from_std(std_socket)?);
    Ok((socket, send_socket))
}

pub struct KcpUdpTransport {
    send_socket: Arc<std::net::UdpSocket>,
}

impl KcpUdpTransport {
    pub fn new(send_socket: Arc<std::net::UdpSocket>) -> Self {
        Self { send_socket }
    }

    pub fn send_socket(&self) -> &Arc<std::net::UdpSocket> {
        &self.send_socket
    }
}

impl KcpTransport for KcpUdpTransport {
    fn try_send(&self, data: &[u8], addr: SocketAddr) -> io::Result<usize> {
        match self.send_socket.send_to(data, addr) {
            Ok(n) => Ok(n),

            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                log::debug!("KcpUdpTransport: send would block, KCP will retransmit");
                Err(io::Error::new(io::ErrorKind::WouldBlock, e.to_string()))
            }

            Err(ref e) if e.kind() == io::ErrorKind::ConnectionReset => {
                log::debug!(
                    "KcpUdpTransport: send reset by peer, KCP will retransmit: {}",
                    e
                );
                Err(io::Error::new(
                    io::ErrorKind::ConnectionReset,
                    e.to_string(),
                ))
            }
            Err(e) => Err(e),
        }
    }
}
