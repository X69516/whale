use std::fmt;

use crate::{WhaleError, WhaleResult};

/// Runtime lifecycle states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LifecycleState {
    Initializing,
    Ready,
    Running,
    ShuttingDown,
    Stopped,
    Failed,
}

impl LifecycleState {
    /// Checks whether a transition to another state is allowed.
    pub const fn can_transition_to(self, next: Self) -> bool {
        use LifecycleState::*;

        matches!(
            (self, next),
            (Initializing, Ready)
                | (Initializing, Failed)
                | (Initializing, ShuttingDown)
                | (Ready, Running)
                | (Ready, ShuttingDown)
                | (Ready, Failed)
                | (Running, ShuttingDown)
                | (Running, Failed)
                | (ShuttingDown, Stopped)
                | (ShuttingDown, Failed)
        )
    }

    /// Returns true when the state cannot transition further.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Stopped | Self::Failed)
    }

    /// Returns the stable string representation of the state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Initializing => "initializing",
            Self::Ready => "ready",
            Self::Running => "running",
            Self::ShuttingDown => "shutting_down",
            Self::Stopped => "stopped",
            Self::Failed => "failed",
        }
    }
}

impl fmt::Display for LifecycleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Manages the lifecycle state of a single component.
///
/// The lifecycle starts in [`LifecycleState::Initializing`].
/// All state changes must pass through [`ComponentLifecycle::transition`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentLifecycle {
    state: LifecycleState,
}

impl ComponentLifecycle {
    /// Creates a new lifecycle in the initializing state.
    pub const fn new() -> Self {
        Self {
            state: LifecycleState::Initializing,
        }
    }

    /// Returns the current lifecycle state.
    pub const fn state(&self) -> LifecycleState {
        self.state
    }

    /// Returns true if the component has reached a terminal state.
    pub const fn is_terminal(&self) -> bool {
        self.state.is_terminal()
    }

    /// Attempts to transition the component to another state.
    ///
    /// Returns an error if the requested transition is not allowed.
    pub fn transition(&mut self, component: &'static str, next: LifecycleState) -> WhaleResult<()> {
        if !self.state.can_transition_to(next) {
            return Err(WhaleError::InvalidState {
                component,
                state: self.state.as_str(),
                operation: "transition lifecycle state",
            });
        }

        self.state = next;

        Ok(())
    }
}

impl Default for ComponentLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_in_initializing_state() {
        let lifecycle = ComponentLifecycle::new();

        assert_eq!(lifecycle.state(), LifecycleState::Initializing);
        assert!(!lifecycle.is_terminal());
    }

    #[test]
    fn allows_valid_lifecycle_transitions() {
        let mut lifecycle = ComponentLifecycle::new();

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::Ready)
                .is_ok()
        );

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::Running)
                .is_ok()
        );

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::ShuttingDown)
                .is_ok()
        );

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::Stopped)
                .is_ok()
        );

        assert_eq!(lifecycle.state(), LifecycleState::Stopped);
        assert!(lifecycle.is_terminal());
    }

    #[test]
    fn rejects_invalid_transitions() {
        let mut lifecycle = ComponentLifecycle::new();

        let result = lifecycle.transition("serverd", LifecycleState::Stopped);

        assert!(matches!(result, Err(WhaleError::InvalidState { .. })));

        assert_eq!(lifecycle.state(), LifecycleState::Initializing);
    }

    #[test]
    fn rejects_transitions_from_terminal_states() {
        let mut lifecycle = ComponentLifecycle::new();

        lifecycle
            .transition("serverd", LifecycleState::Ready)
            .unwrap();

        lifecycle
            .transition("serverd", LifecycleState::ShuttingDown)
            .unwrap();

        lifecycle
            .transition("serverd", LifecycleState::Stopped)
            .unwrap();

        let result = lifecycle.transition("serverd", LifecycleState::Ready);

        assert!(result.is_err());
        assert_eq!(lifecycle.state(), LifecycleState::Stopped);
    }

    #[test]
    fn allows_failure_during_initialization() {
        let mut lifecycle = ComponentLifecycle::new();

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::Failed)
                .is_ok()
        );

        assert!(lifecycle.is_terminal());
    }

    #[test]
    fn allows_failure_during_shutdown() {
        let mut lifecycle = ComponentLifecycle::new();

        lifecycle
            .transition("serverd", LifecycleState::Ready)
            .unwrap();

        lifecycle
            .transition("serverd", LifecycleState::ShuttingDown)
            .unwrap();

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::Failed)
                .is_ok()
        );
    }

    #[test]
    fn default_creates_initializing_lifecycle() {
        let lifecycle = ComponentLifecycle::default();

        assert_eq!(lifecycle.state(), LifecycleState::Initializing);
    }

    #[test]
    fn allows_failure_while_running() {
        let mut lifecycle = ComponentLifecycle::new();

        lifecycle
            .transition("serverd", LifecycleState::Ready)
            .unwrap();

        lifecycle
            .transition("serverd", LifecycleState::Running)
            .unwrap();

        assert!(
            lifecycle
                .transition("serverd", LifecycleState::Failed)
                .is_ok()
        );

        assert!(lifecycle.is_terminal());
    }

    #[test]
    fn state_has_stable_string_representation() {
        assert_eq!(LifecycleState::Initializing.as_str(), "initializing");
        assert_eq!(LifecycleState::Ready.as_str(), "ready");
        assert_eq!(LifecycleState::Running.as_str(), "running");
        assert_eq!(LifecycleState::ShuttingDown.as_str(), "shutting_down");
        assert_eq!(LifecycleState::Stopped.as_str(), "stopped");
        assert_eq!(LifecycleState::Failed.as_str(), "failed");
    }
}
