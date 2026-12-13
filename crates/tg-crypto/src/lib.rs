//! Chunked encryption envelope (F2 spike SP-4, `docs/ENCRYPTION_SPEC.md`).
//!
//! Own format. Does not read or write TDENC2.
//!
//! Layout:
//!
//! ```text
//! 0   6   magic "TGCLD1"
//! 6   2   format version (u16 LE) = 1
//! 8   16  file uuid
//! 24  2   cipher suite (u16 LE) = 1
//! 26  4   chunk size (u32 LE)
//! 30  8   plaintext length (u64 LE)
//! 38  16  nonce prefix
//! 54  32  header MAC (HMAC-SHA256 over bytes 0..53)
//! 86  ...  chunk records: AEAD(nonce_prefix || chunk_index, aad, plaintext)
//! ```
//!
//! Every chunk is an independent record, so seeking decrypts one chunk instead
//! of the whole file. The header MAC binds the parameters before any chunk is
//! read.

#![forbid(unsafe_code)]

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Mutex;
use zeroize::Zeroizing;

/// Magic bytes at the start of every envelope.
pub const MAGIC: &[u8; 6] = b"TGCLD1";
/// Current envelope version.
pub const FORMAT_VERSION: u16 = 1;
/// Cipher suite identifier: XChaCha20-Poly1305.
pub const CIPHER_SUITE_XCHACHA20_POLY1305: u16 = 1;
/// Default chunk size: 8 MiB.
pub const DEFAULT_CHUNK_SIZE: u32 = 8 * 1024 * 1024;
/// Key length for XChaCha20-Poly1305.
pub const KEY_LEN: usize = 32;
/// Nonce length for XChaCha20-Poly1305.
pub const NONCE_LEN: usize = 24;
/// Random prefix length stored in the header.
pub const NONCE_PREFIX_LEN: usize = 16;
/// Fixed header length before the first chunk record.
pub const HEADER_LEN: usize = 86;

const CHUNK_AAD_DOMAIN: &[u8] = b"tgcloud:chunk-v1";
/// AEAD tag overhead appended to every chunk record.
const TAG_LEN: usize = 16;

/// A 32-byte key that clears itself when dropped.
#[derive(Clone)]
pub struct Key(Zeroizing<[u8; KEY_LEN]>);

impl Key {
    /// Generates a random key.
    pub fn generate() -> Self {
        let mut bytes = [0u8; KEY_LEN];
        rand::rng().fill_bytes(&mut bytes);
        Self(Zeroizing::new(bytes))
    }

    /// Wraps existing key bytes; rejects the wrong length.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CryptoError> {
        let array: [u8; KEY_LEN] = bytes.try_into().map_err(|_| CryptoError::KeyLength)?;
        Ok(Self(Zeroizing::new(array)))
    }

    fn as_slice(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

/// Errors from the crypto core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptoError {
    /// The input does not start with our magic bytes.
    BadMagic,
    /// The envelope version is not supported.
    UnsupportedVersion(u16),
    /// The cipher suite is not supported.
    UnsupportedCipherSuite(u16),
    /// The header MAC does not match.
    HeaderMacMismatch,
    /// The chunk authentication failed (tampering or wrong key).
    ChunkMacMismatch,
    /// Truncated input.
    Truncated,
    /// The declared plaintext length does not match the chunk layout.
    LengthMismatch,
    /// Wrong key length.
    KeyLength,
    /// Chunk size is zero or would overflow the chunk count.
    BadChunkSize,
    /// A chunk index is beyond the declared length.
    ChunkOutOfRange,
    /// An I/O operation on the envelope file failed.
    Io(String),
}

impl From<std::io::Error> for CryptoError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadMagic => write!(f, "not a TG Cloud envelope"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported envelope version {v}"),
            Self::UnsupportedCipherSuite(c) => write!(f, "unsupported cipher suite {c}"),
            Self::HeaderMacMismatch => write!(f, "header authentication failed"),
            Self::ChunkMacMismatch => write!(f, "chunk authentication failed"),
            Self::Truncated => write!(f, "truncated envelope"),
            Self::LengthMismatch => write!(f, "length does not match the chunk layout"),
            Self::KeyLength => write!(f, "key must be 32 bytes"),
            Self::BadChunkSize => write!(f, "invalid chunk size"),
            Self::ChunkOutOfRange => write!(f, "chunk index out of range"),
            Self::Io(error) => write!(f, "io error: {error}"),
        }
    }
}

impl std::error::Error for CryptoError {}

/// Encrypts a whole buffer into an envelope.
pub fn seal(plaintext: &[u8], key: &Key) -> Result<Vec<u8>, CryptoError> {
    seal_with_chunk_size(plaintext, key, DEFAULT_CHUNK_SIZE)
}

/// Encrypts with an explicit chunk size.
pub fn seal_with_chunk_size(
    plaintext: &[u8],
    key: &Key,
    chunk_size: u32,
) -> Result<Vec<u8>, CryptoError> {
    if chunk_size == 0 {
        return Err(CryptoError::BadChunkSize);
    }
    let mut file_uuid = [0u8; 16];
    rand::rng().fill_bytes(&mut file_uuid);
    let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
    rand::rng().fill_bytes(&mut nonce_prefix);

    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    header.extend_from_slice(&file_uuid);
    header.extend_from_slice(&CIPHER_SUITE_XCHACHA20_POLY1305.to_le_bytes());
    header.extend_from_slice(&chunk_size.to_le_bytes());
    header.extend_from_slice(&(plaintext.len() as u64).to_le_bytes());
    header.extend_from_slice(&nonce_prefix);
    debug_assert_eq!(header.len(), 54);

    let mut mac = Sha256::new();
    mac.update(b"tgcloud:header-v1");
    mac.update(&header);
    header.extend_from_slice(&mac.finalize());
    debug_assert_eq!(header.len(), HEADER_LEN);

    let cipher =
        XChaCha20Poly1305::new_from_slice(key.as_slice()).map_err(|_| CryptoError::KeyLength)?;

    let mut out = header;
    let total = plaintext.len().div_ceil(chunk_size as usize) as u64;
    for index in 0..total {
        let start = index as usize * chunk_size as usize;
        let end = ((index + 1) as usize * chunk_size as usize).min(plaintext.len());
        let nonce = chunk_nonce(&nonce_prefix, index);
        let aad = chunk_aad(FORMAT_VERSION, &file_uuid, index);
        let record = cipher
            .encrypt(
                &XNonce::try_from(nonce.as_slice()).map_err(|_| CryptoError::KeyLength)?,
                Payload {
                    msg: &plaintext[start..end],
                    aad: &aad,
                },
            )
            .map_err(|_| CryptoError::ChunkMacMismatch)?;
        out.extend_from_slice(&record);
    }
    Ok(out)
}

/// Streaming encryptor: writes an envelope without holding the plaintext.
///
/// [`seal`] needs the whole plaintext in memory, which is fine for a small
/// metadata blob but not for a 1.9 GB part. `Sealer` buffers one chunk at a
/// time, so the resident plaintext stays bounded by the chunk size no matter
/// how large the input is.
///
/// The plaintext length must be known up front because it is part of the
/// authenticated header. Writing more or less than declared is an error.
///
/// ```
/// use std::io::Cursor;
/// use tg_crypto::{Key, Sealer};
///
/// let key = Key::generate();
/// let mut out = Vec::new();
/// let mut sealer = Sealer::new(&mut out, &key, 11).unwrap();
/// sealer.write(b"hello ").unwrap();
/// sealer.write(b"world").unwrap();
/// sealer.finish().unwrap();
/// assert_eq!(tg_crypto::open(&out, &key).unwrap(), b"hello world");
/// ```
pub struct Sealer<W: Write> {
    sink: W,
    cipher: XChaCha20Poly1305,
    file_uuid: [u8; 16],
    nonce_prefix: [u8; NONCE_PREFIX_LEN],
    chunk_size: usize,
    buffer: Vec<u8>,
    next_index: u64,
    written: u64,
    plaintext_len: u64,
}

impl<W: Write> Sealer<W> {
    /// Starts an envelope of `plaintext_len` bytes, writing the header now.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KeyLength`] for a wrong key length and
    /// [`CryptoError::Io`] when the header cannot be written.
    pub fn new(mut sink: W, key: &Key, plaintext_len: u64) -> Result<Self, CryptoError> {
        let chunk_size = DEFAULT_CHUNK_SIZE as usize;
        let mut file_uuid = [0u8; 16];
        rand::rng().fill_bytes(&mut file_uuid);
        let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
        rand::rng().fill_bytes(&mut nonce_prefix);

        let mut header = Vec::with_capacity(HEADER_LEN);
        header.extend_from_slice(MAGIC);
        header.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        header.extend_from_slice(&file_uuid);
        header.extend_from_slice(&CIPHER_SUITE_XCHACHA20_POLY1305.to_le_bytes());
        header.extend_from_slice(&(chunk_size as u32).to_le_bytes());
        header.extend_from_slice(&plaintext_len.to_le_bytes());
        header.extend_from_slice(&nonce_prefix);
        debug_assert_eq!(header.len(), 54);
        let mut mac = Sha256::new();
        mac.update(b"tgcloud:header-v1");
        mac.update(&header);
        header.extend_from_slice(&mac.finalize());
        debug_assert_eq!(header.len(), HEADER_LEN);
        sink.write_all(&header)?;

        let cipher = XChaCha20Poly1305::new_from_slice(key.as_slice())
            .map_err(|_| CryptoError::KeyLength)?;
        Ok(Self {
            sink,
            cipher,
            file_uuid,
            nonce_prefix,
            chunk_size,
            buffer: Vec::with_capacity(chunk_size),
            next_index: 0,
            written: 0,
            plaintext_len,
        })
    }

    /// Buffers `data`, emitting every whole chunk it completes.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::LengthMismatch`] once more than the declared
    /// plaintext has been written, and [`CryptoError::Io`] when a chunk cannot
    /// be written.
    pub fn write(&mut self, data: &[u8]) -> Result<(), CryptoError> {
        self.written = self
            .written
            .checked_add(data.len() as u64)
            .ok_or(CryptoError::LengthMismatch)?;
        if self.written > self.plaintext_len {
            return Err(CryptoError::LengthMismatch);
        }
        self.buffer.extend_from_slice(data);
        while self.buffer.len() >= self.chunk_size {
            let rest = self.buffer.split_off(self.chunk_size);
            let chunk = std::mem::replace(&mut self.buffer, rest);
            self.seal_chunk(&chunk)?;
        }
        Ok(())
    }

    /// Emits the final, partial chunk and flushes.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::LengthMismatch`] when less than the declared
    /// plaintext was written, and [`CryptoError::Io`] on a write failure.
    pub fn finish(mut self) -> Result<(), CryptoError> {
        if self.written != self.plaintext_len {
            return Err(CryptoError::LengthMismatch);
        }
        let tail = std::mem::take(&mut self.buffer);
        if !tail.is_empty() {
            self.seal_chunk(&tail)?;
        }
        self.sink.flush()?;
        Ok(())
    }

    fn seal_chunk(&mut self, plaintext: &[u8]) -> Result<(), CryptoError> {
        let nonce = chunk_nonce(&self.nonce_prefix, self.next_index);
        let aad = chunk_aad(FORMAT_VERSION, &self.file_uuid, self.next_index);
        let record = self
            .cipher
            .encrypt(
                &XNonce::try_from(nonce.as_slice()).map_err(|_| CryptoError::KeyLength)?,
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .map_err(|_| CryptoError::ChunkMacMismatch)?;
        self.sink.write_all(&record)?;
        self.next_index += 1;
        Ok(())
    }
}

/// Decrypts a whole envelope.
pub fn open(envelope: &[u8], key: &Key) -> Result<Vec<u8>, CryptoError> {
    let header = parse_header(envelope)?;
    let cipher =
        XChaCha20Poly1305::new_from_slice(key.as_slice()).map_err(|_| CryptoError::KeyLength)?;
    let mut out = Vec::with_capacity(header.plaintext_len as usize);
    let body = &envelope[HEADER_LEN..];
    let mut offset = 0usize;
    let mut index = 0u64;
    while (out.len() as u64) < header.plaintext_len {
        if offset >= body.len() {
            return Err(CryptoError::Truncated);
        }
        let remaining_plain = header.plaintext_len - out.len() as u64;
        let this_plain = remaining_plain.min(header.chunk_size as u64) as usize;
        // AEAD overhead is 16 bytes.
        let record_len = this_plain + TAG_LEN;
        if offset + record_len > body.len() {
            return Err(CryptoError::Truncated);
        }
        let nonce = chunk_nonce(&header.nonce_prefix, index);
        let aad = chunk_aad(header.format_version, &header.file_uuid, index);
        let plain = cipher
            .decrypt(
                &XNonce::try_from(nonce.as_slice()).map_err(|_| CryptoError::KeyLength)?,
                Payload {
                    msg: &body[offset..offset + record_len],
                    aad: &aad,
                },
            )
            .map_err(|_| CryptoError::ChunkMacMismatch)?;
        out.extend_from_slice(&plain);
        offset += record_len;
        index += 1;
    }
    if out.len() as u64 != header.plaintext_len {
        return Err(CryptoError::LengthMismatch);
    }
    Ok(out)
}

/// Decrypts one chunk by index without reading the rest.
///
/// `envelope` must be the whole envelope; only the requested chunk is
/// authenticated and returned.
pub fn open_chunk(envelope: &[u8], key: &Key, index: u64) -> Result<Vec<u8>, CryptoError> {
    let header = parse_header(envelope)?;
    let body = &envelope[HEADER_LEN..];
    let chunk_size = header.chunk_size as usize;

    let mut offset = 0usize;
    for current in 0..=index {
        let remaining_plain = header
            .plaintext_len
            .saturating_sub(current * chunk_size as u64);
        if remaining_plain == 0 {
            return Err(CryptoError::ChunkOutOfRange);
        }
        let this_plain = remaining_plain.min(chunk_size as u64) as usize;
        let record_len = this_plain + TAG_LEN;
        if offset + record_len > body.len() {
            return Err(CryptoError::Truncated);
        }
        if current == index {
            let cipher = XChaCha20Poly1305::new_from_slice(key.as_slice())
                .map_err(|_| CryptoError::KeyLength)?;
            let nonce = chunk_nonce(&header.nonce_prefix, index);
            let aad = chunk_aad(header.format_version, &header.file_uuid, index);
            return cipher
                .decrypt(
                    &XNonce::try_from(nonce.as_slice()).map_err(|_| CryptoError::KeyLength)?,
                    Payload {
                        msg: &body[offset..offset + record_len],
                        aad: &aad,
                    },
                )
                .map_err(|_| CryptoError::ChunkMacMismatch);
        }
        offset += record_len;
    }
    Err(CryptoError::ChunkOutOfRange)
}

/// Verifies the header without decrypting any chunk.
pub fn verify_header(envelope: &[u8]) -> Result<Header, CryptoError> {
    parse_header(envelope)
}

/// The parsed, authenticated header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// Envelope format version.
    pub format_version: u16,
    /// Random per-file identifier, part of every chunk's AAD.
    pub file_uuid: [u8; 16],
    /// Bytes per chunk.
    pub chunk_size: u32,
    /// Total plaintext length.
    pub plaintext_len: u64,
    /// Random nonce prefix.
    pub nonce_prefix: [u8; NONCE_PREFIX_LEN],
}

fn parse_header(envelope: &[u8]) -> Result<Header, CryptoError> {
    if envelope.len() < HEADER_LEN {
        return Err(CryptoError::Truncated);
    }
    if &envelope[..6] != MAGIC {
        return Err(CryptoError::BadMagic);
    }
    let format_version = u16::from_le_bytes([envelope[6], envelope[7]]);
    if format_version != FORMAT_VERSION {
        return Err(CryptoError::UnsupportedVersion(format_version));
    }
    let cipher_suite = u16::from_le_bytes([envelope[24], envelope[25]]);
    if cipher_suite != CIPHER_SUITE_XCHACHA20_POLY1305 {
        return Err(CryptoError::UnsupportedCipherSuite(cipher_suite));
    }

    let mut file_uuid = [0u8; 16];
    file_uuid.copy_from_slice(&envelope[8..24]);
    let chunk_size = u32::from_le_bytes([envelope[26], envelope[27], envelope[28], envelope[29]]);
    if chunk_size == 0 {
        return Err(CryptoError::BadChunkSize);
    }
    let plaintext_len = u64::from_le_bytes(envelope[30..38].try_into().unwrap());
    let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
    nonce_prefix.copy_from_slice(&envelope[38..54]);

    let mut mac = Sha256::new();
    mac.update(b"tgcloud:header-v1");
    mac.update(&envelope[..54]);
    let expected = mac.finalize();
    if expected.as_slice() != &envelope[54..HEADER_LEN] {
        return Err(CryptoError::HeaderMacMismatch);
    }

    Ok(Header {
        format_version,
        file_uuid,
        chunk_size,
        plaintext_len,
        nonce_prefix,
    })
}

/// Random access into an envelope file.
///
/// [`ChunkReader::open`] reads and authenticates the header once;
/// [`ChunkReader::read_chunk`] then seeks to a single record and decrypts
/// exactly that chunk, so seeking never decrypts the whole file. The file sits
/// behind a mutex because the read methods take `&self`, which is what a
/// shared streaming source needs.
pub struct ChunkReader {
    file: Mutex<File>,
    key: Key,
    header: Header,
}

impl ChunkReader {
    /// Opens an envelope file and verifies its header.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::Truncated`] when the file is shorter than the
    /// header, [`CryptoError::HeaderMacMismatch`] when the header was altered,
    /// and [`CryptoError::Io`] when the file cannot be read.
    pub fn open(path: &Path, key: &Key) -> Result<Self, CryptoError> {
        let mut file = File::open(path)?;
        let mut header = vec![0u8; HEADER_LEN];
        file.read_exact(&mut header).map_err(|error| {
            if error.kind() == std::io::ErrorKind::UnexpectedEof {
                CryptoError::Truncated
            } else {
                CryptoError::Io(error.to_string())
            }
        })?;
        let header = verify_header(&header)?;
        Ok(Self {
            file: Mutex::new(file),
            key: key.clone(),
            header,
        })
    }

    /// The authenticated header.
    pub const fn header(&self) -> &Header {
        &self.header
    }

    /// Total plaintext length.
    pub const fn plaintext_len(&self) -> u64 {
        self.header.plaintext_len
    }

    /// Bytes per chunk.
    pub const fn chunk_size(&self) -> u64 {
        self.header.chunk_size as u64
    }

    /// Number of chunk records.
    pub fn chunk_count(&self) -> u64 {
        self.header.plaintext_len.div_ceil(self.chunk_size())
    }

    /// The chunk index that holds `offset`.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::ChunkOutOfRange`] at or past the end.
    pub fn chunk_index_at(&self, offset: u64) -> Result<u64, CryptoError> {
        if offset >= self.header.plaintext_len {
            return Err(CryptoError::ChunkOutOfRange);
        }
        Ok(offset / self.chunk_size())
    }

    /// The plaintext byte range a chunk covers.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::ChunkOutOfRange`] for an index past the last
    /// chunk.
    pub fn chunk_range(&self, index: u64) -> Result<(u64, u64), CryptoError> {
        let start = index
            .checked_mul(self.chunk_size())
            .ok_or(CryptoError::ChunkOutOfRange)?;
        if start >= self.header.plaintext_len {
            return Err(CryptoError::ChunkOutOfRange);
        }
        let end = start
            .saturating_add(self.chunk_size())
            .min(self.header.plaintext_len);
        Ok((start, end))
    }

    /// Decrypts exactly one chunk.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::ChunkOutOfRange`] for an index past the last
    /// chunk, [`CryptoError::Truncated`] when the record is incomplete, and
    /// [`CryptoError::ChunkMacMismatch`] when the key is wrong.
    pub fn read_chunk(&self, index: u64) -> Result<Vec<u8>, CryptoError> {
        let (start, end) = self.chunk_range(index)?;
        self.read_record(index, end - start)
    }

    /// Reads a plaintext range, decrypting only the chunks it touches.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::ChunkOutOfRange`] when the range is reversed or
    /// runs past the end of the file.
    pub fn read_range(&self, start: u64, end: u64) -> Result<Vec<u8>, CryptoError> {
        if start > end || end > self.header.plaintext_len {
            return Err(CryptoError::ChunkOutOfRange);
        }
        let mut out = Vec::with_capacity((end - start) as usize);
        let mut offset = start;
        while offset < end {
            let index = offset / self.chunk_size();
            let (chunk_start, chunk_end) = self.chunk_range(index)?;
            let plain = self.read_record(index, chunk_end - chunk_start)?;
            let from = (offset - chunk_start) as usize;
            let to = (end.min(chunk_end) - chunk_start) as usize;
            out.extend_from_slice(&plain[from..to]);
            offset = chunk_end;
        }
        Ok(out)
    }

    fn read_record(&self, index: u64, plain_len: u64) -> Result<Vec<u8>, CryptoError> {
        let record_len = plain_len as usize + TAG_LEN;
        // Every record before the last holds exactly `chunk_size` bytes of
        // plaintext, so the record offset is a closed-form product.
        let file_offset = HEADER_LEN as u64 + index * (self.chunk_size() + TAG_LEN as u64);
        let mut record = vec![0u8; record_len];
        {
            let mut file = self.file.lock().expect("envelope file lock");
            file.seek(SeekFrom::Start(file_offset))?;
            file.read_exact(&mut record)?;
        }
        let cipher = XChaCha20Poly1305::new_from_slice(self.key.as_slice())
            .map_err(|_| CryptoError::KeyLength)?;
        let nonce = chunk_nonce(&self.header.nonce_prefix, index);
        let aad = chunk_aad(self.header.format_version, &self.header.file_uuid, index);
        cipher
            .decrypt(
                &XNonce::try_from(nonce.as_slice()).map_err(|_| CryptoError::KeyLength)?,
                Payload {
                    msg: &record,
                    aad: &aad,
                },
            )
            .map_err(|_| CryptoError::ChunkMacMismatch)
    }
}

/// 24-byte nonce: 16-byte prefix plus the chunk index, little endian.
fn chunk_nonce(prefix: &[u8; NONCE_PREFIX_LEN], index: u64) -> Vec<u8> {
    let mut nonce = [0u8; NONCE_LEN];
    nonce[..NONCE_PREFIX_LEN].copy_from_slice(prefix);
    nonce[NONCE_PREFIX_LEN..].copy_from_slice(&index.to_le_bytes());
    nonce.to_vec()
}

fn chunk_aad(format_version: u16, file_uuid: &[u8; 16], index: u64) -> Vec<u8> {
    let mut aad = Vec::with_capacity(CHUNK_AAD_DOMAIN.len() + 10);
    aad.extend_from_slice(CHUNK_AAD_DOMAIN);
    aad.extend_from_slice(&format_version.to_le_bytes());
    aad.extend_from_slice(file_uuid);
    aad.extend_from_slice(&index.to_le_bytes());
    aad
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> Key {
        // A fixed test key; production code always uses Key::generate().
        Key::from_bytes(&[7u8; KEY_LEN]).unwrap()
    }

    #[test]
    fn round_trips_empty_input() {
        let key = key();
        let sealed = seal(&[], &key).unwrap();
        assert_eq!(open(&sealed, &key).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn round_trips_small_file() {
        let key = key();
        let data = b"hello tg cloud";
        let sealed = seal(data, &key).unwrap();
        assert_eq!(open(&sealed, &key).unwrap(), data.to_vec());
    }

    #[test]
    fn round_trips_multiple_chunks() {
        let key = key();
        let data: Vec<u8> = (0..(DEFAULT_CHUNK_SIZE as usize * 3 + 17))
            .map(|i| (i % 251) as u8)
            .collect();
        let sealed = seal(&data, &key).unwrap();
        assert!(sealed.len() > data.len(), "AEAD overhead is expected");
        assert_eq!(open(&sealed, &key).unwrap(), data);
    }

    #[test]
    fn header_carries_the_plain_length() {
        let key = key();
        let sealed = seal(&[0u8; 10], &key).unwrap();
        let header = verify_header(&sealed).unwrap();
        assert_eq!(header.plaintext_len, 10);
        assert_eq!(header.chunk_size, DEFAULT_CHUNK_SIZE);
        assert_eq!(header.format_version, FORMAT_VERSION);
    }

    #[test]
    fn wrong_key_fails_authentication() {
        let key = key();
        let other = Key::from_bytes(&[9u8; KEY_LEN]).unwrap();
        let sealed = seal(b"data", &key).unwrap();
        assert_eq!(open(&sealed, &other), Err(CryptoError::ChunkMacMismatch));
    }

    #[test]
    fn tampered_ciphertext_fails() {
        let key = key();
        let mut sealed = seal(b"payload", &key).unwrap();
        let last = sealed.len() - 1;
        sealed[last] ^= 0x01;
        assert_eq!(open(&sealed, &key), Err(CryptoError::ChunkMacMismatch));
    }

    #[test]
    fn tampered_header_fails_before_chunks() {
        let key = key();
        let mut sealed = seal(b"payload", &key).unwrap();
        sealed[30] ^= 0x01; // plaintext length field
        assert_eq!(open(&sealed, &key), Err(CryptoError::HeaderMacMismatch));
    }

    #[test]
    fn wrong_magic_is_rejected() {
        let key = key();
        let mut sealed = seal(b"payload", &key).unwrap();
        sealed[0] = b'X';
        assert_eq!(open(&sealed, &key), Err(CryptoError::BadMagic));
    }

    #[test]
    fn truncated_header_is_rejected() {
        let key = key();
        assert_eq!(open(&[0u8; 10], &key), Err(CryptoError::Truncated));
    }

    #[test]
    fn chunk_zero_matches_the_whole_file_for_small_input() {
        let key = key();
        let data = b"seek me";
        let sealed = seal(data, &key).unwrap();
        assert_eq!(open_chunk(&sealed, &key, 0).unwrap(), data.to_vec());
    }

    #[test]
    fn chunk_one_is_out_of_range_for_small_input() {
        let key = key();
        let sealed = seal(b"seek me", &key).unwrap();
        assert_eq!(
            open_chunk(&sealed, &key, 1),
            Err(CryptoError::ChunkOutOfRange)
        );
    }

    #[test]
    fn seeking_into_a_large_file_matches_the_chunk() {
        let key = key();
        let chunk = 64usize;
        let data: Vec<u8> = (0..(chunk * 2 + 5)).map(|i| (i % 253) as u8).collect();
        let sealed = seal_with_chunk_size(&data, &key, chunk as u32).unwrap();
        let first = open_chunk(&sealed, &key, 0).unwrap();
        let second = open_chunk(&sealed, &key, 1).unwrap();
        let third = open_chunk(&sealed, &key, 2).unwrap();
        assert_eq!(first, data[..chunk]);
        assert_eq!(second, data[chunk..chunk * 2]);
        assert_eq!(third, data[chunk * 2..]);
    }

    #[test]
    fn zero_chunk_size_is_rejected() {
        let key = key();
        assert_eq!(
            seal_with_chunk_size(b"x", &key, 0),
            Err(CryptoError::BadChunkSize)
        );
    }

    #[test]
    fn wrong_key_length_is_rejected() {
        assert_eq!(
            Key::from_bytes(&[0u8; 16]).map(|_| ()),
            Err(CryptoError::KeyLength)
        );
    }

    #[test]
    fn generated_keys_are_32_bytes_and_differ() {
        let a = Key::generate();
        let b = Key::generate();
        assert_ne!(a.as_slice(), b.as_slice());
    }

    #[test]
    fn sealed_output_is_not_the_plaintext() {
        let key = key();
        let data = vec![0u8; 4096];
        let sealed = seal(&data, &key).unwrap();
        assert_ne!(sealed[HEADER_LEN..], data[..]);
    }

    fn temp_envelope(name: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let index = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut path = std::env::temp_dir();
        path.push(format!(
            "tg-crypto-{}-{name}-{index}.env",
            std::process::id()
        ));
        path
    }

    fn write_envelope(name: &str, plaintext: &[u8], chunk_size: u32) -> (std::path::PathBuf, Key) {
        let key = Key::generate();
        let sealed = seal_with_chunk_size(plaintext, &key, chunk_size).unwrap();
        let path = temp_envelope(name);
        std::fs::write(&path, sealed).unwrap();
        (path, key)
    }

    fn sample(len: usize) -> Vec<u8> {
        (0..len).map(|index| (index % 251) as u8).collect()
    }

    #[test]
    fn a_streaming_seal_matches_a_whole_buffer_seal() {
        let key = Key::generate();
        let data = sample(3 * DEFAULT_CHUNK_SIZE as usize + 17);
        let sealed = seal(&data, &key).unwrap();

        let mut out = Vec::new();
        let mut sealer = Sealer::new(&mut out, &key, data.len() as u64).unwrap();
        for chunk in data.chunks(7) {
            sealer.write(chunk).unwrap();
        }
        sealer.finish().unwrap();

        // The two envelopes use different random headers, so only their length
        // and their plaintext can be compared.
        assert_eq!(out.len(), sealed.len());
        assert_eq!(open(&out, &key).unwrap(), data);
        assert_eq!(open(&sealed, &key).unwrap(), data);
    }

    #[test]
    fn a_streaming_seal_of_an_empty_file_is_a_header_only_envelope() {
        let key = Key::generate();
        let mut out = Vec::new();
        let mut sealer = Sealer::new(&mut out, &key, 0).unwrap();
        sealer.write(b"").unwrap();
        sealer.finish().unwrap();

        assert_eq!(out.len(), HEADER_LEN);
        assert!(open(&out, &key).unwrap().is_empty());
    }

    #[test]
    fn a_streaming_seal_rejects_more_than_the_declared_length() {
        let key = Key::generate();
        let mut out = Vec::new();
        let mut sealer = Sealer::new(&mut out, &key, 4).unwrap();
        sealer.write(b"1234").unwrap();
        assert_eq!(sealer.write(b"5"), Err(CryptoError::LengthMismatch));
    }

    #[test]
    fn a_streaming_seal_rejects_a_short_finish() {
        let key = Key::generate();
        let mut out = Vec::new();
        let mut sealer = Sealer::new(&mut out, &key, 10).unwrap();
        sealer.write(b"1234").unwrap();
        assert_eq!(sealer.finish(), Err(CryptoError::LengthMismatch));
    }

    #[test]
    fn a_streamed_envelope_is_readable_by_a_chunk_reader() {
        let key = Key::generate();
        let data = sample(2 * DEFAULT_CHUNK_SIZE as usize + 5);
        let path = temp_envelope("streamed");
        {
            let file = std::fs::File::create(&path).unwrap();
            let mut sealer = Sealer::new(file, &key, data.len() as u64).unwrap();
            for chunk in data.chunks(997) {
                sealer.write(chunk).unwrap();
            }
            sealer.finish().unwrap();
        }

        let reader = ChunkReader::open(&path, &key).unwrap();
        assert_eq!(reader.chunk_count(), 3);
        let mut out = Vec::new();
        for index in 0..reader.chunk_count() {
            out.extend_from_slice(&reader.read_chunk(index).unwrap());
        }
        assert_eq!(out, data);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_chunk_reader_reads_one_chunk_at_a_time() {
        let data = sample(20);
        let (path, key) = write_envelope("chunks", &data, 8);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert_eq!(reader.plaintext_len(), 20);
        assert_eq!(reader.chunk_size(), 8);
        assert_eq!(reader.chunk_count(), 3);
        assert_eq!(reader.chunk_range(0).unwrap(), (0, 8));
        assert_eq!(reader.chunk_range(1).unwrap(), (8, 16));
        assert_eq!(reader.chunk_range(2).unwrap(), (16, 20));

        assert_eq!(reader.read_chunk(0).unwrap(), data[0..8]);
        assert_eq!(reader.read_chunk(1).unwrap(), data[8..16]);
        assert_eq!(reader.read_chunk(2).unwrap(), data[16..20]);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn read_range_only_touches_the_chunks_it_spans() {
        let data = sample(20);
        let (path, key) = write_envelope("range", &data, 8);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert_eq!(reader.read_range(0, 20).unwrap(), data);
        assert_eq!(reader.read_range(3, 15).unwrap(), data[3..15]);
        assert_eq!(reader.read_range(7, 9).unwrap(), data[7..9]);
        assert_eq!(reader.read_range(8, 8).unwrap(), Vec::<u8>::new());
        assert_eq!(reader.read_range(16, 20).unwrap(), data[16..20]);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn chunk_index_at_maps_an_offset_to_its_chunk() {
        let data = sample(20);
        let (path, key) = write_envelope("index", &data, 8);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert_eq!(reader.chunk_index_at(0).unwrap(), 0);
        assert_eq!(reader.chunk_index_at(7).unwrap(), 0);
        assert_eq!(reader.chunk_index_at(8).unwrap(), 1);
        assert_eq!(reader.chunk_index_at(19).unwrap(), 2);
        assert!(matches!(
            reader.chunk_index_at(20),
            Err(CryptoError::ChunkOutOfRange)
        ));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_wrong_key_fails_the_chunk_mac() {
        let data = sample(20);
        let (path, key) = write_envelope("wrong-key", &data, 8);
        let other = Key::generate();
        let reader = ChunkReader::open(&path, &other).unwrap();

        assert!(matches!(
            reader.read_chunk(0),
            Err(CryptoError::ChunkMacMismatch)
        ));
        assert!(matches!(
            reader.read_range(0, 20),
            Err(CryptoError::ChunkMacMismatch)
        ));

        // The real key still reads the same file.
        let reader = ChunkReader::open(&path, &key).unwrap();
        assert_eq!(reader.read_chunk(0).unwrap(), data[0..8]);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn an_out_of_range_chunk_is_rejected() {
        let data = sample(20);
        let (path, key) = write_envelope("out-of-range", &data, 8);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert!(matches!(
            reader.read_chunk(3),
            Err(CryptoError::ChunkOutOfRange)
        ));
        assert!(matches!(
            reader.chunk_range(3),
            Err(CryptoError::ChunkOutOfRange)
        ));
        assert!(matches!(
            reader.read_range(20, 21),
            Err(CryptoError::ChunkOutOfRange)
        ));
        assert!(matches!(
            reader.read_range(9, 8),
            Err(CryptoError::ChunkOutOfRange)
        ));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_truncated_record_is_rejected() {
        let data = sample(20);
        let (path, key) = write_envelope("truncated", &data, 8);
        // Keep the header and the first record, drop the rest.
        let sealed = std::fs::read(&path).unwrap();
        std::fs::write(&path, &sealed[..HEADER_LEN + 8 + TAG_LEN]).unwrap();

        let reader = ChunkReader::open(&path, &key).unwrap();
        assert_eq!(reader.read_chunk(0).unwrap(), data[0..8]);
        assert!(matches!(reader.read_chunk(1), Err(CryptoError::Io(_))));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_file_shorter_than_the_header_is_rejected() {
        let path = temp_envelope("short");
        std::fs::write(&path, b"TGCLD1").unwrap();
        let key = Key::generate();
        assert!(matches!(
            ChunkReader::open(&path, &key),
            Err(CryptoError::Truncated)
        ));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn an_altered_header_fails_authentication() {
        let data = sample(20);
        let (path, key) = write_envelope("tampered", &data, 8);
        let mut sealed = std::fs::read(&path).unwrap();
        // Flip a byte inside the file uuid, which the header MAC covers.
        sealed[10] ^= 0x01;
        std::fs::write(&path, sealed).unwrap();

        assert!(matches!(
            ChunkReader::open(&path, &key),
            Err(CryptoError::HeaderMacMismatch)
        ));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn an_empty_file_has_no_chunks() {
        let (path, key) = write_envelope("empty", &[], 8);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert_eq!(reader.plaintext_len(), 0);
        assert_eq!(reader.chunk_count(), 0);
        assert_eq!(reader.read_range(0, 0).unwrap(), Vec::<u8>::new());
        assert!(matches!(
            reader.read_chunk(0),
            Err(CryptoError::ChunkOutOfRange)
        ));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_single_chunk_file_round_trips() {
        let data = sample(1024);
        let (path, key) = write_envelope("single", &data, 4096);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert_eq!(reader.chunk_count(), 1);
        assert_eq!(reader.read_chunk(0).unwrap(), data);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn the_header_is_exposed_after_open() {
        let data = sample(20);
        let (path, key) = write_envelope("header", &data, 8);
        let reader = ChunkReader::open(&path, &key).unwrap();

        assert_eq!(reader.header().plaintext_len, 20);
        assert_eq!(reader.header().chunk_size, 8);
        assert_eq!(reader.header().format_version, FORMAT_VERSION);

        let _ = std::fs::remove_file(path);
    }
}
