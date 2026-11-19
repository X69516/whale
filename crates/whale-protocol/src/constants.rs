/// Magic bytes identifying a Whale protocol frame.
pub const MAGIC: [u8; 4] = *b"WHAL";

/// Size of the fixed protocol header.
pub const HEADER_SIZE: usize = 15;

/// Size of the frame length prefix.
pub const FRAME_PREFIX_SIZE: usize = 4;

/// Maximum allowed payload size (1 MiB).
pub const MAX_PAYLOAD_SIZE: usize = 1024 * 1024;

/// Maximum complete frame size.
pub const MAX_FRAME_SIZE: usize = HEADER_SIZE + MAX_PAYLOAD_SIZE;
