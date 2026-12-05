use thiserror::Error;

#[derive(Debug, Error)]
pub enum BoardError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
    #[error("toolchain: {0}")]
    Toolchain(String),
}

pub type Result<T> = std::result::Result<T, BoardError>;
