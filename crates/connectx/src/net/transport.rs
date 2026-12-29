use std::io::{self, BufRead, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use rustls::{ClientConnection, StreamOwned};

pub enum Stream {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}

impl Stream {
    pub fn tcp(&self) -> &TcpStream {
        match self {
            Stream::Plain(s) => s,
            Stream::Tls(s) => &s.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(buf),
            Stream::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(buf),
            Stream::Tls(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

const READ_BUFFER_SIZE: usize = 16 * 1024;

pub struct Connection {
    stream: Stream,
    buf: Vec<u8>,
    pos: usize,
    filled: usize,
}

impl Connection {
    pub fn new(stream: Stream) -> Self {
        Self {
            stream,
            buf: Vec::new(),
            pos: 0,
            filled: 0,
        }
    }

    pub fn tcp(&self) -> &TcpStream {
        self.stream.tcp()
    }

    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.stream.tcp().peer_addr()
    }

    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.stream.tcp().set_read_timeout(timeout)
    }

    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.stream.tcp().set_write_timeout(timeout)
    }

    pub fn has_buffered(&self) -> bool {
        self.pos < self.filled
    }

    pub fn clear_buffer(&mut self) {
        self.pos = 0;
        self.filled = 0;
    }

    fn read_into_buffer(&mut self) -> io::Result<usize> {
        if self.buf.is_empty() {
            self.buf.resize(READ_BUFFER_SIZE, 0);
        }
        self.pos = 0;
        self.filled = 0;
        let n = self.stream.read(&mut self.buf)?;
        self.filled = n;
        Ok(n)
    }
}

impl Read for Connection {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.pos < self.filled {
            let n = (self.filled - self.pos).min(out.len());
            out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
            self.pos += n;
            return Ok(n);
        }

        self.stream.read(out)
    }
}

impl BufRead for Connection {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.pos >= self.filled {
            self.read_into_buffer()?;
        }
        Ok(&self.buf[self.pos..self.filled])
    }

    fn consume(&mut self, amount: usize) {
        self.pos = (self.pos + amount).min(self.filled);
    }
}

impl Write for Connection {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    fn pipe_stream(data: &[u8]) -> (TcpStream, thread::JoinHandle<()>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let payload = data.to_vec();
        let handle = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.write_all(&payload).unwrap();
        });
        let client = TcpStream::connect(addr).unwrap();
        (client, handle)
    }

    #[test]
    fn read_until_and_body_from_buffered_connection() {
        let (client, handle) = pipe_stream(b"line1\r\nline2\r\nbody-bytes");
        let mut conn = Connection::new(Stream::Plain(client));

        let mut line = Vec::new();
        let n = conn.read_until(b'\n', &mut line).unwrap();
        assert_eq!(n, 7);
        assert_eq!(line, b"line1\r\n");

        let mut rest = Vec::new();
        conn.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"line2\r\nbody-bytes");
        assert!(!conn.has_buffered());
        handle.join().unwrap();
    }

    #[test]
    fn leftover_bytes_are_visible_via_has_buffered() {
        let (client, handle) = pipe_stream(b"abcdef");
        let mut conn = Connection::new(Stream::Plain(client));
        {
            let buf = conn.fill_buf().unwrap();
            assert_eq!(buf, b"abcdef");
            conn.consume(2);
        }

        assert!(conn.has_buffered());
        let mut rest = [0u8; 4];
        conn.read_exact(&mut rest).unwrap();
        assert_eq!(&rest, b"cdef");
        assert!(!conn.has_buffered());
        conn.clear_buffer();
        assert!(!conn.has_buffered());
        drop(conn);
        let _ = handle.join();
    }

    #[test]
    fn small_buffer_still_works() {
        let (client, handle) = pipe_stream(b"abcdef");
        let mut conn = Connection::new(Stream::Plain(client));
        let mut out = Vec::new();
        loop {
            let mut byte = [0u8; 1];
            match conn.read(&mut byte) {
                Ok(0) => break,
                Ok(_) => out.push(byte[0]),
                Err(e) => panic!("{e}"),
            }
        }
        assert_eq!(out, b"abcdef");
        handle.join().unwrap();
    }
}
