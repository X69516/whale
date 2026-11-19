
#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod envelope;
pub mod error;
pub mod message;
pub mod request;
pub mod version;

pub use envelope::MessageEnvelope;
pub use error::ProtocolError;
pub use message::Message;
pub use request::RequestId;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_version_is_valid() {
        let (major, _, _) = version::protocol_version();

        assert!(major > 0);
    }
}

