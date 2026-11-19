use std::num::NonZeroU64;

use whale_core::ComponentId;

use crate::{
    constants::{HEADER_SIZE, MAGIC, MAX_PAYLOAD_SIZE},
    error::ProtocolError,
    header::MessageHeader,
    kind::MessageKind,
    message::ProtocolMessage,
};

pub fn encode(message: &ProtocolMessage) -> Result<Vec<u8>, ProtocolError> {
    if message.payload.is_empty() {
        return Err(ProtocolError::EmptyPayload);
    }

    if message.payload.len() > MAX_PAYLOAD_SIZE {
        return Err(ProtocolError::PayloadTooLarge {
            actual: message.payload.len(),
            maximum: MAX_PAYLOAD_SIZE,
        });
    }

    let mut output = Vec::with_capacity(HEADER_SIZE + message.payload.len());

    output.extend_from_slice(&MAGIC);
    output.extend_from_slice(&message.header.protocol_version.to_be_bytes());
    output.push(message.header.kind.as_u8());
    output.extend_from_slice(&message.header.sender.get().to_be_bytes());
    output.extend_from_slice(&message.payload);

    Ok(output)
}

pub fn decode(input: &[u8], supported_version: u16) -> Result<ProtocolMessage, ProtocolError> {
    if input.len() < HEADER_SIZE {
        return Err(ProtocolError::TruncatedFrame);
    }

    if input[..4] != MAGIC {
        return Err(ProtocolError::InvalidMagic);
    }

    let version = u16::from_be_bytes([input[4], input[5]]);

    if version != supported_version {
        return Err(ProtocolError::UnsupportedVersion {
            received: version,
            supported: supported_version,
        });
    }

    let kind =
        MessageKind::try_from_u8(input[6]).ok_or(ProtocolError::InvalidMessageKind(input[6]))?;

    let sender_value = u64::from_be_bytes(
        input[7..15]
            .try_into()
            .map_err(|_| ProtocolError::TruncatedFrame)?,
    );

    let sender = ComponentId::new(
        NonZeroU64::new(sender_value)
            .ok_or(ProtocolError::InvalidMessage("sender ID cannot be zero"))?,
    );

    let payload = input[15..].to_vec();

    if payload.is_empty() {
        return Err(ProtocolError::EmptyPayload);
    }

    if payload.len() > MAX_PAYLOAD_SIZE {
        return Err(ProtocolError::PayloadTooLarge {
            actual: payload.len(),
            maximum: MAX_PAYLOAD_SIZE,
        });
    }

    ProtocolMessage::new(MessageHeader::new(kind, sender, version), payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    fn sample_message() -> ProtocolMessage {
        let sender = ComponentId::new(NonZeroU64::new(42).unwrap());

        ProtocolMessage::new(
            MessageHeader::new(MessageKind::Request, sender, 1),
            b"hello whale".to_vec(),
        )
        .unwrap()
    }

    #[test]
    fn encodes_and_decodes_message() {
        let original = sample_message();

        let encoded = encode(&original).unwrap();
        let decoded = decode(&encoded, 1).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn rejects_invalid_magic() {
        let mut encoded = encode(&sample_message()).unwrap();
        encoded[0] = b'X';

        assert_eq!(decode(&encoded, 1), Err(ProtocolError::InvalidMagic));
    }

    #[test]
    fn rejects_unsupported_version() {
        let encoded = encode(&sample_message()).unwrap();

        assert!(matches!(
            decode(&encoded, 2),
            Err(ProtocolError::UnsupportedVersion { .. })
        ));
    }

    #[test]
    fn rejects_empty_payload() {
        let mut encoded = encode(&sample_message()).unwrap();
        encoded.truncate(15);

        assert_eq!(decode(&encoded, 1), Err(ProtocolError::EmptyPayload));
    }

    #[test]
    fn rejects_unknown_message_kind() {
        let mut encoded = encode(&sample_message()).unwrap();
        encoded[6] = 255;

        assert_eq!(
            decode(&encoded, 1),
            Err(ProtocolError::InvalidMessageKind(255))
        );
    }
}
