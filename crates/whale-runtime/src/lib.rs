
#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod component;
pub mod registry;

pub use component::Component;
pub use registry::{ComponentRegistry, RegistryError};

