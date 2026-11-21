#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod component;
pub mod error;
pub mod id;
pub mod lifecycle;
pub mod version;

pub use component::Component;
pub use error::{ErrorCode, WhaleError, WhaleResult};
pub use id::ComponentId;
pub use lifecycle::{ComponentLifecycle, LifecycleState};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_version_is_available() {
        assert!(!version::WHALE_VERSION.is_empty());
    }

    #[test]
    fn protocol_version_is_valid() {
        const {
            assert!(version::PROTOCOL_VERSION > 0);
        }
    }
    #[test]
    fn component_lifecycle_is_available() {
        let lifecycle = ComponentLifecycle::new();

        assert_eq!(lifecycle.state(), LifecycleState::Initializing);
    }
}
