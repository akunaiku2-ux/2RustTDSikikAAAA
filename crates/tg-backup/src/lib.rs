//! Passphrase-sealed master-key backup (`docs/ENCRYPTION_SPEC.md` §7).
//!
//! The backup travels as a document in the Telegram channel. Two things are
//! needed to find it again and to read it:
//!
//! * a **name** the app can recognise among every other document in the
//!   channel, and
//! * a **blob** that carries no plaintext key material.
//!
//! [`tg_core_keys`] owns the sealing. This crate owns the file protocol around
//! it: the name format, and reading/writing the blob to a file so the caller
//! never has to hold the bytes.

#![forbid(unsafe_code)]

use std::path::Path;

use tg_core_keys::{open_backup, seal_backup, KeyError};
use zeroize::Zeroizing;

/// File-name prefix of a backup document.
pub const BACKUP_PREFIX: &str = "tgcloud-backup-";
/// File-name suffix of a backup document.
pub const BACKUP_SUFFIX: &str = ".tgclouddb";
/// A failure while writing or reading a backup.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackupError {
    /// The file could not be read or written.
    #[error("io: {0}")]
    Io(String),
    /// The blob is malformed or the passphrase is wrong.
    #[error("key: {0}")]
    Key(#[from] KeyError),
    /// The name is not a backup name.
    #[error("not a backup name: {0}")]
    BadName(String),
}

impl From<std::io::Error> for BackupError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// The document name for a backup taken at `timestamp_ms`.
///
/// The timestamp is the only variable part, so the newest backup is the
/// lexicographically greatest name and a foreign document can never be
/// mistaken for one.
pub fn backup_name(timestamp_ms: i64) -> String {
    format!("{BACKUP_PREFIX}{timestamp_ms}{BACKUP_SUFFIX}")
}

/// Whether a document name is a backup this app wrote.
pub fn is_backup_name(name: &str) -> bool {
    backup_timestamp(name).is_some()
}

/// The timestamp encoded in a backup name.
pub fn backup_timestamp(name: &str) -> Option<i64> {
    let stem = name
        .strip_prefix(BACKUP_PREFIX)?
        .strip_suffix(BACKUP_SUFFIX)?;
    if stem.is_empty() || !stem.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    stem.parse::<i64>().ok()
}

/// Writes a sealed backup of `master` to `path`.
///
/// The blob is [`tg_core_keys::seal_backup`]: Argon2id over the passphrase,
/// then XChaCha20-Poly1305 with a fresh salt and nonce, so the file holds no
/// plaintext key material. Name the file with [`backup_name`] so it can be
/// found again; [`write_named_backup`] does both.
///
/// # Errors
///
/// Returns [`BackupError::Io`] when the file cannot be written and
/// [`BackupError::Key`] when sealing fails.
pub fn write_backup(master: &[u8], passphrase: &[u8], path: &Path) -> Result<(), BackupError> {
    let blob = seal_backup(master, passphrase)?;
    std::fs::write(path, blob)?;
    Ok(())
}

/// Writes a backup into `directory` under its [`backup_name`] and returns it.
///
/// # Errors
///
/// Returns [`BackupError::Io`] when the file cannot be written and
/// [`BackupError::Key`] when sealing fails.
pub fn write_named_backup(
    master: &[u8],
    passphrase: &[u8],
    timestamp_ms: i64,
    directory: &Path,
) -> Result<std::path::PathBuf, BackupError> {
    let path = directory.join(backup_name(timestamp_ms));
    write_backup(master, passphrase, &path)?;
    Ok(path)
}

/// Reads a backup from `path` and returns the master key.
///
/// # Errors
///
/// Returns [`BackupError::Io`] when the file cannot be read and
/// [`BackupError::Key`] when the blob is truncated, uses an unknown version or
/// cipher suite, or the passphrase is wrong.
pub fn read_backup(passphrase: &[u8], path: &Path) -> Result<Zeroizing<Vec<u8>>, BackupError> {
    let blob = std::fs::read(path)?;
    Ok(open_backup(&blob, passphrase)?)
}

/// Reads a backup whose name is checked first.
///
/// # Errors
///
/// Returns [`BackupError::BadName`] when `path`'s file name is not a backup
/// name, plus everything [`read_backup`] can return.
pub fn read_named_backup(
    passphrase: &[u8],
    path: &Path,
) -> Result<Zeroizing<Vec<u8>>, BackupError> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| BackupError::BadName(path.display().to_string()))?;
    if !is_backup_name(name) {
        return Err(BackupError::BadName(name.to_owned()));
    }
    read_backup(passphrase, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let index = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut path = std::env::temp_dir();
        path.push(format!("tg-backup-{name}-{}-{index}", std::process::id()));
        path
    }

    #[test]
    fn a_backup_name_round_trips_its_timestamp() {
        let name = backup_name(1_700_000_000_000);
        assert_eq!(name, "tgcloud-backup-1700000000000.tgclouddb");
        assert!(is_backup_name(&name));
        assert_eq!(backup_timestamp(&name), Some(1_700_000_000_000));
    }

    #[test]
    fn a_foreign_name_is_not_a_backup() {
        for name in [
            "photo.jpg",
            "tgcloud-backup-.tgclouddb",
            "tgcloud-backup-abc.tgclouddb",
            "tgcloud-backup-12.txt",
            "prefix-tgcloud-backup-12.tgclouddb",
            "",
        ] {
            assert!(!is_backup_name(name), "{name} should be rejected");
            assert_eq!(backup_timestamp(name), None);
        }
    }

    #[test]
    fn a_named_backup_lands_under_its_backup_name() {
        let master = [9u8; 32];
        let directory = temp_path("named-dir");
        std::fs::create_dir_all(&directory).unwrap();

        let path = write_named_backup(&master, b"pass", 123, &directory).unwrap();

        assert_eq!(path, directory.join(backup_name(123)));
        assert!(path.exists());
        assert_eq!(&read_named_backup(b"pass", &path).unwrap()[..], &master[..]);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_backup_is_written_and_read_back() {
        let master = [7u8; 32];
        let path = temp_path("round-trip");

        write_backup(&master, b"correct horse", &path).unwrap();
        let restored = read_backup(b"correct horse", &path).unwrap();

        assert_eq!(&restored[..], &master[..]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_file_holds_no_plaintext_master() {
        let master = [0x5au8; 32];
        let path = temp_path("no-plaintext");

        write_backup(&master, b"pass", &path).unwrap();
        let blob = std::fs::read(&path).unwrap();

        assert!(!blob.windows(master.len()).any(|window| window == master));
        // The blob is salt + nonce + version + suite + ciphertext + tag.
        assert!(blob.len() > 16 + 24 + 2 + 16);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_wrong_passphrase_is_rejected() {
        let path = temp_path("wrong-pass");
        write_backup(&[1u8; 32], b"right", &path).unwrap();

        assert_eq!(
            read_backup(b"wrong", &path),
            Err(BackupError::Key(KeyError::Authentication))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_truncated_backup_is_rejected() {
        let path = temp_path("truncated");
        std::fs::write(&path, [0u8; 8]).unwrap();

        assert!(matches!(
            read_backup(b"pass", &path),
            Err(BackupError::Key(KeyError::Truncated))
        ));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_named_read_checks_the_file_name() {
        let master = [3u8; 32];
        let good = temp_path("named-good");
        let good = good.with_file_name(backup_name(9));
        write_backup(&master, b"pass", &good).unwrap();
        assert_eq!(&read_named_backup(b"pass", &good).unwrap()[..], &master[..]);

        let bad = temp_path("named-bad");
        let bad = bad.with_file_name("photo.jpg");
        std::fs::write(&bad, b"x").unwrap();
        assert!(matches!(
            read_named_backup(b"pass", &bad),
            Err(BackupError::BadName(_))
        ));

        let _ = std::fs::remove_file(&good);
        let _ = std::fs::remove_file(&bad);
    }
}
