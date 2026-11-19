use crate::{error::ProtocolError, header::MessageHeader};

/// A protocol message exchanged between Whale components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolMessage {
    pub header: MessageHeader,
    pub payload: Vec<u8>,
}

impl ProtocolMessage {
    pub fn new(header: MessageHeader, payload: Vec<u8>) -> Result<Self, ProtocolError> {
        if payload.is_empty() {
            return Err(ProtocolError::EmptyPayload);
        }

        Ok(Self { header, payload })
    }

    pub fn validate(&self, supported_version: u16) -> Result<(), ProtocolError> {
        if self.header.protocol_version != supported_version {
            return Err(ProtocolError::UnsupportedVersion {
                received: self.header.protocol_version,
                supported: supported_version,
            });
        }

        if self.payload.is_empty() {
            return Err(ProtocolError::EmptyPayload);
        }

        Ok(())
    }
}
