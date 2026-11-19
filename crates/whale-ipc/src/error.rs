use std::io;

#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("connection closed")]
    ConnectionClosed,

    #[error("frame exceeds maximum allowed size")]
    FrameTooLarge,

    #[error("invalid frame length")]
    InvalidFrameLength,

    #[error("operation timed out")]
    Timeout,

    #[error("invalid IPC configuration: {0}")]
    InvalidConfiguration(&'static str),
}

pub type IpcResult<T> = Result<T, IpcError>;
