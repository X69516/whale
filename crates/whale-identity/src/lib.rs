#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod credential;
pub mod error;
pub mod identity;
pub mod subject;

pub use credential::{CredentialKind, CredentialMetadata};
pub use error::IdentityError;
pub use identity::ComponentIdentity;
pub use subject::Subject;
