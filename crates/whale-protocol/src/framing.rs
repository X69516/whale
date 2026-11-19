use crate::{
    codec::decode,
    constants::{FRAME_PREFIX_SIZE, HEADER_SIZE, MAX_FRAME_SIZE},
    error::ProtocolError,
    message::ProtocolMessage,
};

#[derive(Debug)]
pub struct FrameDecoder {
    buffer: Vec<u8>,
    supported_version: u16,
}

impl FrameDecoder {
    pub fn new(supported_version: u16) -> Self {
        Self {
            buffer: Vec::new(),
            supported_version,
        }
    }

    pub fn feed(&mut self, input: &[u8]) -> Result<Vec<ProtocolMessage>, ProtocolError> {
        self.buffer.extend_from_slice(input);

        let mut messages = Vec::new();

        loop {
            if self.buffer.len() < FRAME_PREFIX_SIZE {
                break;
            }

            let frame_length = u32::from_be_bytes([
                self.buffer[0],
                self.buffer[1],
                self.buffer[2],
                self.buffer[3],
            ]) as usize;

            if !(HEADER_SIZE + 1..=MAX_FRAME_SIZE).contains(&frame_length) {
                self.buffer.clear();

                return Err(ProtocolError::InvalidMessage("invalid frame length"));
            }

            let total_length = FRAME_PREFIX_SIZE + frame_length;

            if self.buffer.len() < total_length {
                break;
            }

            let message = decode(&self.buffer[..total_length], self.supported_version)?;

            self.buffer.drain(..total_length);

            messages.push(message);
        }

        Ok(messages)
    }

    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{codec::encode, header::MessageHeader, kind::MessageKind};
    use std::num::NonZeroU64;
    use whale_core::ComponentId;

    fn message(payload: &[u8]) -> ProtocolMessage {
        ProtocolMessage::new(
            MessageHeader::new(
                MessageKind::Request,
                ComponentId::new(NonZeroU64::new(42).unwrap()),
                1,
            ),
            payload.to_vec(),
        )
        .unwrap()
    }

    #[test]
    fn decodes_complete_frame() {
        let original = message(b"hello");
        let encoded = encode(&original).unwrap();

        let mut decoder = FrameDecoder::new(1);
        let decoded = decoder.feed(&encoded).unwrap();

        assert_eq!(decoded, vec![original]);
        assert_eq!(decoder.buffered_len(), 0);
    }

    #[test]
    fn handles_partial_frame() {
        let original = message(b"hello");
        let encoded = encode(&original).unwrap();

        let mut decoder = FrameDecoder::new(1);

        let first = decoder.feed(&encoded[..5]).unwrap();
        assert!(first.is_empty());

        let second = decoder.feed(&encoded[5..]).unwrap();

        assert_eq!(second, vec![original]);
    }

    #[test]
    fn handles_multiple_frames() {
        let first = message(b"first");
        let second = message(b"second");

        let mut encoded = encode(&first).unwrap();
        encoded.extend_from_slice(&encode(&second).unwrap());

        let mut decoder = FrameDecoder::new(1);
        let decoded = decoder.feed(&encoded).unwrap();

        assert_eq!(decoded, vec![first, second]);
    }

    #[test]
    fn reset_clears_buffer() {
        let encoded = encode(&message(b"hello")).unwrap();

        let mut decoder = FrameDecoder::new(1);
        decoder.feed(&encoded[..5]).unwrap();

        decoder.reset();

        assert_eq!(decoder.buffered_len(), 0);
    }
}
