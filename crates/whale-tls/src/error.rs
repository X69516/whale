use std::io;

/// Errors produced while configuring or running TLS transport.
#[derive(Debug, thiserror::Error)]
pub enum TlsError {
    #[error("invalid TLS configuration: {0}")]
    InvalidConfig(&'static str),

    #[error("failed to load TLS certificates: {0}")]
    CertificateLoad(String),

    #[error("failed to load TLS private key: {0}")]
    PrivateKeyLoad(String),

    #[error("certificate file contains no certificates")]
    EmptyCertificateChain,

    #[error("private key file contains no supported private key")]
    MissingPrivateKey,

    #[error("failed to build TLS server configuration: {0}")]
    ServerConfig(String),

    #[error("TLS handshake timed out")]
    HandshakeTimeout,

    #[error("TLS I/O error: {0}")]
    Io(#[from] io::Error),
}
