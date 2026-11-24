use whale_http::Method;

use crate::capability::Capability;

/// Errors produced when registering or validating routes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RouterError {
    #[error("route ID cannot be empty")]
    EmptyRouteId,

    #[error("invalid route path: {0}")]
    InvalidPath(&'static str),

    #[error("duplicate route for {method} {path}")]
    DuplicateRoute { method: Method, path: String },

    #[error("missing required capability: {required:?}")]
    MissingCapability { required: Capability },
}
