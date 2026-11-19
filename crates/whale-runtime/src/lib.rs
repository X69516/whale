

#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod component;
pub mod lifecycle;
pub mod managed;
pub mod manager;
pub mod registry;

pub use component::Component;
pub use lifecycle::{LifecycleFuture, LifecycleHooks};
pub use managed::ManagedComponent;
pub use manager::{ComponentManager, ManagerError};
pub use registry::{ComponentRegistry, RegistryError};

