//! Shared value types for the TG Cloud core.
//!
//! These types are plain data: they perform no I/O and are safe to pass across
//! the UniFFI boundary. Keep this crate dependency-light so every other core
//! crate can depend on it without pulling in a runtime.

#![forbid(unsafe_code)]

use std::fmt;

/// A non-negative size in bytes.
///
/// Telegram rejects upload parts at and above 2_000_000_000 bytes, so sizes
/// that cross the network boundary are modelled as [`ByteSize`] to make
/// accidental negatives unrepresentable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ByteSize(u64);

impl ByteSize {
    /// Largest part size that stays below Telegram's 2 GB object limit.
    ///
    /// The limit itself is verified against a real upload in phase F2; this
    /// constant is the conservative planning value.
    pub const MAX_PART: u64 = 1_900_000_000;

    /// Wraps a byte count.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// The byte count.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for ByteSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

const _: () = assert!(
    ByteSize::MAX_PART < 2_000_000_000,
    "part size must stay below the Telegram 2 GB object limit",
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_prints_plain_number() {
        assert_eq!(ByteSize::new(12).to_string(), "12");
    }

    #[test]
    fn zero_is_default() {
        assert_eq!(ByteSize::default(), ByteSize::new(0));
    }
}
