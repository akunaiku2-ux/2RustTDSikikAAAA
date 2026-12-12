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

/// The result of interpreting an HTTP `Range` header against a known size.
///
/// Mirrors RFC 9110 §14.2: a syntactically valid range that selects nothing is
/// unsatisfiable, and an unsatisfiable range must answer `416` with
/// `Content-Range: bytes */size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeSelection {
    /// Serve the whole object.
    Full,
    /// Serve `start..=end`.
    Partial {
        /// First byte offset, inclusive.
        start: u64,
        /// Last byte offset, inclusive.
        end: u64,
    },
    /// The range is valid syntax but selects no bytes.
    Unsatisfiable,
}

/// Parses a single-range `Range` header (multipart ranges are not supported).
///
/// `header` is `bytes=<start>-<end>`; either bound may be omitted. A malformed
/// or multipart header falls back to [`RangeSelection::Full`], which is what a
/// player that ignores ranges wants.
pub fn select_range(header: Option<&str>, size: u64) -> RangeSelection {
    let header = match header {
        Some(h) => h.trim(),
        None => return RangeSelection::Full,
    };
    let spec = match header.strip_prefix("bytes=") {
        Some(spec) => spec.trim(),
        None => return RangeSelection::Full,
    };
    if spec.contains(',') {
        // Multipart ranges are not supported; serve the whole object.
        return RangeSelection::Full;
    }
    let (start_s, end_s) = match spec.split_once('-') {
        Some(parts) => parts,
        None => return RangeSelection::Full,
    };
    let start_s = start_s.trim();
    let end_s = end_s.trim();
    if size == 0 {
        return RangeSelection::Unsatisfiable;
    }
    match (start_s.is_empty(), end_s.is_empty()) {
        (true, true) => RangeSelection::Full,
        // suffix range: last N bytes
        (true, false) => {
            let suffix: u64 = match end_s.parse() {
                Ok(n) => n,
                Err(_) => return RangeSelection::Full,
            };
            if suffix == 0 {
                return RangeSelection::Unsatisfiable;
            }
            let start = size.saturating_sub(suffix);
            RangeSelection::Partial {
                start,
                end: size - 1,
            }
        }
        (false, true) => {
            let start: u64 = match start_s.parse() {
                Ok(n) => n,
                Err(_) => return RangeSelection::Full,
            };
            if start >= size {
                return RangeSelection::Unsatisfiable;
            }
            RangeSelection::Partial {
                start,
                end: size - 1,
            }
        }
        (false, false) => {
            let start: u64 = match start_s.parse() {
                Ok(n) => n,
                Err(_) => return RangeSelection::Full,
            };
            let end: u64 = match end_s.parse() {
                Ok(n) => n,
                Err(_) => return RangeSelection::Full,
            };
            let end = end.min(size - 1);
            if start > end {
                return RangeSelection::Unsatisfiable;
            }
            RangeSelection::Partial { start, end }
        }
    }
}

/// The `Content-Range` value for an unsatisfiable range.
pub fn unsatisfiable_content_range(size: u64) -> String {
    format!("bytes */{size}")
}

#[cfg(test)]
mod range_tests {
    use super::*;

    #[test]
    fn no_header_serves_everything() {
        assert_eq!(select_range(None, 100), RangeSelection::Full);
    }

    #[test]
    fn open_ended_range() {
        assert_eq!(
            select_range(Some("bytes=50-"), 100),
            RangeSelection::Partial { start: 50, end: 99 }
        );
    }

    #[test]
    fn bounded_range() {
        assert_eq!(
            select_range(Some("bytes=10-20"), 100),
            RangeSelection::Partial { start: 10, end: 20 }
        );
    }

    #[test]
    fn end_past_size_is_clamped() {
        assert_eq!(
            select_range(Some("bytes=90-500"), 100),
            RangeSelection::Partial { start: 90, end: 99 }
        );
    }

    #[test]
    fn suffix_range() {
        assert_eq!(
            select_range(Some("bytes=-25"), 100),
            RangeSelection::Partial { start: 75, end: 99 }
        );
    }

    #[test]
    fn suffix_larger_than_size_starts_at_zero() {
        assert_eq!(
            select_range(Some("bytes=-999"), 100),
            RangeSelection::Partial { start: 0, end: 99 }
        );
    }

    #[test]
    fn start_at_or_past_size_is_unsatisfiable() {
        assert_eq!(
            select_range(Some("bytes=100-"), 100),
            RangeSelection::Unsatisfiable
        );
        assert_eq!(
            select_range(Some("bytes=100-200"), 100),
            RangeSelection::Unsatisfiable
        );
    }

    #[test]
    fn zero_suffix_is_unsatisfiable() {
        assert_eq!(
            select_range(Some("bytes=-0"), 100),
            RangeSelection::Unsatisfiable
        );
    }

    #[test]
    fn reversed_range_is_unsatisfiable() {
        assert_eq!(
            select_range(Some("bytes=50-40"), 100),
            RangeSelection::Unsatisfiable
        );
    }

    #[test]
    fn empty_object_is_unsatisfiable() {
        assert_eq!(
            select_range(Some("bytes=0-"), 0),
            RangeSelection::Unsatisfiable
        );
    }

    #[test]
    fn multipart_range_falls_back_to_full() {
        assert_eq!(
            select_range(Some("bytes=0-1,3-4"), 100),
            RangeSelection::Full
        );
    }

    #[test]
    fn malformed_header_falls_back_to_full() {
        assert_eq!(select_range(Some("nonsense"), 100), RangeSelection::Full);
        assert_eq!(
            select_range(Some("bytes=abc-def"), 100),
            RangeSelection::Full
        );
    }

    #[test]
    fn unsatisfiable_content_range_names_the_size() {
        assert_eq!(unsatisfiable_content_range(1234), "bytes */1234");
    }
}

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
