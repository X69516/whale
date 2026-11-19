use whale_core::ComponentId;

use crate::kind::MessageKind;

/// Metadata associated with a protocol message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageHeader {
    pub kind: MessageKind,
    pub sender: ComponentId,
    pub protocol_version: u16,
}

impl MessageHeader {
    pub const fn new(kind: MessageKind, sender: ComponentId, protocol_version: u16) -> Self {
        Self {
            kind,
            sender,
            protocol_version,
        }
    }
}
