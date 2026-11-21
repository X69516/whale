use crate::{LifecycleState, WhaleError, WhaleResult};

/// Runtime lifecycle state manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lifecycle {
    state: LifecycleState,
}

impl Lifecycle {
    pub const fn new() -> Self {
        Self {
            state: LifecycleState::Initializing,
        }
    }

    pub const fn state(&self) -> LifecycleState {
        self.state
    }

    pub fn transition(&mut self, next: LifecycleState) -> WhaleResult<()> {
        if !self.state.can_transition_to(next) {
            return Err(WhaleError::InvalidState {
                component: "lifecycle",
                state: self.state.as_str(),
                operation: next.as_str(),
            });
        }

        self.state = next;

        Ok(())
    }
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn performs_valid_transitions() {
        let mut lifecycle = Lifecycle::new();

        assert_eq!(lifecycle.state(), LifecycleState::Initializing);

        assert!(lifecycle.transition(LifecycleState::Ready).is_ok());

        assert_eq!(lifecycle.state(), LifecycleState::Ready);
    }

    #[test]
    fn rejects_invalid_transitions() {
        let mut lifecycle = Lifecycle::new();

        assert!(lifecycle.transition(LifecycleState::Stopped).is_err());

        assert_eq!(lifecycle.state(), LifecycleState::Initializing);
    }

    #[test]
    fn supports_shutdown_lifecycle() {
        let mut lifecycle = Lifecycle::new();

        lifecycle.transition(LifecycleState::Ready).unwrap();
        lifecycle.transition(LifecycleState::ShuttingDown).unwrap();
        lifecycle.transition(LifecycleState::Stopped).unwrap();

        assert_eq!(lifecycle.state(), LifecycleState::Stopped);
    }
}
