/// Magic bytes identifying a Whale protocol frame.
pub const MAGIC: [u8; 4] = *b"WHAL";

/// Size of the fixed protocol header.
pub const HEADER_SIZE: usize = 15;

/// Maximum allowed payload size (1 MiB).
pub const MAX_PAYLOAD_SIZE: usize = 1024 * 1024;
