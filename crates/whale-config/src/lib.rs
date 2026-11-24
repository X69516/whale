#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod config;
pub mod error;
pub mod logging;
pub mod server;
pub mod supervisor;
pub mod validation;

pub use config::WhaleConfig;
pub use error::{ConfigError, ConfigErrorCode};
pub use logging::{LogConfig, LogFormat};
pub use server::ServerConfig;
pub use supervisor::SupervisorConfig;
