use thiserror::Error;

pub type Result<T> = std::result::Result<T, SftpError>;

#[derive(Debug, Error)]
pub enum SftpError {
    #[error("SSH error: {0}")]
    Ssh(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid operation: {0}")]
    Invalid(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Permission denied: {0}")]
    Permission(String),
    #[error("Timeout")]
    Timeout,
    #[error("Other: {0}")]
    Other(String),
}

impl From<russh::Error> for SftpError {
    fn from(e: russh::Error) -> Self { SftpError::Other(e.to_string()) }
}
