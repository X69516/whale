#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod error;
pub mod header;
pub mod kind;
pub mod message;

pub use error::ProtocolError;
pub use header::MessageHeader;
pub use kind::MessageKind;
pub use message::ProtocolMessage;

pub mod codec;
pub mod constants;
pub mod framing;
pub mod validation;

pub use codec::{decode, decode_body, encode, encode_body};
pub use framing::FrameDecoder;
pub use validation::MessageValidationPolicy;

/// Current Whale protocol version.
pub const PROTOCOL_VERSION: u16 = 1;
