use std::fmt;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Io {
        kind: io::ErrorKind,
        message: String,
    },

    Hive(String),

    InvalidUrl(String),

    Protocol(String),

    Timeout(String),

    Pool(String),

    Tls(String),

    Compression(String),

    TooManyRedirects(String),

    ResponseTooLarge(usize),

    InvalidConfig(String),

    Other(String),
}

impl Error {
    pub fn is_stale_connection(&self) -> bool {
        match self {
            Error::Io { kind, .. } => matches!(
                kind,
                io::ErrorKind::BrokenPipe
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::UnexpectedEof
                    | io::ErrorKind::NotConnected
            ),
            _ => false,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { kind, message } => write!(f, "I/O 错误({kind:?}): {message}"),
            Error::Hive(m) => write!(f, "内核错误: {m}"),
            Error::InvalidUrl(m) => write!(f, "URL 非法: {m}"),
            Error::Protocol(m) => write!(f, "协议错误: {m}"),
            Error::Timeout(m) => write!(f, "超时: {m}"),
            Error::Pool(m) => write!(f, "连接失败: {m}"),
            Error::Tls(m) => write!(f, "TLS 错误: {m}"),
            Error::Compression(m) => write!(f, "压缩错误: {m}"),
            Error::TooManyRedirects(m) => write!(f, "重定向过多: {m}"),
            Error::ResponseTooLarge(limit) => write!(f, "响应体超过上限 {limit} 字节"),
            Error::InvalidConfig(m) => write!(f, "配置非法: {m}"),
            Error::Other(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io {
            kind: e.kind(),
            message: e.to_string(),
        }
    }
}

impl From<hive::Error> for Error {
    fn from(e: hive::Error) -> Self {
        match e {
            hive::Error::Io(io_err) => Error::Io {
                kind: io_err.kind(),
                message: io_err.to_string(),
            },
            other => Error::Hive(other.to_string()),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
