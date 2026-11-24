use whale_http::Method;
use whale_policy::Action;

use crate::{capability::Capability, error::RouterError};

/// Path matching strategy for a [`Route`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteMatcher {
    Exact(String),
    Prefix(String),
}

impl RouteMatcher {
    /// Validates that the path pattern starts with `/` and contains no traversal segments.
    pub fn validate(&self) -> Result<(), RouterError> {
        let path = self.pattern();
        if path.is_empty() {
            return Err(RouterError::InvalidPath("path cannot be empty"));
        }
        if !path.starts_with('/') {
            return Err(RouterError::InvalidPath("path must start with '/'"));
        }
        if path.split('/').any(|segment| segment == "..") {
            return Err(RouterError::InvalidPath("path cannot contain '..'"));
        }
        Ok(())
    }

    pub fn pattern(&self) -> &str {
        match self {
            Self::Exact(path) | Self::Prefix(path) => path,
        }
    }

    pub fn matches(&self, path: &str) -> bool {
        match self {
            Self::Exact(expected) => path == expected,
            Self::Prefix(prefix) => path.starts_with(prefix),
        }
    }
}

/// Security-annotated HTTP route definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub id: String,
    pub method: Method,
    pub matcher: RouteMatcher,
    pub action: Action,
    pub required_capability: Capability,
    pub require_authenticated: bool,
}

impl Route {
    /// Constructs and validates a new [`Route`].
    pub fn new(
        id: impl Into<String>,
        method: Method,
        matcher: RouteMatcher,
        action: Action,
        required_capability: Capability,
    ) -> Result<Self, RouterError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(RouterError::EmptyRouteId);
        }

        matcher.validate()?;

        Ok(Self {
            id,
            method,
            matcher,
            action,
            required_capability,
            require_authenticated: false,
        })
    }

    /// Requires a non-anonymous credential on requests matching this route.
    pub fn requiring_authentication(mut self) -> Self {
        self.require_authenticated = true;
        self
    }

    pub fn matches(&self, method: Method, path: &str) -> bool {
        self.method == method && self.matcher.matches(path)
    }
}
