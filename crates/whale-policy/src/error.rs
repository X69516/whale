/// Errors produced when building or evaluating authorization policies.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    #[error("policy rule ID cannot be empty")]
    EmptyRuleId,

    #[error("policy resource pattern cannot be empty")]
    EmptyResource,

    #[error("duplicate policy rule ID: {0}")]
    DuplicateRuleId(String),
}

/// Returned when [`crate::PolicyEngine::enforce`] denies a request.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("access denied ({reason})")]
pub struct AccessDenied {
    pub matched_rule: Option<String>,
    pub reason: &'static str,
}
