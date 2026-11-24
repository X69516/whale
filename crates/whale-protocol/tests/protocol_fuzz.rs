use std::num::NonZeroU64;

use whale_core::ComponentId;
use whale_protocol::{
    FrameDecoder, MessageHeader, MessageKind, PROTOCOL_VERSION, ProtocolError, ProtocolMessage,
    decode, decode_body, encode,
};

struct XorShift64(u64);

impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill_bytes(&mut self, len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push((self.next() & 0xff) as u8);
        }
        out
    }
}

#[test]
fn fuzz_protocol_decoders_never_panic() {
    let mut rng = XorShift64(0xdead_beef_cafe_babe);
    let mut decoder = FrameDecoder::new(PROTOCOL_VERSION);

    let baseline = encode(
        &ProtocolMessage::new(
            MessageHeader::new(
                MessageKind::Request,
                ComponentId::new(NonZeroU64::new(7).unwrap()),
                PROTOCOL_VERSION,
            ),
            b"payload-data".to_vec(),
        )
        .unwrap(),
    )
    .unwrap();

    for i in 0..1500 {
        let len = (rng.next() as usize) % 256;
        let noise = rng.fill_bytes(len);
        let _ = decode(&noise, PROTOCOL_VERSION);
        let _ = decode_body(&noise, PROTOCOL_VERSION);
        let _ = decoder.feed(&noise);
        decoder.reset();

        // Bit-flipped valid frame.
        let mut mutated = baseline.clone();
        let idx = (rng.next() as usize) % mutated.len();
        mutated[idx] ^= ((i & 0xff) as u8).max(1);
        let _ = decode(&mutated, PROTOCOL_VERSION);
    }
}

#[test]
fn rejects_zero_sender_and_invalid_magic_in_frame() {
    let mut frame = encode(
        &ProtocolMessage::new(
            MessageHeader::new(
                MessageKind::Heartbeat,
                ComponentId::new(NonZeroU64::new(1).unwrap()),
                PROTOCOL_VERSION,
            ),
            b"hb".to_vec(),
        )
        .unwrap(),
    )
    .unwrap();

    // Zero out sender ID (bytes 4 + 4 + 2 + 1 .. +8 => indices 11..19).
    frame[11..19].fill(0);
    assert!(matches!(
        decode(&frame, PROTOCOL_VERSION),
        Err(ProtocolError::InvalidMessage(_))
    ));

    // Corrupt magic bytes (indices 4..8).
    frame[4..8].copy_from_slice(b"BAD!");
    assert!(matches!(
        decode(&frame, PROTOCOL_VERSION),
        Err(ProtocolError::InvalidMagic)
    ));
}
