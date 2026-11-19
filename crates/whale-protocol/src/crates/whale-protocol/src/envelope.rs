
use whale_core::ComponentId;

use crate::{
    message::Message,
    request::RequestId,
    version::protocol_version,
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    #[test]
    fn creates_valid_envelope() {
        let request_id = RequestId::try_from(1).unwrap();
        let sender = ComponentId::try_from(42).unwrap();

        let envelope = MessageEnvelope::new(
            request_id,
            sender,
            Message::Ping,
        );

        assert_eq!(envelope.request_id(), request_id);
        assert_eq!(envelope.sender(), sender);
        assert_eq!(*envelope.message(), Message::Ping);
    }

    #[test]
    fn uses_current_protocol_version() {
        let envelope = MessageEnvelope::new(
            RequestId::new(NonZeroU64::new(1).unwrap()),
            ComponentId::try_from(1).unwrap(),
            Message::Ping,
        );

        assert_eq!(
            envelope.protocol_version(),
            protocol_version()
        );
    }
}

