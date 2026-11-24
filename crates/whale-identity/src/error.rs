/// Errors produced by the identity subsystem.
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error("identity name cannot be empty")]
    EmptyName,
}
