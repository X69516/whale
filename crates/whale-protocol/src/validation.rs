use whale_core::ComponentId;

use crate::{
    PROTOCOL_VERSION, constants::MAX_PAYLOAD_SIZE, error::ProtocolError, kind::MessageKind,
    message::ProtocolMessage,
};

/// Validation policy enforced on incoming [`ProtocolMessage`] instances.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageValidationPolicy {
    pub supported_version: u16,
    pub max_payload_size: usize,
    pub allowed_kinds: Vec<MessageKind>,
    pub expected_sender: Option<ComponentId>,
}

impl Default for MessageValidationPolicy {
    fn default() -> Self {
        Self {
            supported_version: PROTOCOL_VERSION,
            max_payload_size: MAX_PAYLOAD_SIZE,
            allowed_kinds: vec![
                MessageKind::Handshake,
                MessageKind::Request,
                MessageKind::Response,
                MessageKind::Event,
                MessageKind::Heartbeat,
                MessageKind::Shutdown,
            ],
            expected_sender: None,
        }
    }
}

impl MessageValidationPolicy {
    /// Validates `message` against protocol version, payload bounds, allowed kinds,
    /// and optional sender identity pinning.
    pub fn validate(&self, message: &ProtocolMessage) -> Result<(), ProtocolError> {
        message.validate(self.supported_version)?;

        if message.payload.len() > self.max_payload_size {
            return Err(ProtocolError::PayloadTooLarge {
                actual: message.payload.len(),
                maximum: self.max_payload_size,
            });
        }

        if !self.allowed_kinds.contains(&message.header.kind) {
            return Err(ProtocolError::DisallowedMessageKind(
                message.header.kind.as_u8(),
            ));
        }

        if let Some(expected) = self.expected_sender
            && message.header.sender != expected
        {
            return Err(ProtocolError::UnexpectedSender {
                expected: expected.get(),
                actual: message.header.sender.get(),
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use crate::header::MessageHeader;

    use super::*;

    fn msg(kind: MessageKind, sender: u64, payload: &[u8]) -> ProtocolMessage {
        ProtocolMessage::new(
            MessageHeader::new(
                kind,
                ComponentId::new(NonZeroU64::new(sender).unwrap()),
                PROTOCOL_VERSION,
            ),
            payload.to_vec(),
        )
        .unwrap()
    }

    #[test]
    fn accepts_valid_message() {
        let policy = MessageValidationPolicy::default();
        let message = msg(MessageKind::Request, 1, b"ping");

        assert!(policy.validate(&message).is_ok());
    }

    #[test]
    fn rejects_disallowed_message_kind() {
        let policy = MessageValidationPolicy {
            allowed_kinds: vec![MessageKind::Heartbeat],
            ..MessageValidationPolicy::default()
        };
        let message = msg(MessageKind::Shutdown, 1, b"stop");

        assert!(matches!(
            policy.validate(&message),
            Err(ProtocolError::DisallowedMessageKind(_))
        ));
    }

    #[test]
    fn rejects_unexpected_sender() {
        let expected = ComponentId::new(NonZeroU64::new(2).unwrap());
        let policy = MessageValidationPolicy {
            expected_sender: Some(expected),
            ..MessageValidationPolicy::default()
        };
        let message = msg(MessageKind::Event, 1, b"started");

        assert!(matches!(
            policy.validate(&message),
            Err(ProtocolError::UnexpectedSender {
                expected: 2,
                actual: 1
            })
        ));
    }

    #[test]
    fn rejects_oversized_payload() {
        let policy = MessageValidationPolicy {
            max_payload_size: 4,
            ..MessageValidationPolicy::default()
        };
        let message = msg(MessageKind::Request, 1, b"hello");

        assert!(matches!(
            policy.validate(&message),
            Err(ProtocolError::PayloadTooLarge {
                actual: 5,
                maximum: 4
            })
        ));
    }
}
