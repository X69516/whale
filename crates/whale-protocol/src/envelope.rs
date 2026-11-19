
use whale_core::ComponentId;

use crate::{
    error::ProtocolError,
    message::Message,
    request::RequestId,
    version::{protocol_version, validate_protocol_version},
};

/// Protocol message envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageEnvelope {
    protocol_version: (u16, u16, u16),
    request_id: RequestId,
    sender: ComponentId,
    message: Message,
}

impl MessageEnvelope {
    pub fn new(
        request_id: RequestId,
        sender: ComponentId,
        message: Message,
    ) -> Self {
        Self {
            protocol_version: protocol_version(),
            request_id,
            sender,
            message,
        }
    }

    pub const fn protocol_version(&self) -> (u16, u16, u16) {
        self.protocol_version
    }

    pub const fn request_id(&self) -> RequestId {
        self.request_id
    }

    pub const fn sender(&self) -> ComponentId {
        self.sender
    }

    pub fn message(&self) -> &Message {
        &self.message
    }

    pub fn into_message(self) -> Message {
        self.message
    }

    /// Validates the complete envelope.
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_protocol_version(self.protocol_version)?;

        if self.request_id.get() == 0 {
            return Err(ProtocolError::InvalidRequestId);
        }

        self.message.validate()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_envelope(message: Message) -> MessageEnvelope {
        MessageEnvelope::new(
            RequestId::try_from(1).unwrap(),
            ComponentId::try_from(1).unwrap(),
            message,
        )
    }

    #[test]
    fn validates_valid_envelope() {
        let envelope = create_envelope(Message::Ping);

        assert!(envelope.validate().is_ok());
    }

    #[test]
    fn rejects_invalid_message() {
        let envelope = create_envelope(
            Message::ComponentFailed {
                component_id: ComponentId::try_from(1).unwrap(),
                reason: String::new(),
            },
        );

        assert_eq!(
            envelope.validate(),
            Err(ProtocolError::EmptyReason)
        );
    }
}

