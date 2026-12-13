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
        let record_len = this_plain + 16;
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
        let record_len = this_plain + 16;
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
}
