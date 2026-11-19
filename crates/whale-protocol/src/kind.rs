#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MessageKind {
    Handshake = 1,
    Request = 2,
    Response = 3,
    Event = 4,
    Heartbeat = 5,
    Shutdown = 6,
}

impl MessageKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Handshake => "handshake",
            Self::Request => "request",
            Self::Response => "response",
            Self::Event => "event",
            Self::Heartbeat => "heartbeat",
            Self::Shutdown => "shutdown",
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn try_from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Handshake),
            2 => Some(Self::Request),
            3 => Some(Self::Response),
            4 => Some(Self::Event),
            5 => Some(Self::Heartbeat),
            6 => Some(Self::Shutdown),
            _ => None,
        }
    }
}
