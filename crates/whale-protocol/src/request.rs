
use std::num::NonZeroU64;

/// Unique protocol request identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequestId(NonZeroU64);

impl RequestId {
    pub const fn new(value: NonZeroU64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

impl TryFrom<u64> for RequestId {
    type Error = &'static str;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        let value =
            NonZeroU64::new(value).ok_or("request ID cannot be zero")?;

        Ok(Self(value))
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_valid_request_id() {
        let id = RequestId::try_from(42).unwrap();

        assert_eq!(id.get(), 42);
    }

    #[test]
    fn rejects_zero_request_id() {
        assert!(RequestId::try_from(0).is_err());
    }

    #[test]
    fn request_id_is_copy() {
        let id = RequestId::try_from(10).unwrap();
        let copied = id;

        assert_eq!(id, copied);
    }
}

