#[derive(Debug, thiserror::Error)]
pub enum EndpointError {
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("capture error: {0}")]
    Capture(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("server rejected request: {0}")]
    Server(String),
}
