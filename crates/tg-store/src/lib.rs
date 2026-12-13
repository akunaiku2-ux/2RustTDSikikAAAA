//! Local index database (F3).
//!
//! The index is the device-side truth about what is stored in Telegram: which
//! files exist, how they were split, where each part lives, and whether the
//! local state matches the channel.
//!
//! The store is deliberately opaque about the most sensitive column: file names
//! and paths arrive already encrypted by the caller (`tg-core-keys` wraps the
//! index key) and are stored as `name_blob` / `path_blob` — a nonce followed by
//! ciphertext. Sizes, timestamps and sync state stay plaintext so the list can
//! be sorted without decrypting every row, as `docs/ENCRYPTION_SPEC.md` §6
//! requires.
//!
//! Schema migration is a single `user_version` number; the schema is created
//! idempotently on open.

#![forbid(unsafe_code)]

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

/// Current schema version, stored in `PRAGMA user_version`.
pub const SCHEMA_VERSION: i64 = 1;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS files (
    id          INTEGER PRIMARY KEY,
    name_blob   BLOB NOT NULL,
    path_blob   BLOB NOT NULL,
    size        INTEGER NOT NULL,
    mtime       INTEGER NOT NULL,
    sha256      TEXT NOT NULL,
    part_count  INTEGER NOT NULL,
    wrapped_key BLOB NOT NULL,
    sync_state  INTEGER NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS files_path ON files(path_blob);
CREATE TABLE IF NOT EXISTS parts (
    file_id    INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    part_index INTEGER NOT NULL,
    size       INTEGER NOT NULL,
    sha256     TEXT NOT NULL,
    message_id INTEGER,
    PRIMARY KEY (file_id, part_index)
);
CREATE TABLE IF NOT EXISTS oplog (
    seq     INTEGER PRIMARY KEY AUTOINCREMENT,
    kind    TEXT NOT NULL,
    path    TEXT NOT NULL,
    payload TEXT,
    at      INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS oplog_path ON oplog(path);
"#;

/// Errors from the index.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// The underlying SQLite call failed.
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// A row that must exist was not found.
    #[error("not found: {0}")]
    NotFound(String),
    /// A `sync_state` column held a value outside [`SyncState`].
    #[error("invalid sync state {0}")]
    BadSyncState(i64),
    /// A negative size or count was supplied.
    #[error("negative value: {0}")]
    Negative(i64),
}

/// Whether the local state matches the Telegram channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SyncState {
    /// Local and remote agree.
    #[default]
    Synced,
    /// A change is queued but not yet confirmed.
    Pending,
    /// The last attempt failed.
    Error,
}

impl SyncState {
    /// The stored integer.
    pub const fn to_i64(self) -> i64 {
        match self {
            Self::Synced => 0,
            Self::Pending => 1,
            Self::Error => 2,
        }
    }

    /// Reads a stored integer.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::BadSyncState`] for anything else.
    pub fn from_i64(value: i64) -> Result<Self, StoreError> {
        match value {
            0 => Ok(Self::Synced),
            1 => Ok(Self::Pending),
            2 => Ok(Self::Error),
            other => Err(StoreError::BadSyncState(other)),
        }
    }
}

/// A file as stored: encrypted blobs plus plaintext metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    /// Row id.
    pub id: i64,
    /// Encrypted file name (nonce ‖ ciphertext).
    pub name_blob: Vec<u8>,
    /// Encrypted path (nonce ‖ ciphertext).
    pub path_blob: Vec<u8>,
    /// Plaintext size in bytes.
    pub size: i64,
    /// Last modification time, unix seconds.
    pub mtime: i64,
    /// SHA-256 hex of the plaintext.
    pub sha256: String,
    /// Number of parts.
    pub part_count: i64,
    /// Content-key-wrapped file key.
    pub wrapped_key: Vec<u8>,
    /// Sync state.
    pub sync_state: SyncState,
    /// Creation time, unix seconds.
    pub created_at: i64,
    /// Last update, unix seconds.
    pub updated_at: i64,
}

/// A new file to insert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFile {
    /// Encrypted file name (nonce ‖ ciphertext).
    pub name_blob: Vec<u8>,
    /// Encrypted path (nonce ‖ ciphertext).
    pub path_blob: Vec<u8>,
    /// Plaintext size in bytes.
    pub size: i64,
    /// Last modification time, unix seconds.
    pub mtime: i64,
    /// SHA-256 hex of the plaintext.
    pub sha256: String,
    /// Number of parts.
    pub part_count: i64,
    /// Content-key-wrapped file key.
    pub wrapped_key: Vec<u8>,
}

/// One stored part of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartRow {
    /// Owning file id.
    pub file_id: i64,
    /// Zero-based part index.
    pub part_index: i64,
    /// Part size in bytes.
    pub size: i64,
    /// SHA-256 hex of the plaintext part.
    pub sha256: String,
    /// Telegram message id once uploaded, if known.
    pub message_id: Option<i64>,
}

/// A channel operation, kept so a re-scan can reconcile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OplogEntry {
    /// Monotonic sequence.
    pub seq: i64,
    /// Operation kind, e.g. `upload`, `delete`.
    pub kind: String,
    /// Plaintext path of the file (the channel scan sees paths in messages).
    pub path: String,
    /// Optional JSON detail.
    pub payload: Option<String>,
    /// When it happened, unix seconds.
    pub at: i64,
}

/// A consistency problem found by [`Store::fsck`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsckIssue {
    /// A file declares more parts than exist.
    MissingParts {
        /// File id.
        file_id: i64,
        /// Parts the file declares.
        expected: i64,
        /// Parts present.
        actual: i64,
    },
    /// A part points at a file that does not exist.
    OrphanPart {
        /// File id the part claims.
        file_id: i64,
        /// Part index.
        part_index: i64,
    },
    /// A `sync_state` value outside [`SyncState`].
    BadSyncState {
        /// File id.
        file_id: i64,
        /// Stored value.
        value: i64,
    },
}

impl std::fmt::Display for FsckIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingParts {
                file_id,
                expected,
                actual,
            } => write!(
                f,
                "file {file_id} declares {expected} parts but {actual} are stored"
            ),
            Self::OrphanPart {
                file_id,
                part_index,
            } => {
                write!(f, "part {part_index} of missing file {file_id}")
            }
            Self::BadSyncState { file_id, value } => {
                write!(f, "file {file_id} has sync state {value}")
            }
        }
    }
}

/// Unix seconds now.
pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn non_negative(value: i64) -> Result<(), StoreError> {
    if value < 0 {
        return Err(StoreError::Negative(value));
    }
    Ok(())
}

/// The index.
#[derive(Debug)]
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens (and migrates) an index file.
    pub fn open(path: &str) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    /// Opens a throwaway in-memory index, used by tests and by the fsck tool.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    /// Applies the schema and records the version.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Sqlite`] if the schema cannot be applied.
    pub fn init_schema(&self) -> Result<(), StoreError> {
        self.conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        self.conn.execute_batch(SCHEMA)?;
        self.conn
            .pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(())
    }

    /// Enables WAL mode. Returns `false` when the database is in memory, where
    /// WAL is not applicable.
    pub fn enable_wal(&self) -> Result<bool, StoreError> {
        let mode: String = self
            .conn
            .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        Ok(mode.eq_ignore_ascii_case("wal"))
    }

    /// The schema version recorded in the database.
    pub fn schema_version(&self) -> Result<i64, StoreError> {
        let version: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        Ok(version)
    }

    /// Inserts a file and returns its id.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Negative`] for a negative size/count and the
    /// SQLite error for a duplicate path.
    pub fn insert_file(&self, file: &NewFile) -> Result<i64, StoreError> {
        non_negative(file.size)?;
        non_negative(file.part_count)?;
        non_negative(file.mtime)?;
        let now = now_secs();
        self.conn.execute(
            "INSERT INTO files
                (name_blob, path_blob, size, mtime, sha256, part_count,
                 wrapped_key, sync_state, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                file.name_blob,
                file.path_blob,
                file.size,
                file.mtime,
                file.sha256,
                file.part_count,
                file.wrapped_key,
                SyncState::Pending.to_i64(),
                now,
                now
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Fetches one file.
    pub fn get_file(&self, id: i64) -> Result<Option<FileRow>, StoreError> {
        self.conn
            .query_row(
                "SELECT id, name_blob, path_blob, size, mtime, sha256, part_count,
                        wrapped_key, sync_state, created_at, updated_at
                 FROM files WHERE id = ?1",
                params![id],
                row_to_file,
            )
            .optional()
            .map_err(StoreError::from)
    }

    /// Lists files ordered by descending modification time.
    pub fn list_files(&self, limit: i64, offset: i64) -> Result<Vec<FileRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name_blob, path_blob, size, mtime, sha256, part_count,
                    wrapped_key, sync_state, created_at, updated_at
             FROM files ORDER BY mtime DESC, id DESC LIMIT ?1 OFFSET ?2",
        )?;
        let rows = stmt.query_map(params![limit, offset], row_to_file)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    /// Number of indexed files.
    pub fn count_files(&self) -> Result<i64, StoreError> {
        self.conn
            .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
            .map_err(StoreError::from)
    }

    /// Updates the sync state of a file.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::NotFound`] when the file does not exist.
    pub fn set_sync_state(&self, id: i64, state: SyncState) -> Result<(), StoreError> {
        let changed = self.conn.execute(
            "UPDATE files SET sync_state = ?1, updated_at = ?2 WHERE id = ?3",
            params![state.to_i64(), now_secs(), id],
        )?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!("file {id}")));
        }
        Ok(())
    }

    /// Stores the parts of a file, replacing any already present.
    pub fn replace_parts(&self, parts: &[PartRow]) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        for part in parts {
            non_negative(part.size)?;
            non_negative(part.part_index)?;
            tx.execute(
                "INSERT OR REPLACE INTO parts (file_id, part_index, size, sha256, message_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    part.file_id,
                    part.part_index,
                    part.size,
                    part.sha256,
                    part.message_id
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Lists the parts of a file in index order.
    pub fn parts_of(&self, file_id: i64) -> Result<Vec<PartRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT file_id, part_index, size, sha256, message_id
             FROM parts WHERE file_id = ?1 ORDER BY part_index",
        )?;
        let rows = stmt.query_map(params![file_id], row_to_part)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    /// Records the Telegram message id of a part.
    pub fn set_part_message(
        &self,
        file_id: i64,
        part_index: i64,
        message_id: i64,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE parts SET message_id = ?1 WHERE file_id = ?2 AND part_index = ?3",
            params![message_id, file_id, part_index],
        )?;
        Ok(())
    }

    /// Appends an entry to the channel oplog and returns its sequence.
    pub fn append_oplog(
        &self,
        kind: &str,
        path: &str,
        payload: Option<&str>,
    ) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO oplog (kind, path, payload, at) VALUES (?1, ?2, ?3, ?4)",
            params![kind, path, payload, now_secs()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Reads the oplog after a sequence, oldest first.
    pub fn oplog_after(&self, seq: i64, limit: i64) -> Result<Vec<OplogEntry>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT seq, kind, path, payload, at FROM oplog
             WHERE seq > ?1 ORDER BY seq LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![seq, limit], |row| {
            Ok(OplogEntry {
                seq: row.get(0)?,
                kind: row.get(1)?,
                path: row.get(2)?,
                payload: row.get(3)?,
                at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    /// Deletes a file and its parts.
    pub fn delete_file(&self, id: i64) -> Result<(), StoreError> {
        self.conn
            .execute("DELETE FROM parts WHERE file_id = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM files WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Checks internal consistency.
    ///
    /// Reports files whose part count disagrees with the stored parts, parts
    /// that point at a missing file, and unknown sync-state values.
    pub fn fsck(&self) -> Result<Vec<FsckIssue>, StoreError> {
        let mut issues = Vec::new();

        let mut stmt = self
            .conn
            .prepare("SELECT id, part_count, sync_state FROM files")?;
        let files = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        for file in files {
            let (id, part_count, sync_state) = file?;
            if SyncState::from_i64(sync_state).is_err() {
                issues.push(FsckIssue::BadSyncState {
                    file_id: id,
                    value: sync_state,
                });
            }
            let actual: i64 = self.conn.query_row(
                "SELECT COUNT(*) FROM parts WHERE file_id = ?1",
                params![id],
                |row| row.get(0),
            )?;
            if actual != part_count {
                issues.push(FsckIssue::MissingParts {
                    file_id: id,
                    expected: part_count,
                    actual,
                });
            }
        }

        let mut stmt = self.conn.prepare(
            "SELECT p.file_id, p.part_index FROM parts p
                      LEFT JOIN files f ON f.id = p.file_id
                      WHERE f.id IS NULL",
        )?;
        let orphans =
            stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
        for orphan in orphans {
            let (file_id, part_index) = orphan?;
            issues.push(FsckIssue::OrphanPart {
                file_id,
                part_index,
            });
        }

        Ok(issues)
    }
}

fn row_to_file(row: &rusqlite::Row<'_>) -> rusqlite::Result<FileRow> {
    let sync_state: i64 = row.get(8)?;
    // An unknown value must not silently become a state, so it is mapped to
    // `Error`; `fsck` reports the exact value.
    let sync_state = SyncState::from_i64(sync_state).unwrap_or(SyncState::Error);
    Ok(FileRow {
        id: row.get(0)?,
        name_blob: row.get(1)?,
        path_blob: row.get(2)?,
        size: row.get(3)?,
        mtime: row.get(4)?,
        sha256: row.get(5)?,
        part_count: row.get(6)?,
        wrapped_key: row.get(7)?,
        sync_state,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}

fn row_to_part(row: &rusqlite::Row<'_>) -> rusqlite::Result<PartRow> {
    Ok(PartRow {
        file_id: row.get(0)?,
        part_index: row.get(1)?,
        size: row.get(2)?,
        sha256: row.get(3)?,
        message_id: row.get(4)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(tag: u8) -> Vec<u8> {
        vec![tag; 12]
    }

    fn new_file(path_tag: u8, size: i64, parts: i64) -> NewFile {
        NewFile {
            name_blob: blob(path_tag),
            path_blob: blob(path_tag),
            size,
            mtime: 1_700_000_000 + size,
            sha256: "ab".repeat(32),
            part_count: parts,
            wrapped_key: vec![0u8; 46],
        }
    }

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    #[test]
    fn schema_is_created_and_versioned() {
        let store = store();
        assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(store.count_files().unwrap(), 0);
    }

    #[test]
    fn wal_is_not_applicable_in_memory() {
        let store = store();
        assert!(!store.enable_wal().unwrap());
    }

    #[test]
    fn insert_and_fetch_round_trips() {
        let store = store();
        let id = store.insert_file(&new_file(1, 1234, 1)).unwrap();
        let row = store.get_file(id).unwrap().expect("file exists");
        assert_eq!(row.id, id);
        assert_eq!(row.size, 1234);
        assert_eq!(row.part_count, 1);
        assert_eq!(row.sync_state, SyncState::Pending, "new files are pending");
        assert_eq!(row.name_blob, blob(1));
        assert_eq!(row.wrapped_key.len(), 46);
    }

    #[test]
    fn get_missing_file_is_none() {
        let store = store();
        assert!(store.get_file(999).unwrap().is_none());
    }

    #[test]
    fn negative_values_are_rejected() {
        let store = store();
        assert!(matches!(
            store.insert_file(&new_file(2, -1, 1)),
            Err(StoreError::Negative(-1))
        ));
        assert!(matches!(
            store.insert_file(&new_file(2, 1, -1)),
            Err(StoreError::Negative(-1))
        ));
    }

    #[test]
    fn duplicate_paths_are_rejected() {
        let store = store();
        store.insert_file(&new_file(3, 1, 1)).unwrap();
        let err = store.insert_file(&new_file(3, 2, 1)).unwrap_err();
        assert!(matches!(err, StoreError::Sqlite(_)));
    }

    #[test]
    fn list_is_newest_first_and_paginates() {
        let store = store();
        for tag in 1..=3 {
            let file = NewFile {
                mtime: 100 + tag as i64,
                ..new_file(tag, 10, 1)
            };
            store.insert_file(&file).unwrap();
        }
        let all = store.list_files(10, 0).unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].mtime, 103);
        assert_eq!(all[2].mtime, 101);
        let page = store.list_files(2, 0).unwrap();
        assert_eq!(page.len(), 2);
        assert_eq!(page[0].mtime, 103);
        let tail = store.list_files(2, 2).unwrap();
        assert_eq!(tail.len(), 1);
        assert_eq!(tail[0].mtime, 101);
    }

    #[test]
    fn sync_state_round_trips() {
        let store = store();
        let id = store.insert_file(&new_file(4, 1, 1)).unwrap();
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Pending
        );
        store.set_sync_state(id, SyncState::Synced).unwrap();
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Synced
        );
        store.set_sync_state(id, SyncState::Error).unwrap();
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Error
        );
    }

    #[test]
    fn sync_state_has_exactly_three_values() {
        assert_eq!(SyncState::Synced.to_i64(), 0);
        assert_eq!(SyncState::Pending.to_i64(), 1);
        assert_eq!(SyncState::Error.to_i64(), 2);
        for value in [0, 1, 2] {
            assert!(SyncState::from_i64(value).is_ok());
        }
        assert!(matches!(
            SyncState::from_i64(7),
            Err(StoreError::BadSyncState(7))
        ));
    }

    #[test]
    fn set_sync_state_missing_file_is_an_error() {
        let store = store();
        assert!(matches!(
            store.set_sync_state(42, SyncState::Synced),
            Err(StoreError::NotFound(_))
        ));
    }

    #[test]
    fn parts_are_replaced_and_ordered() {
        let store = store();
        let id = store.insert_file(&new_file(5, 30, 3)).unwrap();
        store
            .replace_parts(&[
                PartRow {
                    file_id: id,
                    part_index: 2,
                    size: 10,
                    sha256: "cd".repeat(32),
                    message_id: None,
                },
                PartRow {
                    file_id: id,
                    part_index: 0,
                    size: 10,
                    sha256: "ab".repeat(32),
                    message_id: None,
                },
                PartRow {
                    file_id: id,
                    part_index: 1,
                    size: 10,
                    sha256: "bc".repeat(32),
                    message_id: None,
                },
            ])
            .unwrap();
        let parts = store.parts_of(id).unwrap();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].part_index, 0);
        assert_eq!(parts[2].part_index, 2);
        assert!(store.fsck().unwrap().is_empty());
    }

    #[test]
    fn replace_parts_overwrites() {
        let store = store();
        let id = store.insert_file(&new_file(6, 20, 2)).unwrap();
        store
            .replace_parts(&[PartRow {
                file_id: id,
                part_index: 0,
                size: 20,
                sha256: "ab".repeat(32),
                message_id: None,
            }])
            .unwrap();
        store
            .replace_parts(&[
                PartRow {
                    file_id: id,
                    part_index: 0,
                    size: 10,
                    sha256: "ab".repeat(32),
                    message_id: Some(77),
                },
                PartRow {
                    file_id: id,
                    part_index: 1,
                    size: 10,
                    sha256: "cd".repeat(32),
                    message_id: None,
                },
            ])
            .unwrap();
        let parts = store.parts_of(id).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].message_id, Some(77));
        assert!(store.fsck().unwrap().is_empty());
    }

    #[test]
    fn set_part_message_updates_one_part() {
        let store = store();
        let id = store.insert_file(&new_file(7, 20, 2)).unwrap();
        store
            .replace_parts(&[
                PartRow {
                    file_id: id,
                    part_index: 0,
                    size: 10,
                    sha256: "ab".repeat(32),
                    message_id: None,
                },
                PartRow {
                    file_id: id,
                    part_index: 1,
                    size: 10,
                    sha256: "cd".repeat(32),
                    message_id: None,
                },
            ])
            .unwrap();
        store.set_part_message(id, 1, 999).unwrap();
        let parts = store.parts_of(id).unwrap();
        assert_eq!(parts[0].message_id, None);
        assert_eq!(parts[1].message_id, Some(999));
    }

    #[test]
    fn oplog_is_ordered_and_incremental() {
        let store = store();
        let first = store
            .append_oplog("upload", "/a", Some("{\"n\":1}"))
            .unwrap();
        let second = store.append_oplog("delete", "/b", None).unwrap();
        assert!(second > first);
        let entries = store.oplog_after(0, 10).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].kind, "upload");
        assert_eq!(entries[0].path, "/a");
        assert_eq!(entries[0].payload.as_deref(), Some("{\"n\":1}"));
        assert_eq!(entries[1].kind, "delete");
        assert_eq!(entries[1].payload, None);
        let later = store.oplog_after(first, 10).unwrap();
        assert_eq!(later.len(), 1);
        assert_eq!(later[0].kind, "delete");
        let limited = store.oplog_after(0, 1).unwrap();
        assert_eq!(limited.len(), 1);
        assert_eq!(limited[0].kind, "upload");
    }

    #[test]
    fn delete_removes_parts_too() {
        let store = store();
        let id = store.insert_file(&new_file(8, 20, 2)).unwrap();
        store
            .replace_parts(&[PartRow {
                file_id: id,
                part_index: 0,
                size: 20,
                sha256: "ab".repeat(32),
                message_id: None,
            }])
            .unwrap();
        store.delete_file(id).unwrap();
        assert!(store.get_file(id).unwrap().is_none());
        assert!(store.parts_of(id).unwrap().is_empty());
    }

    #[test]
    fn fsck_reports_a_missing_part() {
        let store = store();
        let id = store.insert_file(&new_file(9, 30, 3)).unwrap();
        store
            .replace_parts(&[PartRow {
                file_id: id,
                part_index: 0,
                size: 30,
                sha256: "ab".repeat(32),
                message_id: None,
            }])
            .unwrap();
        let issues = store.fsck().unwrap();
        assert_eq!(
            issues,
            vec![FsckIssue::MissingParts {
                file_id: id,
                expected: 3,
                actual: 1
            }]
        );
    }

    #[test]
    fn fsck_reports_a_bad_sync_state() {
        let store = store();
        let id = store.insert_file(&new_file(10, 10, 1)).unwrap();
        store
            .replace_parts(&[PartRow {
                file_id: id,
                part_index: 0,
                size: 10,
                sha256: "ab".repeat(32),
                message_id: None,
            }])
            .unwrap();
        store
            .conn
            .execute("UPDATE files SET sync_state = 9 WHERE id = ?1", params![id])
            .unwrap();
        let issues = store.fsck().unwrap();
        assert_eq!(
            issues,
            vec![FsckIssue::BadSyncState {
                file_id: id,
                value: 9
            }]
        );
        // An unknown state must not silently become a valid one.
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Error
        );
    }

    #[test]
    fn fsck_is_clean_on_a_consistent_store() {
        let store = store();
        let id = store.insert_file(&new_file(11, 10, 1)).unwrap();
        store
            .replace_parts(&[PartRow {
                file_id: id,
                part_index: 0,
                size: 10,
                sha256: "ab".repeat(32),
                message_id: None,
            }])
            .unwrap();
        assert!(store.fsck().unwrap().is_empty());
    }

    #[test]
    fn replace_parts_rejects_negative_values() {
        let store = store();
        let err = store
            .replace_parts(&[PartRow {
                file_id: 1,
                part_index: 0,
                size: -5,
                sha256: "ab".repeat(32),
                message_id: None,
            }])
            .unwrap_err();
        assert!(matches!(err, StoreError::Negative(-5)));
    }

    #[test]
    fn a_file_on_disk_opens_with_the_same_schema() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("tg-store-test-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let store = Store::open(path.to_str().unwrap()).unwrap();
            assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
            assert!(store.enable_wal().unwrap(), "a file database uses WAL");
            let id = store.insert_file(&new_file(12, 5, 1)).unwrap();
            store
                .replace_parts(&[PartRow {
                    file_id: id,
                    part_index: 0,
                    size: 5,
                    sha256: "ab".repeat(32),
                    message_id: None,
                }])
                .unwrap();
        }
        {
            let store = Store::open(path.to_str().unwrap()).unwrap();
            assert_eq!(store.count_files().unwrap(), 1);
            assert!(store.fsck().unwrap().is_empty());
        }
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}-wal", path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", path.display()));
    }
}
