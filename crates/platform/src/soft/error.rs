use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    code: i32,
    message: String,
    status: Option<u16>,
}

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Self { code: -1, message: message.into(), status: None }
    }

    pub(crate) fn http(status: u16, message: impl Into<String>) -> Self {
        Self { code: -1, message: message.into(), status: Some(status) }
    }

    pub fn message(&self) -> String {
        self.message.clone()
    }

    pub fn code(&self) -> i32 {
        self.code
    }

    pub(crate) fn status(&self) -> Option<u16> {
        self.status
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::new(value.to_string())
    }
}

impl From<image::ImageError> for Error {
    fn from(value: image::ImageError) -> Self {
        Self::new(value.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Self::new(value.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
