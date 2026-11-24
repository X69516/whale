use std::io;

use whale_protocol::ProtocolError;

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

    #[error("protocol validation error: {0}")]
    Protocol(#[from] ProtocolError),

    #[error("unauthorized IPC peer (uid={uid}, gid={gid})")]
    UnauthorizedPeer { uid: u32, gid: u32 },

    #[error("IPC peer credentials missing process ID")]
    MissingPeerProcessId,
}

pub type IpcResult<T> = Result<T, IpcError>;
