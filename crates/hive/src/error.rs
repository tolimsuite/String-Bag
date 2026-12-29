use std::fmt;
use std::io;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),

    Permission(String),

    Unsupported(String),

    InvalidConfig(String),

    InvalidInput(String),

    Protocol(String),

    Measurement(String),

    Platform(String),

    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O 错误: {e}"),
            Error::Permission(m) => write!(f, "权限不足: {m}"),
            Error::Unsupported(m) => write!(f, "不支持: {m}"),
            Error::InvalidConfig(m) => write!(f, "配置非法: {m}"),
            Error::InvalidInput(m) => write!(f, "输入非法: {m}"),
            Error::Protocol(m) => write!(f, "协议错误: {m}"),
            Error::Measurement(m) => write!(f, "测量失败: {m}"),
            Error::Platform(m) => write!(f, "平台错误: {m}"),
            Error::Other(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
