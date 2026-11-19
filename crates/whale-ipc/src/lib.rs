#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod config;
pub mod connection;
pub mod error;
pub mod frame;
pub mod transport;

pub use config::IpcConfig;
pub use connection::IpcConnection;
pub use error::{IpcError, IpcResult};

#[cfg(unix)]
pub use transport::IpcListener;
