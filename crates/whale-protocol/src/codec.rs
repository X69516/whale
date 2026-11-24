use std::num::NonZeroU64;

use whale_core::ComponentId;

use crate::{
    constants::{FRAME_PREFIX_SIZE, HEADER_SIZE, MAGIC, MAX_FRAME_SIZE, MAX_PAYLOAD_SIZE},
    error::ProtocolError,
    header::MessageHeader,
    kind::MessageKind,
    message::ProtocolMessage,
};

pub fn encode(message: &ProtocolMessage) -> Result<Vec<u8>, ProtocolError> {
    let body = encode_body(message)?;
    let frame_length = body.len();

    let mut output = Vec::with_capacity(FRAME_PREFIX_SIZE + frame_length);
    output.extend_from_slice(&(frame_length as u32).to_be_bytes());
    output.extend_from_slice(&body);

    Ok(output)
}

/// Encodes a [`ProtocolMessage`] without the 4-byte outer length prefix.
pub fn encode_body(message: &ProtocolMessage) -> Result<Vec<u8>, ProtocolError> {
    if message.payload.is_empty() {
        return Err(ProtocolError::EmptyPayload);
    }

    if message.payload.len() > MAX_PAYLOAD_SIZE {
        return Err(ProtocolError::PayloadTooLarge {
            actual: message.payload.len(),
            maximum: MAX_PAYLOAD_SIZE,
        });
    }

    let frame_length = HEADER_SIZE + message.payload.len();
    let mut output = Vec::with_capacity(frame_length);

    output.extend_from_slice(&MAGIC);
    output.extend_from_slice(&message.header.protocol_version.to_be_bytes());
    output.push(message.header.kind.as_u8());
    output.extend_from_slice(&message.header.sender.get().to_be_bytes());
    output.extend_from_slice(&message.payload);

    Ok(output)
}

pub fn decode(input: &[u8], supported_version: u16) -> Result<ProtocolMessage, ProtocolError> {
    if input.len() < FRAME_PREFIX_SIZE {
        return Err(ProtocolError::TruncatedFrame);
    }

    let frame_length = u32::from_be_bytes(
        input[..FRAME_PREFIX_SIZE]
            .try_into()
            .map_err(|_| ProtocolError::TruncatedFrame)?,
    ) as usize;

    if !(HEADER_SIZE + 1..=MAX_FRAME_SIZE).contains(&frame_length) {
        return Err(ProtocolError::InvalidMessage("invalid frame length"));
    }

    if input.len() != FRAME_PREFIX_SIZE + frame_length {
        return Err(ProtocolError::TruncatedFrame);
    }

    decode_body(&input[FRAME_PREFIX_SIZE..], supported_version)
}

/// Decodes a [`ProtocolMessage`] from an unprefixed frame body (`MAGIC + header + payload`).
pub fn decode_body(frame: &[u8], supported_version: u16) -> Result<ProtocolMessage, ProtocolError> {
    if !(HEADER_SIZE + 1..=MAX_FRAME_SIZE).contains(&frame.len()) {
        return Err(ProtocolError::TruncatedFrame);
    }

    if frame[..4] != MAGIC {
        return Err(ProtocolError::InvalidMagic);
    }

    let version = u16::from_be_bytes([frame[4], frame[5]]);

    if version != supported_version {
        return Err(ProtocolError::UnsupportedVersion {
            received: version,
            supported: supported_version,
        });
    }

    let kind =
        MessageKind::try_from_u8(frame[6]).ok_or(ProtocolError::InvalidMessageKind(frame[6]))?;

    let sender_value = u64::from_be_bytes(
        frame[7..15]
            .try_into()
            .map_err(|_| ProtocolError::TruncatedFrame)?,
    );

    let sender = ComponentId::new(
        NonZeroU64::new(sender_value)
            .ok_or(ProtocolError::InvalidMessage("sender ID cannot be zero"))?,
    );

    ProtocolMessage::new(
        MessageHeader::new(kind, sender, version),
        frame[HEADER_SIZE..].to_vec(),
    )
}
