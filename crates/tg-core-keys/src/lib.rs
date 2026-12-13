//! Key hierarchy, key wrapping and index metadata sealing
//! (`docs/ENCRYPTION_SPEC.md` §3, §6 and §7).
//!
//! ```text
//! Android Keystore key  ──wraps──▶  master_key (32 B, random)
//!                                      │
//!                    HKDF-SHA256 "tgcloud:index-v1"   → index_key
//!                    HKDF-SHA256 "tgcloud:content-v1" → content_key
//!                                      │
//!                    per-file file_key (32 B random)
//!                                      │ wrapped with content_key
//!                                      ▼
//!                                  envelope header
//! ```
//!
//! This crate owns only the derivation and wrapping: it never talks to the
//! Keystore, never touches the network and never stores bytes. Callers pass the
//! master key in (unwrapped from the platform store) and get back purpose-bound
//! keys, or a sealed blob they may put in the index.
//!
//! Argon2id parameters are the spec's [HIPOTESIS] values; `docs/PERFORMANCE.md`
//! records the measured cost and F5 revisits them.

#![forbid(unsafe_code)]

use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use zeroize::Zeroizing;

use tg_core_types::ByteSize;

/// Domain separator for the key that encrypts index metadata.
pub const INDEX_DOMAIN: &[u8] = b"tgcloud:index-v1";
/// Domain separator for the key that wraps per-file keys.
pub const CONTENT_DOMAIN: &[u8] = b"tgcloud:content-v1";
/// Domain separator for the backup envelope that protects the master key.
pub const BACKUP_DOMAIN: &[u8] = b"tgcloud:backup-v1";
/// Domain separator for the header MAC (kept for spec compatibility).
pub const HEADER_MAC_DOMAIN: &[u8] = b"tgcloud:header-mac-v1";

/// Argon2id memory cost: 64 MiB, in kibibytes.
pub const ARGON2_M_COST: u32 = 64 * 1024;
/// Argon2id iteration count.
pub const ARGON2_T_COST: u32 = 3;
/// Argon2id parallelism.
pub const ARGON2_P_COST: u32 = 1;
/// Length of the random salt used with Argon2id.
pub const SALT_LEN: usize = 16;
/// Key length: XChaCha20-Poly1305 and AES-256-GCM both take 32 bytes.
pub const KEY_LEN: usize = 32;
/// AEAD tag length.
pub const TAG_LEN: usize = 16;
/// Nonce length for the wrap cipher (XChaCha20-Poly1305 takes 24 bytes).
pub const NONCE_LEN: usize = 24;

/// Envelope version used by [`wrap_key`] and [`unwrap_key`].
pub const WRAP_VERSION: u8 = 1;
/// Cipher suite identifier for XChaCha20-Poly1305.
pub const WRAP_SUITE_XCHACHA20_POLY1305: u8 = 1;
/// Fixed wrap header length before the ciphertext: version + suite + nonce.
pub const WRAP_HEADER_LEN: usize = 2 + NONCE_LEN;

/// Column tag for the encrypted file name (`docs/ENCRYPTION_SPEC.md` §6).
pub const COLUMN_NAME: &[u8] = b"name";
/// Column tag for the encrypted path (spec §6).
pub const COLUMN_PATH: &[u8] = b"path";
/// Column tag for the encrypted MIME type (spec §6).
pub const COLUMN_MIME: &[u8] = b"mime";

/// Shortest possible metadata blob: a nonce and an empty ciphertext plus tag.
pub const METADATA_MIN_LEN: usize = NONCE_LEN + TAG_LEN;

/// Errors from key derivation and wrapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// The passphrase was too long or the parameters are invalid.
    Derive,
    /// The passphrase-derived key is not the expected length.
    DerivedLength,
    /// The wrapped blob is too short.
    Truncated,
    /// The wrap envelope version is not supported.
    UnsupportedVersion(u8),
    /// The wrap envelope cipher suite is not supported.
    UnsupportedCipherSuite(u8),
    /// Authentication failed: wrong passphrase, corrupted blob or tampering.
    Authentication,
}

impl std::fmt::Display for KeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Derive => write!(f, "key derivation failed"),
            Self::DerivedLength => write!(f, "derived key has the wrong length"),
            Self::Truncated => write!(f, "wrapped key blob is truncated"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported wrap version {v}"),
            Self::UnsupportedCipherSuite(c) => write!(f, "unsupported wrap cipher suite {c}"),
            Self::Authentication => write!(f, "wrapped key authentication failed"),
        }
    }
}

impl std::error::Error for KeyError {}

/// A purpose-bound 32-byte key that clears itself on drop.
#[derive(Clone)]
pub struct DerivedKey(Zeroizing<[u8; KEY_LEN]>);

impl std::fmt::Debug for DerivedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never print key material.
        f.write_str("DerivedKey(<redacted>)")
    }
}

impl DerivedKey {
    /// Wraps existing key bytes; rejects the wrong length.
    fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
        let array: [u8; KEY_LEN] = bytes.try_into().map_err(|_| KeyError::DerivedLength)?;
        Ok(Self(Zeroizing::new(array)))
    }

    /// The key bytes.
    pub fn as_slice(&self) -> &[u8] {
        self.0.as_slice()
    }
}

/// Derives a 32-byte key from a passphrase with Argon2id.
///
/// The salt must be random and stored next to the wrapped blob; reusing a salt
/// with a different passphrase would be a mistake the caller is expected to
/// avoid.
pub fn derive_from_passphrase(passphrase: &[u8], salt: &[u8]) -> Result<DerivedKey, KeyError> {
    let params = argon2::Params::new(ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST, Some(KEY_LEN))
        .map_err(|_| KeyError::Derive)?;
    let argon = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut out = [0u8; KEY_LEN];
    argon
        .hash_password_into(passphrase, salt, &mut out)
        .map_err(|_| KeyError::Derive)?;
    DerivedKey::from_bytes(&out)
}

/// Generates a random salt.
pub fn random_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    rand::rng().fill_bytes(&mut salt);
    salt
}

/// Expands a master key into a purpose-bound key with HKDF-SHA256.
pub fn derive_purpose(master: &[u8], domain: &[u8]) -> Result<DerivedKey, KeyError> {
    let hk = Hkdf::<Sha256>::new(None, master);
    let mut out = [0u8; KEY_LEN];
    hk.expand(domain, &mut out)
        .map_err(|_| KeyError::DerivedLength)?;
    DerivedKey::from_bytes(&out)
}

/// The index key that encrypts names, paths and MIME types.
pub fn index_key(master: &[u8]) -> Result<DerivedKey, KeyError> {
    derive_purpose(master, INDEX_DOMAIN)
}

/// The content key that wraps per-file keys.
pub fn content_key(master: &[u8]) -> Result<DerivedKey, KeyError> {
    derive_purpose(master, CONTENT_DOMAIN)
}

/// Generates a new random per-file key.
pub fn random_file_key() -> DerivedKey {
    let mut bytes = [0u8; KEY_LEN];
    rand::rng().fill_bytes(&mut bytes);
    DerivedKey(Zeroizing::new(bytes))
}

/// Wraps a per-file key with the content key into a stored blob.
///
/// The blob is `version || suite || nonce(24) || ciphertext || tag` and contains
/// no plaintext key material. Cipher suite choice is not a secret.
pub fn wrap_key(file_key: &DerivedKey, content: &DerivedKey) -> Result<Vec<u8>, KeyError> {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};

    let mut nonce = [0u8; NONCE_LEN];
    rand::rng().fill_bytes(&mut nonce);
    let cipher = XChaCha20Poly1305::new_from_slice(content.as_slice())
        .map_err(|_| KeyError::DerivedLength)?;
    let record = cipher
        .encrypt(
            &XNonce::try_from(nonce.as_slice()).map_err(|_| KeyError::DerivedLength)?,
            file_key.as_slice(),
        )
        .map_err(|_| KeyError::Authentication)?;

    let mut out = Vec::with_capacity(WRAP_HEADER_LEN + record.len());
    out.push(WRAP_VERSION);
    out.push(WRAP_SUITE_XCHACHA20_POLY1305);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&record);
    Ok(out)
}

/// Unwraps a per-file key blob produced by [`wrap_key`].
///
/// The blob is authenticated before the key is returned; a wrong content key or
/// a corrupted blob yields [`KeyError::Authentication`].
pub fn unwrap_key(blob: &[u8], content: &DerivedKey) -> Result<DerivedKey, KeyError> {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};

    if blob.len() < WRAP_HEADER_LEN + TAG_LEN {
        return Err(KeyError::Truncated);
    }
    let version = blob[0];
    if version != WRAP_VERSION {
        return Err(KeyError::UnsupportedVersion(version));
    }
    let suite = blob[1];
    if suite != WRAP_SUITE_XCHACHA20_POLY1305 {
        return Err(KeyError::UnsupportedCipherSuite(suite));
    }
    let nonce = &blob[2..2 + NONCE_LEN];
    let record = &blob[2 + NONCE_LEN..];
    let cipher = XChaCha20Poly1305::new_from_slice(content.as_slice())
        .map_err(|_| KeyError::DerivedLength)?;
    let plain = cipher
        .decrypt(
            &XNonce::try_from(nonce).map_err(|_| KeyError::DerivedLength)?,
            record,
        )
        .map_err(|_| KeyError::Authentication)?;
    DerivedKey::from_bytes(&plain)
}

/// Seals the master key into a backup blob protected by a passphrase.
///
/// Layout: `salt(16) || nonce(12) || version(1) || suite(1) || ciphertext(32) || tag(16)`.
/// The salt is generated fresh on every call, so the same master key and the
/// same passphrase produce a different blob each time.
pub fn seal_backup(master: &[u8], passphrase: &[u8]) -> Result<Vec<u8>, KeyError> {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};

    let salt = random_salt();
    let pass_key = derive_from_passphrase(passphrase, &salt)?;
    let mut nonce = [0u8; NONCE_LEN];
    rand::rng().fill_bytes(&mut nonce);
    let cipher = XChaCha20Poly1305::new_from_slice(pass_key.as_slice())
        .map_err(|_| KeyError::DerivedLength)?;
    let mut info = Vec::with_capacity(BACKUP_DOMAIN.len() + 1);
    info.extend_from_slice(BACKUP_DOMAIN);
    info.extend_from_slice(&[WRAP_VERSION]);
    let record = cipher
        .encrypt(
            &XNonce::try_from(nonce.as_slice()).map_err(|_| KeyError::DerivedLength)?,
            chacha20poly1305::aead::Payload {
                msg: master,
                aad: &info,
            },
        )
        .map_err(|_| KeyError::Authentication)?;

    let mut out = Vec::with_capacity(SALT_LEN + NONCE_LEN + 2 + record.len());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.push(WRAP_VERSION);
    out.push(WRAP_SUITE_XCHACHA20_POLY1305);
    out.extend_from_slice(&record);
    Ok(out)
}

/// Opens a backup blob produced by [`seal_backup`].
pub fn open_backup(blob: &[u8], passphrase: &[u8]) -> Result<Zeroizing<Vec<u8>>, KeyError> {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};

    let minimum = SALT_LEN + NONCE_LEN + 2 + TAG_LEN;
    if blob.len() < minimum {
        return Err(KeyError::Truncated);
    }
    let salt = &blob[..SALT_LEN];
    let nonce = &blob[SALT_LEN..SALT_LEN + NONCE_LEN];
    let version = blob[SALT_LEN + NONCE_LEN];
    let suite = blob[SALT_LEN + NONCE_LEN + 1];
    if version != WRAP_VERSION {
        return Err(KeyError::UnsupportedVersion(version));
    }
    if suite != WRAP_SUITE_XCHACHA20_POLY1305 {
        return Err(KeyError::UnsupportedCipherSuite(suite));
    }
    let pass_key = derive_from_passphrase(passphrase, salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(pass_key.as_slice())
        .map_err(|_| KeyError::DerivedLength)?;
    let mut info = Vec::with_capacity(BACKUP_DOMAIN.len() + 1);
    info.extend_from_slice(BACKUP_DOMAIN);
    info.extend_from_slice(&[WRAP_VERSION]);
    let plain = cipher
        .decrypt(
            &XNonce::try_from(nonce).map_err(|_| KeyError::DerivedLength)?,
            chacha20poly1305::aead::Payload {
                msg: &blob[SALT_LEN + NONCE_LEN + 2..],
                aad: &info,
            },
        )
        .map_err(|_| KeyError::Authentication)?;
    Ok(Zeroizing::new(plain))
}

fn metadata_aad(row_id: i64, column: &[u8]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(8 + column.len());
    aad.extend_from_slice(&row_id.to_le_bytes());
    aad.extend_from_slice(column);
    aad
}

/// Encrypts one metadata column for one index row (spec §6).
///
/// The blob is `nonce(24) || ciphertext || tag` and is authenticated with the
/// AAD `row_id (8, little-endian) || column`, so a blob copied to another row or
/// another column fails to open. The nonce is fresh on every call.
///
/// # Errors
///
/// Returns [`KeyError::Authentication`] if the plaintext cannot be sealed,
/// which cannot happen for a valid key; the error exists so the caller can map
/// it uniformly.
pub fn seal_metadata(
    index: &DerivedKey,
    row_id: i64,
    column: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, KeyError> {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};

    let mut nonce = [0u8; NONCE_LEN];
    rand::rng().fill_bytes(&mut nonce);
    let cipher =
        XChaCha20Poly1305::new_from_slice(index.as_slice()).map_err(|_| KeyError::DerivedLength)?;
    let aad = metadata_aad(row_id, column);
    let record = cipher
        .encrypt(
            &XNonce::try_from(nonce.as_slice()).map_err(|_| KeyError::DerivedLength)?,
            chacha20poly1305::aead::Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| KeyError::Authentication)?;
    let mut out = Vec::with_capacity(NONCE_LEN + record.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&record);
    Ok(out)
}

/// Decrypts one metadata column produced by [`seal_metadata`].
///
/// # Errors
///
/// Returns [`KeyError::Truncated`] when the blob is shorter than a nonce plus a
/// tag, and [`KeyError::Authentication`] for a wrong key, row id, column tag or
/// a corrupted blob.
pub fn open_metadata(
    blob: &[u8],
    index: &DerivedKey,
    row_id: i64,
    column: &[u8],
) -> Result<Zeroizing<Vec<u8>>, KeyError> {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};

    if blob.len() < METADATA_MIN_LEN {
        return Err(KeyError::Truncated);
    }
    let nonce = &blob[..NONCE_LEN];
    let record = &blob[NONCE_LEN..];
    let cipher =
        XChaCha20Poly1305::new_from_slice(index.as_slice()).map_err(|_| KeyError::DerivedLength)?;
    let aad = metadata_aad(row_id, column);
    let plain = cipher
        .decrypt(
            &XNonce::try_from(nonce).map_err(|_| KeyError::DerivedLength)?,
            chacha20poly1305::aead::Payload {
                msg: record,
                aad: &aad,
            },
        )
        .map_err(|_| KeyError::Authentication)?;
    Ok(Zeroizing::new(plain))
}

/// Returns the part size used when planning a file, in bytes.
///
/// Kept here as the single source of truth so the FFI, the planner and the
/// UI cannot drift apart.
pub fn part_size_for(file_size: u64) -> u64 {
    ByteSize::MAX_PART.min(file_size)
}

const _: () = assert!(
    ByteSize::MAX_PART < 2_000_000_000,
    "part size must stay below the Telegram 2 GB object limit",
);

#[cfg(test)]
mod tests {
    use super::*;

    fn master() -> [u8; KEY_LEN] {
        [0x11u8; KEY_LEN]
    }

    #[test]
    fn purpose_keys_are_deterministic_and_distinct() {
        let m = master();
        let a = index_key(&m).unwrap();
        let b = index_key(&m).unwrap();
        assert_eq!(a.as_slice(), b.as_slice());
        assert_ne!(a.as_slice(), content_key(&m).unwrap().as_slice());
        assert_ne!(a.as_slice(), m);
    }

    #[test]
    fn purpose_keys_change_with_the_master() {
        let a = index_key(&master()).unwrap();
        let other = index_key(&[0x22u8; KEY_LEN]).unwrap();
        assert_ne!(a.as_slice(), other.as_slice());
    }

    #[test]
    fn wrap_and_unwrap_round_trips() {
        let content = content_key(&master()).unwrap();
        let file = random_file_key();
        let blob = wrap_key(&file, &content).unwrap();
        assert_ne!(blob[WRAP_HEADER_LEN..], file.as_slice()[..]);
        let opened = unwrap_key(&blob, &content).unwrap();
        assert_eq!(opened.as_slice(), file.as_slice());
    }

    #[test]
    fn wrong_content_key_is_rejected() {
        let file = random_file_key();
        let blob = wrap_key(&file, &content_key(&master()).unwrap()).unwrap();
        let other = content_key(&[0x33u8; KEY_LEN]).unwrap();
        assert_eq!(
            unwrap_key(&blob, &other).err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn tampered_wrap_is_rejected() {
        let content = content_key(&master()).unwrap();
        let file = random_file_key();
        let mut blob = wrap_key(&file, &content).unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 0x01;
        assert_eq!(
            unwrap_key(&blob, &content).err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn truncated_wrap_is_rejected() {
        let content = content_key(&master()).unwrap();
        let file = random_file_key();
        let blob = wrap_key(&file, &content).unwrap();
        assert_eq!(
            unwrap_key(&blob[..WRAP_HEADER_LEN + 3], &content).err(),
            Some(KeyError::Truncated)
        );
    }

    #[test]
    fn unknown_wrap_version_is_rejected() {
        let content = content_key(&master()).unwrap();
        let file = random_file_key();
        let mut blob = wrap_key(&file, &content).unwrap();
        blob[0] = 99;
        assert_eq!(
            unwrap_key(&blob, &content).err(),
            Some(KeyError::UnsupportedVersion(99))
        );
    }

    #[test]
    fn unknown_wrap_suite_is_rejected() {
        let content = content_key(&master()).unwrap();
        let file = random_file_key();
        let mut blob = wrap_key(&file, &content).unwrap();
        blob[1] = 99;
        assert_eq!(
            unwrap_key(&blob, &content).err(),
            Some(KeyError::UnsupportedCipherSuite(99))
        );
    }

    #[test]
    fn backup_round_trips_and_is_salted() {
        let m = master();
        let passphrase = b"correct horse battery staple";
        let a = seal_backup(&m, passphrase).unwrap();
        let b = seal_backup(&m, passphrase).unwrap();
        assert_ne!(a, b, "a fresh salt must change the blob");
        assert_eq!(open_backup(&a, passphrase).unwrap().as_slice(), &m);
        assert_eq!(open_backup(&b, passphrase).unwrap().as_slice(), &m);
    }

    #[test]
    fn backup_rejects_a_wrong_passphrase() {
        let m = master();
        let blob = seal_backup(&m, b"right passphrase").unwrap();
        assert_eq!(
            open_backup(&blob, b"wrong passphrase").err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn backup_rejects_tampering() {
        let m = master();
        let mut blob = seal_backup(&m, b"passphrase").unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 0x01;
        assert_eq!(
            open_backup(&blob, b"passphrase").err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn backup_rejects_truncated_input() {
        assert_eq!(
            open_backup(&[0u8; 4], b"p").err(),
            Some(KeyError::Truncated)
        );
    }

    #[test]
    fn passphrase_derivation_is_salt_sensitive() {
        let a = derive_from_passphrase(b"pass", &[1u8; SALT_LEN]).unwrap();
        let b = derive_from_passphrase(b"pass", &[2u8; SALT_LEN]).unwrap();
        assert_ne!(a.as_slice(), b.as_slice());
        let c = derive_from_passphrase(b"pass", &[1u8; SALT_LEN]).unwrap();
        assert_eq!(a.as_slice(), c.as_slice());
    }

    #[test]
    fn part_size_never_exceeds_the_limit() {
        assert_eq!(part_size_for(10), 10);
        assert_eq!(part_size_for(0), 0);
        assert_eq!(part_size_for(ByteSize::MAX_PART + 1), ByteSize::MAX_PART);
    }

    #[test]
    fn metadata_round_trips_name_and_path() {
        let index = index_key(&master()).unwrap();
        let name = seal_metadata(&index, 7, COLUMN_NAME, b"clip.mp4").unwrap();
        let path = seal_metadata(&index, 7, COLUMN_PATH, b"Movies/clip.mp4").unwrap();
        assert_eq!(
            open_metadata(&name, &index, 7, COLUMN_NAME)
                .unwrap()
                .as_slice(),
            b"clip.mp4"
        );
        assert_eq!(
            open_metadata(&path, &index, 7, COLUMN_PATH)
                .unwrap()
                .as_slice(),
            b"Movies/clip.mp4"
        );
    }

    #[test]
    fn metadata_uses_a_fresh_nonce() {
        let index = index_key(&master()).unwrap();
        let a = seal_metadata(&index, 1, COLUMN_NAME, b"same").unwrap();
        let b = seal_metadata(&index, 1, COLUMN_NAME, b"same").unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn metadata_binds_the_row_id() {
        let index = index_key(&master()).unwrap();
        let blob = seal_metadata(&index, 1, COLUMN_NAME, b"x").unwrap();
        assert_eq!(
            open_metadata(&blob, &index, 2, COLUMN_NAME).err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn metadata_binds_the_column() {
        let index = index_key(&master()).unwrap();
        let blob = seal_metadata(&index, 1, COLUMN_NAME, b"x").unwrap();
        assert_eq!(
            open_metadata(&blob, &index, 1, COLUMN_PATH).err(),
            Some(KeyError::Authentication)
        );
        assert_eq!(
            open_metadata(&blob, &index, 1, COLUMN_MIME).err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn metadata_rejects_the_wrong_index_key() {
        let blob = seal_metadata(&index_key(&master()).unwrap(), 1, COLUMN_NAME, b"x").unwrap();
        let other = index_key(&[0x44u8; KEY_LEN]).unwrap();
        assert_eq!(
            open_metadata(&blob, &other, 1, COLUMN_NAME).err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn metadata_rejects_tampering() {
        let index = index_key(&master()).unwrap();
        let mut blob = seal_metadata(&index, 1, COLUMN_NAME, b"x").unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 0x01;
        assert_eq!(
            open_metadata(&blob, &index, 1, COLUMN_NAME).err(),
            Some(KeyError::Authentication)
        );
    }

    #[test]
    fn metadata_rejects_truncated_input() {
        let index = index_key(&master()).unwrap();
        let blob = seal_metadata(&index, 1, COLUMN_NAME, b"x").unwrap();
        assert_eq!(
            open_metadata(&blob[..NONCE_LEN + 4], &index, 1, COLUMN_NAME).err(),
            Some(KeyError::Truncated)
        );
        assert_eq!(
            open_metadata(&[], &index, 1, COLUMN_NAME).err(),
            Some(KeyError::Truncated)
        );
    }

    #[test]
    fn metadata_handles_empty_plaintext() {
        let index = index_key(&master()).unwrap();
        let blob = seal_metadata(&index, 1, COLUMN_MIME, b"").unwrap();
        assert_eq!(blob.len(), METADATA_MIN_LEN);
        assert!(open_metadata(&blob, &index, 1, COLUMN_MIME)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn metadata_blobs_hide_the_plaintext() {
        let index = index_key(&master()).unwrap();
        let blob = seal_metadata(&index, 1, COLUMN_NAME, b"secret-name").unwrap();
        let needle = b"secret-name";
        assert!(!blob.windows(needle.len()).any(|window| window == needle));
    }
}
