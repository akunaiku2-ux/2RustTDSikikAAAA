//! File splitting, the part manifest and content hashing (F3).
//!
//! A file is stored in Telegram as a sequence of *parts*; each part is a
//! Telegram document, and inside a part the MTProto upload is a sequence of
//! *chunks*. This crate plans those two levels and keeps the manifest that ties
//! them together.
//!
//! ```text
//! file (size N)
//!   └─ parts of at most ByteSize::MAX_PART (1_900_000_000 B)
//!        └─ chunks of at most MTPROTO_CHUNK_SIZE (512 KiB)
//! ```
//!
//! Nothing here performs I/O: the caller reads the ranges and writes them. That
//! keeps the layout provable without a network or a filesystem.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use tg_core_types::ByteSize;

/// Largest MTProto upload chunk, in bytes.
///
/// Telegram accepts 1 KiB..512 KiB per `upload.saveFilePart` /
/// `upload.saveBigFilePart`; the largest value minimises request count.
pub const MTPROTO_CHUNK_SIZE: u64 = 512 * 1024;
/// Manifest format version.
pub const MANIFEST_VERSION: u32 = 1;
/// Longest stored file name, in bytes. Longer names are rejected so a manifest
/// stays small and a hostile file name cannot bloat the index.
pub const MAX_NAME_LEN: usize = 255;
/// SHA-256 hex length.
pub const SHA256_HEX_LEN: usize = 64;

/// One part of a file: a half-open byte range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartSpec {
    /// Zero-based part index.
    pub index: u32,
    /// First byte offset, inclusive.
    pub start: u64,
    /// Last byte offset, exclusive.
    pub end: u64,
}

impl PartSpec {
    /// Number of bytes in this part.
    pub const fn size(&self) -> u64 {
        self.end - self.start
    }

    /// Whether `offset` falls inside this part.
    pub const fn contains(&self, offset: u64) -> bool {
        offset >= self.start && offset < self.end
    }
}

/// One MTProto upload chunk inside a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkSpec {
    /// Part the chunk belongs to.
    pub part_index: u32,
    /// Zero-based chunk index inside the part.
    pub chunk_index: u32,
    /// First byte offset within the file, inclusive.
    pub start: u64,
    /// Last byte offset within the file, exclusive.
    pub end: u64,
}

impl ChunkSpec {
    /// Number of bytes in this chunk.
    pub const fn size(&self) -> u64 {
        self.end - self.start
    }
}

/// Plans the parts for a file of `file_size` bytes.
///
/// A zero-byte file still yields one empty part, because it still needs one
/// Telegram document to exist. Every part except the last is exactly
/// [`ByteSize::MAX_PART`] bytes.
///
/// # Errors
///
/// Returns [`ChunkError::TooManyParts`] if the file would need more than
/// `u32::MAX + 1` parts (about 8 exabytes).
pub fn plan_parts(file_size: u64) -> Result<Vec<PartSpec>, ChunkError> {
    if file_size == 0 {
        return Ok(vec![PartSpec {
            index: 0,
            start: 0,
            end: 0,
        }]);
    }
    let part_count = file_size.div_ceil(ByteSize::MAX_PART);
    let mut parts = Vec::with_capacity(part_count.min(u32::MAX as u64 + 1) as usize);
    for index in 0..part_count {
        let index = u32::try_from(index).map_err(|_| ChunkError::TooManyParts(part_count))?;
        let start = index as u64 * ByteSize::MAX_PART;
        let end = (start + ByteSize::MAX_PART).min(file_size);
        parts.push(PartSpec { index, start, end });
    }
    Ok(parts)
}

/// Plans the MTProto chunks inside one part.
///
/// A zero-byte part yields one empty chunk, mirroring [`plan_parts`].
///
/// # Errors
///
/// Returns [`ChunkError::TooManyChunks`] if the part would need more than
/// `u32::MAX + 1` chunks (about 2 exabytes).
pub fn plan_chunks(part: &PartSpec) -> Result<Vec<ChunkSpec>, ChunkError> {
    let size = part.size();
    if size == 0 {
        return Ok(vec![ChunkSpec {
            part_index: part.index,
            chunk_index: 0,
            start: part.start,
            end: part.start,
        }]);
    }
    let chunk_count = size.div_ceil(MTPROTO_CHUNK_SIZE);
    let mut chunks = Vec::with_capacity(chunk_count.min(u32::MAX as u64 + 1) as usize);
    for chunk_index in 0..chunk_count {
        let chunk_index =
            u32::try_from(chunk_index).map_err(|_| ChunkError::TooManyChunks(chunk_count))?;
        let start = part.start + chunk_index as u64 * MTPROTO_CHUNK_SIZE;
        let end = (start + MTPROTO_CHUNK_SIZE).min(part.end);
        chunks.push(ChunkSpec {
            part_index: part.index,
            chunk_index,
            start,
            end,
        });
    }
    Ok(chunks)
}

/// Plans every chunk of every part of a file, in upload order.
///
/// # Errors
///
/// Propagates [`plan_parts`] and [`plan_chunks`] errors.
pub fn plan_all_chunks(file_size: u64) -> Result<Vec<ChunkSpec>, ChunkError> {
    let mut out = Vec::new();
    for part in plan_parts(file_size)? {
        out.extend(plan_chunks(&part)?);
    }
    Ok(out)
}

/// Returns the part index that holds `offset`.
///
/// `part_size` must be non-zero; the caller gets [`ChunkError::BadPartSize`]
/// otherwise.
pub fn part_index_at(offset: u64, part_size: u64) -> Result<u32, ChunkError> {
    if part_size == 0 {
        return Err(ChunkError::BadPartSize);
    }
    u32::try_from(offset / part_size).map_err(|_| ChunkError::TooManyParts(offset / part_size))
}

/// One part's recorded facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartEntry {
    /// Zero-based part index.
    pub index: u32,
    /// Part size in bytes.
    pub size: u64,
    /// SHA-256 hex of the *plaintext* part.
    pub sha256: String,
}

/// The stored description of a split file.
///
/// Names, sizes and hashes are stored in the manifest; Telegram only carries
/// the bytes. The manifest is JSON so it can be embedded in a message caption or
/// a separate small document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// Manifest format version, currently [`MANIFEST_VERSION`].
    pub version: u32,
    /// File name as shown in the UI.
    pub name: String,
    /// Total plaintext size in bytes.
    pub size: u64,
    /// Part size used for planning, normally [`ByteSize::MAX_PART`].
    pub part_size: u64,
    /// SHA-256 hex of the whole plaintext file.
    pub sha256: String,
    /// Parts in index order.
    pub parts: Vec<PartEntry>,
}

/// Errors from manifest construction and validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChunkError {
    /// The manifest version is not supported.
    UnsupportedVersion(u32),
    /// The file name is empty.
    EmptyName,
    /// The file name is longer than [`MAX_NAME_LEN`].
    NameTooLong(usize),
    /// A part size of zero was given.
    BadPartSize,
    /// The file would need more parts than a `u32` index can hold.
    TooManyParts(u64),
    /// A part would need more chunks than a `u32` index can hold.
    TooManyChunks(u64),
    /// The declared part count does not match the sizes.
    PartCount {
        /// Number of parts implied by `size` and `part_size`.
        expected: u32,
        /// Number of parts present.
        actual: u32,
    },
    /// The requested part index is not in the manifest.
    UnknownPart(u32),
    /// Parts are not numbered `0..n` without gaps.
    PartIndex {
        /// Expected index.
        expected: u32,
        /// Index found.
        found: u32,
    },
    /// A part exceeds the declared part size.
    PartTooLarge {
        /// Offending part index.
        index: u32,
        /// Its size.
        size: u64,
        /// Declared limit.
        limit: u64,
    },
    /// The declared total size does not equal the sum of the parts.
    SizeMismatch {
        /// Declared `size`.
        declared: u64,
        /// Sum of the part sizes.
        actual: u64,
    },
    /// A part hash is not a 64-character hex string.
    BadHash {
        /// Offending part index.
        index: u32,
    },
    /// The manifest is not valid JSON.
    Json(String),
}

impl std::fmt::Display for ChunkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedVersion(v) => write!(f, "unsupported manifest version {v}"),
            Self::EmptyName => write!(f, "manifest name is empty"),
            Self::NameTooLong(len) => write!(f, "manifest name is {len} bytes, max {MAX_NAME_LEN}"),
            Self::BadPartSize => write!(f, "part size must be non-zero"),
            Self::TooManyParts(count) => write!(f, "file would need {count} parts"),
            Self::TooManyChunks(count) => write!(f, "part would need {count} chunks"),
            Self::PartCount { expected, actual } => {
                write!(f, "manifest declares {expected} parts but has {actual}")
            }
            Self::UnknownPart(index) => write!(f, "manifest has no part {index}"),
            Self::PartIndex { expected, found } => {
                write!(f, "expected part {expected}, found part {found}")
            }
            Self::PartTooLarge { index, size, limit } => {
                write!(f, "part {index} is {size} bytes, limit is {limit}")
            }
            Self::SizeMismatch { declared, actual } => {
                write!(
                    f,
                    "manifest declares {declared} bytes but parts sum to {actual}"
                )
            }
            Self::BadHash { index } => write!(f, "part {index} has a malformed SHA-256"),
            Self::Json(err) => write!(f, "manifest is not valid JSON: {err}"),
        }
    }
}

impl std::error::Error for ChunkError {}

impl Manifest {
    /// Builds a manifest for a file whose parts have already been hashed.
    ///
    /// `part_hashes` must contain one SHA-256 hex string per planned part, in
    /// order. Use [`plan_parts`] to know how many.
    pub fn new(
        name: &str,
        size: u64,
        part_hashes: &[String],
        file_hash: &str,
    ) -> Result<Self, ChunkError> {
        if name.is_empty() {
            return Err(ChunkError::EmptyName);
        }
        if name.len() > MAX_NAME_LEN {
            return Err(ChunkError::NameTooLong(name.len()));
        }
        let parts_spec = plan_parts(size)?;
        if parts_spec.len() != part_hashes.len() {
            return Err(ChunkError::PartCount {
                expected: parts_spec.len() as u32,
                actual: part_hashes.len() as u32,
            });
        }
        let parts = parts_spec
            .iter()
            .zip(part_hashes)
            .map(|(spec, sha256)| PartEntry {
                index: spec.index,
                size: spec.size(),
                sha256: sha256.clone(),
            })
            .collect();
        let manifest = Self {
            version: MANIFEST_VERSION,
            name: name.to_string(),
            size,
            part_size: ByteSize::MAX_PART,
            sha256: file_hash.to_string(),
            parts,
        };
        manifest.verify()?;
        Ok(manifest)
    }

    /// Checks the manifest's internal consistency.
    pub fn verify(&self) -> Result<(), ChunkError> {
        if self.version != MANIFEST_VERSION {
            return Err(ChunkError::UnsupportedVersion(self.version));
        }
        if self.name.is_empty() {
            return Err(ChunkError::EmptyName);
        }
        if self.name.len() > MAX_NAME_LEN {
            return Err(ChunkError::NameTooLong(self.name.len()));
        }
        if self.part_size == 0 {
            return Err(ChunkError::BadPartSize);
        }
        let expected = if self.size == 0 {
            1
        } else {
            self.size.div_ceil(self.part_size) as u32
        };
        if self.parts.len() != expected as usize {
            return Err(ChunkError::PartCount {
                expected,
                actual: self.parts.len() as u32,
            });
        }
        let mut total = 0u64;
        for (position, part) in self.parts.iter().enumerate() {
            let index = position as u32;
            if part.index != index {
                return Err(ChunkError::PartIndex {
                    expected: index,
                    found: part.index,
                });
            }
            let is_last = position + 1 == self.parts.len();
            if !is_last && part.size != self.part_size {
                return Err(ChunkError::PartTooLarge {
                    index,
                    size: part.size,
                    limit: self.part_size,
                });
            }
            if part.size > self.part_size {
                return Err(ChunkError::PartTooLarge {
                    index,
                    size: part.size,
                    limit: self.part_size,
                });
            }
            if !is_hex_digest(&part.sha256) {
                return Err(ChunkError::BadHash { index });
            }
            total = total
                .checked_add(part.size)
                .ok_or(ChunkError::SizeMismatch {
                    declared: self.size,
                    actual: u64::MAX,
                })?;
        }
        if total != self.size {
            return Err(ChunkError::SizeMismatch {
                declared: self.size,
                actual: total,
            });
        }
        if !is_hex_digest(&self.sha256) {
            return Err(ChunkError::BadHash { index: u32::MAX });
        }
        Ok(())
    }

    /// Serialises the manifest to JSON.
    pub fn to_json(&self) -> Result<String, ChunkError> {
        serde_json::to_string(self).map_err(|err| ChunkError::Json(err.to_string()))
    }

    /// Parses and validates a manifest.
    pub fn from_json(text: &str) -> Result<Self, ChunkError> {
        let manifest: Self =
            serde_json::from_str(text).map_err(|err| ChunkError::Json(err.to_string()))?;
        manifest.verify()?;
        Ok(manifest)
    }

    /// Plans the chunks for one of this manifest's parts.
    ///
    /// # Errors
    ///
    /// Propagates [`plan_chunks`] errors.
    pub fn chunks_for_part(&self, index: u32) -> Result<Vec<ChunkSpec>, ChunkError> {
        let part = self
            .parts
            .iter()
            .find(|part| part.index == index)
            .ok_or(ChunkError::UnknownPart(index))?;
        plan_chunks(&PartSpec {
            index: part.index,
            start: 0,
            end: part.size,
        })
    }

    /// Total number of chunks across all parts.
    pub fn chunk_count(&self) -> u64 {
        self.parts
            .iter()
            .map(|part| {
                if part.size == 0 {
                    1
                } else {
                    part.size.div_ceil(MTPROTO_CHUNK_SIZE)
                }
            })
            .sum()
    }
}

fn is_hex_digest(value: &str) -> bool {
    value.len() == SHA256_HEX_LEN && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Incremental SHA-256 over a stream of chunks.
#[derive(Debug, Clone, Default)]
pub struct Hasher(Sha256);

impl Hasher {
    /// Starts a new hash.
    pub fn new() -> Self {
        Self(Sha256::new())
    }

    /// Absorbs bytes.
    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    /// Finishes and returns the hex digest.
    pub fn finalize_hex(self) -> String {
        hex_lower(self.0.finalize().as_slice())
    }
}

/// SHA-256 hex of a whole buffer.
pub fn sha256_hex(data: &[u8]) -> String {
    hex_lower(Sha256::digest(data).as_slice())
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

const _: () = assert!(
    MTPROTO_CHUNK_SIZE <= 512 * 1024,
    "MTProto chunk size must stay within Telegram's 512 KiB limit",
);

const _: () = assert!(
    ByteSize::MAX_PART < 2_000_000_000,
    "part size must stay below the Telegram 2 GB object limit",
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_byte_file_is_one_empty_part() {
        let parts = plan_parts(0).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].size(), 0);
        assert!(!parts[0].contains(0));
    }

    #[test]
    fn small_file_is_one_full_part() {
        let parts = plan_parts(1024).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(
            parts[0],
            PartSpec {
                index: 0,
                start: 0,
                end: 1024
            }
        );
        assert!(parts[0].contains(0));
        assert!(parts[0].contains(1023));
    }

    #[test]
    fn exact_multiple_has_no_short_last_part() {
        let parts = plan_parts(ByteSize::MAX_PART * 2).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].start, 0);
        assert_eq!(parts[0].end, ByteSize::MAX_PART);
        assert_eq!(parts[1].start, ByteSize::MAX_PART);
        assert_eq!(parts[1].end, ByteSize::MAX_PART * 2);
        assert_eq!(parts[1].size(), ByteSize::MAX_PART);
    }

    #[test]
    fn non_multiple_ends_with_a_short_part() {
        let parts = plan_parts(ByteSize::MAX_PART + 1).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[1].size(), 1);
        assert_eq!(parts[1].start, ByteSize::MAX_PART);
    }

    #[test]
    fn part_ranges_are_contiguous_and_ordered() {
        let size = ByteSize::MAX_PART * 3 + 7;
        let parts = plan_parts(size).unwrap();
        assert_eq!(parts.len(), 4);
        for (position, part) in parts.iter().enumerate() {
            assert_eq!(part.index as usize, position);
            if position > 0 {
                assert_eq!(part.start, parts[position - 1].end);
            }
        }
        assert_eq!(parts.last().unwrap().end, size);
    }

    #[test]
    fn zero_byte_part_is_one_empty_chunk() {
        let chunks = plan_chunks(&PartSpec {
            index: 0,
            start: 0,
            end: 0,
        })
        .unwrap();
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].size(), 0);
        assert_eq!(chunks[0].part_index, 0);
        assert_eq!(chunks[0].chunk_index, 0);
    }

    #[test]
    fn chunks_fill_a_part_and_keep_offsets() {
        let part = PartSpec {
            index: 2,
            start: 5_000,
            end: 5_000 + MTPROTO_CHUNK_SIZE * 2 + 10,
        };
        let chunks = plan_chunks(&part).unwrap();
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].size(), MTPROTO_CHUNK_SIZE);
        assert_eq!(chunks[0].start, 5_000);
        assert_eq!(chunks[1].start, 5_000 + MTPROTO_CHUNK_SIZE);
        assert_eq!(chunks[2].size(), 10);
        assert_eq!(chunks[2].end, part.end);
        for chunk in &chunks {
            assert_eq!(chunk.part_index, 2);
        }
    }

    #[test]
    fn all_chunks_cover_the_whole_file_once() {
        let size = ByteSize::MAX_PART + MTPROTO_CHUNK_SIZE * 2;
        let chunks = plan_all_chunks(size).unwrap();
        let total: u64 = chunks.iter().map(ChunkSpec::size).sum();
        assert_eq!(total, size);
        assert_eq!(chunks[0].start, 0);
        assert_eq!(chunks.last().unwrap().end, size);
        let expected = ByteSize::MAX_PART.div_ceil(MTPROTO_CHUNK_SIZE) + 2;
        assert_eq!(chunks.len() as u64, expected);
    }

    #[test]
    fn part_index_lookup() {
        assert_eq!(part_index_at(0, ByteSize::MAX_PART).unwrap(), 0);
        assert_eq!(
            part_index_at(ByteSize::MAX_PART - 1, ByteSize::MAX_PART).unwrap(),
            0
        );
        assert_eq!(
            part_index_at(ByteSize::MAX_PART, ByteSize::MAX_PART).unwrap(),
            1
        );
        assert_eq!(part_index_at(0, 0), Err(ChunkError::BadPartSize));
    }

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn incremental_hasher_matches_one_shot() {
        let data: Vec<u8> = (0..10_000u32).map(|i| (i % 256) as u8).collect();
        let mut hasher = Hasher::new();
        for byte in &data {
            hasher.update(std::slice::from_ref(byte));
        }
        assert_eq!(hasher.finalize_hex(), sha256_hex(&data));
    }

    fn hash(value: u8) -> String {
        sha256_hex(&[value])
    }

    #[test]
    fn manifest_round_trips_through_json() {
        let size = ByteSize::MAX_PART + 5;
        let hashes = vec![hash(1), hash(2)];
        let manifest = Manifest::new("video.mp4", size, &hashes, &hash(9)).unwrap();
        let json = manifest.to_json().unwrap();
        let parsed = Manifest::from_json(&json).unwrap();
        assert_eq!(parsed, manifest);
        assert_eq!(parsed.part_size, ByteSize::MAX_PART);
        let expected = ByteSize::MAX_PART.div_ceil(MTPROTO_CHUNK_SIZE) + 1;
        assert_eq!(parsed.chunk_count(), expected);
    }

    #[test]
    fn manifest_rejects_a_short_part_list() {
        let err = Manifest::new("a", ByteSize::MAX_PART + 1, &[hash(1)], &hash(2)).unwrap_err();
        assert_eq!(
            err,
            ChunkError::PartCount {
                expected: 2,
                actual: 1
            }
        );
    }

    #[test]
    fn manifest_rejects_an_empty_name() {
        assert_eq!(
            Manifest::new("", 10, &[hash(1)], &hash(2)).unwrap_err(),
            ChunkError::EmptyName
        );
    }

    #[test]
    fn manifest_rejects_an_overlong_name() {
        let name = "a".repeat(MAX_NAME_LEN + 1);
        assert_eq!(
            Manifest::new(&name, 10, &[hash(1)], &hash(2)).unwrap_err(),
            ChunkError::NameTooLong(MAX_NAME_LEN + 1)
        );
    }

    #[test]
    fn manifest_rejects_a_wrong_total_size() {
        let mut manifest = Manifest::new("a", 10, &[hash(1)], &hash(2)).unwrap();
        manifest.size = 11;
        assert_eq!(
            manifest.verify(),
            Err(ChunkError::SizeMismatch {
                declared: 11,
                actual: 10
            })
        );
    }

    #[test]
    fn manifest_rejects_a_gap_in_part_indices() {
        let mut manifest = Manifest::new("a", 10, &[hash(1)], &hash(2)).unwrap();
        manifest.parts[0].index = 3;
        assert_eq!(
            manifest.verify(),
            Err(ChunkError::PartIndex {
                expected: 0,
                found: 3
            })
        );
    }

    #[test]
    fn manifest_rejects_a_malformed_hash() {
        let mut manifest = Manifest::new("a", 10, &[hash(1)], &hash(2)).unwrap();
        manifest.parts[0].sha256 = "zz".to_string();
        assert_eq!(manifest.verify(), Err(ChunkError::BadHash { index: 0 }));
    }

    #[test]
    fn manifest_rejects_an_unknown_version() {
        let mut manifest = Manifest::new("a", 10, &[hash(1)], &hash(2)).unwrap();
        manifest.version = 99;
        assert_eq!(manifest.verify(), Err(ChunkError::UnsupportedVersion(99)));
    }

    #[test]
    fn manifest_rejects_invalid_json() {
        assert!(matches!(
            Manifest::from_json("{not json"),
            Err(ChunkError::Json(_))
        ));
    }

    #[test]
    fn chunks_for_part_matches_the_part_size() {
        let size = MTPROTO_CHUNK_SIZE * 2 + 5;
        let manifest = Manifest::new("a", size, &[hash(1)], &hash(2)).unwrap();
        let chunks = manifest.chunks_for_part(0).unwrap();
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[2].size(), 5);
        assert_eq!(
            manifest.chunks_for_part(1).unwrap_err(),
            ChunkError::UnknownPart(1)
        );
    }

    #[test]
    fn zero_size_manifest_is_valid() {
        let manifest = Manifest::new("empty.bin", 0, &[hash(0)], &hash(3)).unwrap();
        assert_eq!(manifest.parts.len(), 1);
        assert_eq!(manifest.parts[0].size, 0);
        assert_eq!(manifest.chunk_count(), 1);
    }
}
