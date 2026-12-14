//! Preparing one part for upload (`docs/SYNC_SPEC.md` §4, §7).
//!
//! A part is encrypted before it leaves the device: the plaintext is read in
//! 512 KiB windows, hashed, and streamed into an envelope on disk. The caption
//! describes the **plaintext** part (path, index, size, digest) because that is
//! what the index stores, while the envelope is what Telegram holds.
//!
//! The transport is not involved. A sink calls [`prepare_part`] and then sends
//! the resulting file, so the same preparation is used by a real upload, by a
//! dry run and by a test.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use tg_chunk::{Hasher, MTPROTO_CHUNK_SIZE};
use tg_crypto::{CryptoError, Key, Sealer};
use tg_index::{format_caption, CaptionError};
use tg_store::PartRow;

/// A part that has been sealed and is ready to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedPart {
    /// Path of the envelope on disk. The caller owns the file.
    pub envelope_path: PathBuf,
    /// Envelope size in bytes, which is what Telegram stores.
    pub envelope_size: u64,
    /// Plaintext part size in bytes.
    pub size: u64,
    /// SHA-256 hex of the plaintext part.
    pub sha256: String,
    /// Caption for the Telegram message.
    pub caption: String,
}

/// A failure while preparing a part.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum UploadError {
    /// Reading the plaintext or writing the envelope failed.
    #[error("io: {0}")]
    Io(String),
    /// The envelope could not be written.
    #[error("crypto: {0}")]
    Crypto(#[from] CryptoError),
    /// The part cannot be described by a caption.
    #[error("caption: {0}")]
    Caption(#[from] CaptionError),
    /// The source ended before the declared part length.
    #[error("short read: expected {expected} bytes, got {actual}")]
    ShortRead {
        /// Declared plaintext length.
        expected: u64,
        /// Bytes actually read.
        actual: u64,
    },
    /// The part is larger than a caption can describe.
    #[error("part is too large for a caption: {0} bytes")]
    TooLarge(u64),
}

impl From<std::io::Error> for UploadError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Seals the next `plaintext_len` bytes of `source` into `envelope_path`.
///
/// The plaintext length must be stated up front because it is authenticated in
/// the envelope header. The reader is consumed in [`MTPROTO_CHUNK_SIZE`] windows
/// and never holds more than one envelope chunk plus one window.
///
/// # Errors
///
/// Returns [`UploadError::ShortRead`] when the source ends early,
/// [`UploadError::Crypto`] when the stream overruns the declared length or the
/// envelope cannot be written, and [`UploadError::Caption`] when the part cannot
/// be described by a caption. A partial envelope left by a failure is removed.
pub fn prepare_part(
    source: &mut impl Read,
    key: &Key,
    drive_path: &str,
    part_index: i64,
    plaintext_len: u64,
    envelope_path: &Path,
) -> Result<PreparedPart, UploadError> {
    prepare(
        source,
        key,
        drive_path,
        part_index,
        plaintext_len,
        envelope_path,
    )
}

/// Seals the `plaintext_len` bytes of `source` starting at `offset`.
///
/// A part is a byte range of the local file, so an uploader seeks to
/// [`PartSpec::start`] first. See [`prepare_part`] for the rest of the contract.
///
/// [`PartSpec::start`]: tg_chunk::PartSpec::start
///
/// # Errors
///
/// Returns [`UploadError::Io`] when the seek fails, plus everything
/// [`prepare_part`] can return.
pub fn prepare_part_at(
    source: &mut (impl Read + Seek),
    offset: u64,
    key: &Key,
    drive_path: &str,
    part_index: i64,
    plaintext_len: u64,
    envelope_path: &Path,
) -> Result<PreparedPart, UploadError> {
    source.seek(SeekFrom::Start(offset))?;
    prepare(
        source,
        key,
        drive_path,
        part_index,
        plaintext_len,
        envelope_path,
    )
}

/// The part a file should upload next: the lowest index with no confirmed
/// message. A part that already has a message id is done, so it is skipped.
pub fn next_part(parts: &[PartRow]) -> Option<&PartRow> {
    parts
        .iter()
        .filter(|part| part.message_id.is_none())
        .min_by_key(|part| part.part_index)
}

fn prepare(
    source: &mut dyn Read,
    key: &Key,
    drive_path: &str,
    part_index: i64,
    plaintext_len: u64,
    envelope_path: &Path,
) -> Result<PreparedPart, UploadError> {
    let result = prepare_inner(
        source,
        key,
        drive_path,
        part_index,
        plaintext_len,
        envelope_path,
    );
    if result.is_err() {
        // A partial envelope is never a usable artifact.
        let _ = std::fs::remove_file(envelope_path);
    }
    result
}

fn prepare_inner(
    source: &mut dyn Read,
    key: &Key,
    drive_path: &str,
    part_index: i64,
    plaintext_len: u64,
    envelope_path: &Path,
) -> Result<PreparedPart, UploadError> {
    let file = File::create(envelope_path)?;
    let mut sealer = Sealer::new(file, key, plaintext_len)?;
    let mut hasher = Hasher::new();
    let mut window = vec![0u8; MTPROTO_CHUNK_SIZE as usize];
    let mut read_total = 0u64;

    loop {
        let remaining = plaintext_len - read_total;
        if remaining == 0 {
            break;
        }
        // Never read past the part: the source may hold more than one part.
        let want = remaining.min(window.len() as u64) as usize;
        let filled = read_window(source, &mut window[..want])?;
        if filled == 0 {
            break;
        }
        let bytes = &window[..filled];
        sealer.write(bytes)?;
        hasher.update(bytes);
        read_total += filled as u64;
    }
    if read_total != plaintext_len {
        return Err(UploadError::ShortRead {
            expected: plaintext_len,
            actual: read_total,
        });
    }
    sealer.finish()?;

    let sha256 = hasher.finalize_hex();
    let size = i64::try_from(plaintext_len).map_err(|_| UploadError::TooLarge(plaintext_len))?;
    let caption = format_caption(drive_path, part_index, size, &sha256)?;
    let envelope_size = std::fs::metadata(envelope_path)?.len();

    Ok(PreparedPart {
        envelope_path: envelope_path.to_path_buf(),
        envelope_size,
        size: plaintext_len,
        sha256,
        caption,
    })
}

/// Fills `window` completely, or returns the number of bytes before EOF.
///
/// `Read::read` is allowed to return short reads, so one call is not enough.
fn read_window(source: &mut dyn Read, window: &mut [u8]) -> Result<usize, UploadError> {
    let mut filled = 0usize;
    while filled < window.len() {
        let read = source.read(&mut window[filled..])?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use tg_crypto::{open, ChunkReader};
    use tg_index::parse_caption;

    fn sample(len: usize) -> Vec<u8> {
        (0..len).map(|index| (index % 251) as u8).collect()
    }

    fn temp_path(name: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let index = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut path = std::env::temp_dir();
        path.push(format!(
            "tg-sync-upload-{name}-{}-{index}.env",
            std::process::id()
        ));
        path
    }

    #[test]
    fn a_part_is_sealed_and_described_by_its_plaintext() {
        let key = Key::generate();
        let data = sample(2 * MTPROTO_CHUNK_SIZE as usize + 123);
        let path = temp_path("round-trip");

        let part = prepare_part(
            &mut Cursor::new(&data),
            &key,
            "folder/clip.mp4",
            2,
            data.len() as u64,
            &path,
        )
        .unwrap();

        assert_eq!(part.size, data.len() as u64);
        assert_eq!(part.envelope_size, std::fs::metadata(&path).unwrap().len());
        assert_eq!(
            tg_chunk::sha256_hex(&data),
            part.sha256,
            "the caption digest is the plaintext digest"
        );

        let caption = parse_caption(&part.caption).unwrap();
        assert_eq!(caption.path, "folder/clip.mp4");
        assert_eq!(caption.part_index, 2);
        assert_eq!(caption.size, data.len() as i64);
        assert_eq!(caption.sha256, part.sha256);

        let envelope = std::fs::read(&path).unwrap();
        assert_eq!(open(&envelope, &key).unwrap(), data);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_sealed_part_is_readable_one_chunk_at_a_time() {
        let key = Key::generate();
        let data = sample(3 * 1024 * 1024);
        let path = temp_path("reader");

        prepare_part(
            &mut Cursor::new(&data),
            &key,
            "big.bin",
            0,
            data.len() as u64,
            &path,
        )
        .unwrap();

        let reader = ChunkReader::open(&path, &key).unwrap();
        assert_eq!(reader.chunk_count(), 1);
        assert_eq!(reader.read_chunk(0).unwrap(), data);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn an_empty_part_seals_to_a_header_only_envelope() {
        let key = Key::generate();
        let path = temp_path("empty");

        let part =
            prepare_part(&mut Cursor::new(Vec::new()), &key, "empty.bin", 0, 0, &path).unwrap();

        assert_eq!(part.size, 0);
        assert_eq!(tg_crypto::HEADER_LEN as u64, part.envelope_size);
        assert_eq!(parse_caption(&part.caption).unwrap().size, 0);
        let envelope = std::fs::read(&path).unwrap();
        assert!(open(&envelope, &key).unwrap().is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_source_that_ends_early_is_reported() {
        let key = Key::generate();
        let data = sample(1024);
        let path = temp_path("short");

        let error =
            prepare_part(&mut Cursor::new(&data), &key, "short.bin", 0, 4096, &path).unwrap_err();

        assert_eq!(
            error,
            UploadError::ShortRead {
                expected: 4096,
                actual: 1024
            }
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_byte_range_is_sealed_from_the_middle_of_the_file() {
        let key = Key::generate();
        let data = sample(4 * MTPROTO_CHUNK_SIZE as usize);
        let offset = MTPROTO_CHUNK_SIZE;
        let len = 2 * MTPROTO_CHUNK_SIZE as usize + 7;
        let expected = &data[offset as usize..offset as usize + len];
        let path = temp_path("range");

        let part = prepare_part_at(
            &mut Cursor::new(&data),
            offset,
            &key,
            "folder/clip.mp4",
            1,
            len as u64,
            &path,
        )
        .unwrap();

        assert_eq!(part.size, len as u64);
        assert_eq!(part.sha256, tg_chunk::sha256_hex(expected));
        assert_eq!(
            open(&std::fs::read(&path).unwrap(), &key).unwrap(),
            expected
        );
        assert_eq!(parse_caption(&part.caption).unwrap().part_index, 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_range_past_the_end_is_a_short_read() {
        let key = Key::generate();
        let data = sample(1024);
        let path = temp_path("range-short");

        let error = prepare_part_at(
            &mut Cursor::new(&data),
            512,
            &key,
            "clip.mp4",
            0,
            4096,
            &path,
        )
        .unwrap_err();

        assert_eq!(
            error,
            UploadError::ShortRead {
                expected: 4096,
                actual: 512
            }
        );
        assert!(!path.exists());
    }

    #[test]
    fn the_next_part_is_the_lowest_unconfirmed_index() {
        let parts = vec![part_row(0, Some(7)), part_row(1, None), part_row(2, None)];
        assert_eq!(next_part(&parts).map(|part| part.part_index), Some(1));
    }

    #[test]
    fn the_next_part_ignores_input_order() {
        let parts = vec![part_row(2, None), part_row(0, None), part_row(1, Some(9))];
        assert_eq!(next_part(&parts).map(|part| part.part_index), Some(0));
    }

    #[test]
    fn a_fully_confirmed_file_has_no_next_part() {
        let parts = vec![part_row(0, Some(7)), part_row(1, Some(8))];
        assert!(next_part(&parts).is_none());
    }

    fn part_row(part_index: i64, message_id: Option<i64>) -> PartRow {
        PartRow {
            file_id: 1,
            part_index,
            size: 1,
            sha256: "ab".to_owned(),
            message_id,
        }
    }

    #[test]
    fn an_empty_drive_path_has_no_caption() {
        let key = Key::generate();
        let data = sample(64);
        let path = temp_path("no-path");

        let error = prepare_part(
            &mut Cursor::new(&data),
            &key,
            "",
            0,
            data.len() as u64,
            &path,
        )
        .unwrap_err();

        assert!(matches!(
            error,
            UploadError::Caption(CaptionError::EmptyPath)
        ));
        let _ = std::fs::remove_file(&path);
    }
}
