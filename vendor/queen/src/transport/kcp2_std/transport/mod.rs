use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;

use tokio::net::UdpSocket;

type RecvFuture<'a> = Pin<Box<dyn Future<Output = io::Result<usize>> + Send + 'a>>;

type RecvFromFuture<'a> =
    Pin<Box<dyn Future<Output = io::Result<(usize, SocketAddr)>> + Send + 'a>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchSendResult {
    All(usize),

    Partial { sent: usize, remaining: usize },
}

pub trait KcpTransport: Send + Sync {
    fn try_send(&self, buf: &[u8]) -> io::Result<usize>;

    fn try_send_to(&self, buf: &[u8], target: SocketAddr) -> io::Result<usize>;

    fn recv<'a>(&'a self, buf: &'a mut [u8]) -> RecvFuture<'a>;

    fn recv_from<'a>(&'a self, buf: &'a mut [u8]) -> RecvFromFuture<'a>;

    fn local_addr(&self) -> io::Result<SocketAddr>;

    fn overhead(&self) -> usize {
        0
    }

    fn try_send_batch_to(
        &self,
        packets: &[&[u8]],
        target: SocketAddr,
    ) -> io::Result<BatchSendResult> {
        let mut sent = 0;
        for buf in packets {
            match self.try_send_to(buf, target) {
                Ok(_) => sent += 1,
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(BatchSendResult::Partial {
                        sent,
                        remaining: packets.len() - sent,
                    });
                }
                Err(e) => return Err(e),
            }
        }
        Ok(BatchSendResult::All(sent))
    }

    fn try_send_batch_connected(&self, packets: &[&[u8]]) -> io::Result<BatchSendResult> {
        let mut sent = 0;
        for buf in packets {
            match self.try_send(buf) {
                Ok(_) => sent += 1,
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(BatchSendResult::Partial {
                        sent,
                        remaining: packets.len() - sent,
                    });
                }
                Err(e) => return Err(e),
            }
        }
        Ok(BatchSendResult::All(sent))
    }

    fn try_recv_from_multi(&self, _slots: &mut [BatchRecvSlot<'_>]) -> io::Result<usize> {
        Ok(0)
    }

    fn supports_batch_send(&self) -> bool {
        false
    }
}

pub struct BatchRecvSlot<'a> {
    pub buf: &'a mut [u8],
    pub n: usize,
    pub addr: SocketAddr,
}

impl<'a> BatchRecvSlot<'a> {
    pub fn new(buf: &'a mut [u8]) -> Self {
        Self {
            buf,
            n: 0,
            addr: "0.0.0.0:0"
                .parse()
                .expect("static SocketAddr literal is valid"),
        }
    }
}

pub struct UdpTransport {
    socket: Arc<UdpSocket>,
}

impl UdpTransport {
    pub fn new(socket: UdpSocket) -> Self {
        Self {
            socket: Arc::new(socket),
        }
    }

    pub fn from_arc(socket: Arc<UdpSocket>) -> Self {
        Self { socket }
    }

    pub fn inner(&self) -> &Arc<UdpSocket> {
        &self.socket
    }
}

impl KcpTransport for UdpTransport {
    fn try_send(&self, buf: &[u8]) -> io::Result<usize> {
        self.socket.try_send(buf)
    }

    fn try_send_to(&self, buf: &[u8], target: SocketAddr) -> io::Result<usize> {
        self.socket.try_send_to(buf, target)
    }

    fn recv<'a>(&'a self, buf: &'a mut [u8]) -> RecvFuture<'a> {
        Box::pin(self.socket.recv(buf))
    }

    fn recv_from<'a>(&'a self, buf: &'a mut [u8]) -> RecvFromFuture<'a> {
        Box::pin(self.socket.recv_from(buf))
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

impl std::fmt::Debug for UdpTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UdpTransport")
            .field("local_addr", &self.socket.local_addr().ok())
            .finish()
    }
}

impl<T: KcpTransport + ?Sized> KcpTransport for Arc<T> {
    fn try_send(&self, buf: &[u8]) -> io::Result<usize> {
        (**self).try_send(buf)
    }

    fn try_send_to(&self, buf: &[u8], target: SocketAddr) -> io::Result<usize> {
        (**self).try_send_to(buf, target)
    }

    fn recv<'a>(&'a self, buf: &'a mut [u8]) -> RecvFuture<'a> {
        (**self).recv(buf)
    }

    fn recv_from<'a>(&'a self, buf: &'a mut [u8]) -> RecvFromFuture<'a> {
        (**self).recv_from(buf)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        (**self).local_addr()
    }

    fn overhead(&self) -> usize {
        (**self).overhead()
    }

    fn try_send_batch_to(
        &self,
        packets: &[&[u8]],
        target: SocketAddr,
    ) -> io::Result<BatchSendResult> {
        (**self).try_send_batch_to(packets, target)
    }

    fn try_send_batch_connected(&self, packets: &[&[u8]]) -> io::Result<BatchSendResult> {
        (**self).try_send_batch_connected(packets)
    }

    fn try_recv_from_multi(&self, slots: &mut [BatchRecvSlot<'_>]) -> io::Result<usize> {
        (**self).try_recv_from_multi(slots)
    }

    fn supports_batch_send(&self) -> bool {
        (**self).supports_batch_send()
    }
}
