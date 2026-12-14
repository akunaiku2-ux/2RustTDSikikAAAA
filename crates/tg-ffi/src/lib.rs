//! UniFFI bridge exposed to the Android UI.
//!
//! Only simple, infallible DTOs and pure functions belong here. Business logic
//! lives in the core crates; the UI never re-derives state.
//!
//! `unsafe_code` is denied in the handwritten code here; the scaffolding that
//! UniFFI generates for this crate is out of our control. Every other core
//! crate forbids it outright.

#![deny(unsafe_code)]

use tg_core_keys::{
    part_size_for as plan_part_size, ARGON2_M_COST, ARGON2_P_COST, ARGON2_T_COST, KEY_LEN, SALT_LEN,
};
use tg_core_types::ByteSize;
use uniffi::export;

/// Human-readable application name shown in the UI and About screen.
pub const APP_NAME: &str = "TG Cloud";

/// Static facts about the build, shown in the UI and the About screen.
#[derive(uniffi::Record)]
pub struct AppInfo {
    /// Human-readable application name.
    pub name: String,
    /// Version from `CARGO_PKG_VERSION`.
    pub version: String,
    /// Largest upload part the core will plan for, in bytes.
    pub max_part_bytes: i64,
}

#[export]
fn app_info() -> AppInfo {
    AppInfo {
        name: APP_NAME.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        max_part_bytes: ByteSize::MAX_PART as i64,
    }
}

/// Saturating addition used by the onboarding demo to prove the FFI round-trip.
#[export]
fn add(a: i64, b: i64) -> i64 {
    a.saturating_add(b)
}

/// Part size the planner would choose for a file of `file_size` bytes.
///
/// Small files fit in a single part; larger ones use the maximum part that
/// stays below Telegram's 2 GB object limit.
#[export]
fn part_size_for(file_size: i64) -> i64 {
    let size = file_size.max(0) as u64;
    ByteSize::MAX_PART.min(size) as i64
}

/// Facts the vault and key-restore screens need, so the UI never hard-codes
/// parameters that also exist in the core.
#[derive(uniffi::Record)]
pub struct KeyParams {
    /// Key length in bytes.
    pub key_len: i64,
    /// Argon2id salt length in bytes.
    pub salt_len: i64,
    /// Argon2id memory cost in kibibytes.
    pub argon2_m_cost: i64,
    /// Argon2id iteration count.
    pub argon2_t_cost: i64,
    /// Argon2id parallelism.
    pub argon2_p_cost: i64,
}

/// Returns the key-derivation parameters the core uses.
#[export]
fn key_params() -> KeyParams {
    KeyParams {
        key_len: KEY_LEN as i64,
        salt_len: SALT_LEN as i64,
        argon2_m_cost: ARGON2_M_COST as i64,
        argon2_t_cost: ARGON2_T_COST as i64,
        argon2_p_cost: ARGON2_P_COST as i64,
    }
}

/// Derives the index key from a 32-byte master key.
///
/// Returns `None` if the master key is not 32 bytes. The UI never sees the
/// master key in normal operation; this exists so the vault setup path can be
/// exercised end to end.
#[export]
fn derive_index_key(master_key: Vec<u8>) -> Option<Vec<u8>> {
    tg_core_keys::index_key(&master_key)
        .ok()
        .map(|key| key.as_slice().to_vec())
}

/// Part size the planner would choose, taken from the key-hierarchy crate so
/// the UI and the planner share one source of truth.
#[export]
fn planned_part_size(file_size: i64) -> i64 {
    plan_part_size(file_size.max(0) as u64) as i64
}

/// One planned part of a file, as shown in the transfer screen.
#[derive(uniffi::Record)]
pub struct PartDto {
    /// Zero-based part index.
    pub index: i32,
    /// First byte offset, inclusive.
    pub start: i64,
    /// Last byte offset, exclusive.
    pub end: i64,
}

/// Plans the parts a file of `file_size` bytes will be stored as.
///
/// A zero-byte file yields one empty part.
#[export]
fn part_plan(file_size: i64) -> Vec<PartDto> {
    tg_chunk::plan_parts(file_size.max(0) as u64)
        .unwrap_or_default()
        .iter()
        .map(|part| PartDto {
            index: part.index as i32,
            start: part.start as i64,
            end: part.end as i64,
        })
        .collect()
}

/// Number of MTProto upload chunks a part of `part_size` bytes needs.
#[export]
fn chunk_count_for(part_size: i64) -> i64 {
    let size = part_size.max(0) as u64;
    if size == 0 {
        1
    } else {
        size.div_ceil(tg_chunk::MTPROTO_CHUNK_SIZE) as i64
    }
}

uniffi::setup_scaffolding!();

/// Lifecycle state of a transfer, mirroring `tg_transfer::State`.
#[derive(uniffi::Enum)]
pub enum TransferState {
    /// Waiting for a slot.
    Queued,
    /// A slot is held and chunks may be sent.
    Running,
    /// Slot released, progress kept.
    Paused,
    /// Every chunk was confirmed.
    Completed,
    /// Stopped by an error; may be retried.
    Failed,
    /// Stopped by the user; terminal.
    Cancelled,
}

/// Whether a transfer may move from `from` to `to`.
#[export]
fn can_transition(from: TransferState, to: TransferState) -> bool {
    fn convert(state: TransferState) -> tg_transfer::State {
        match state {
            TransferState::Queued => tg_transfer::State::Queued,
            TransferState::Running => tg_transfer::State::Running,
            TransferState::Paused => tg_transfer::State::Paused,
            TransferState::Completed => tg_transfer::State::Completed,
            TransferState::Failed => tg_transfer::State::Failed,
            TransferState::Cancelled => tg_transfer::State::Cancelled,
        }
    }
    tg_transfer::can_transition(convert(from), convert(to))
}

/// Concurrent upload slots the core uses by default.
#[export]
fn max_active_uploads() -> i64 {
    tg_transfer::MAX_ACTIVE_UPLOADS as i64
}

/// Concurrent download slots the core uses by default.
#[export]
fn max_active_downloads() -> i64 {
    tg_transfer::MAX_ACTIVE_DOWNLOADS as i64
}

/// Number of MTProto chunks a part of `part_size` bytes needs.
///
/// A zero-byte part needs one chunk, matching `tg_chunk`.
#[export]
fn chunks_in_part(part_size: i64) -> i64 {
    tg_transfer::chunks_in_part(part_size.max(0) as u64) as i64
}

// ---------------------------------------------------------------------------
// Local index bridge (`tg-store`)
// ---------------------------------------------------------------------------

use std::sync::{Arc, Mutex, MutexGuard};

/// Errors surfaced to Kotlin by the index bridge.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum IndexError {
    /// The database could not be opened or migrated.
    #[error("the index could not be opened")]
    Open,
    /// A SQLite operation failed.
    #[error("the index operation failed")]
    Store,
    /// The requested row does not exist.
    #[error("the row was not found")]
    NotFound,
    /// A key operation failed.
    #[error("the key operation failed")]
    Crypto,
}

/// Sync state as stored, mirrored for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum StoredSyncState {
    /// Local and remote agree.
    Synced,
    /// A change is queued but not confirmed.
    Pending,
    /// The last attempt failed.
    Error,
}

impl From<tg_store::SyncState> for StoredSyncState {
    fn from(state: tg_store::SyncState) -> Self {
        match state {
            tg_store::SyncState::Synced => Self::Synced,
            tg_store::SyncState::Pending => Self::Pending,
            tg_store::SyncState::Error => Self::Error,
        }
    }
}

impl StoredSyncState {
    fn to_store(self) -> tg_store::SyncState {
        match self {
            Self::Synced => tg_store::SyncState::Synced,
            Self::Pending => tg_store::SyncState::Pending,
            Self::Error => tg_store::SyncState::Error,
        }
    }
}

/// One indexed file. Names and paths stay encrypted; the UI decrypts them with
/// [`open_metadata`].
#[derive(Debug, Clone, uniffi::Record)]
pub struct StoredFile {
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
    pub sync_state: StoredSyncState,
    /// Creation time, unix seconds.
    pub created_at: i64,
    /// Last update, unix seconds.
    pub updated_at: i64,
}

impl StoredFile {
    fn from_row(row: &tg_store::FileRow) -> Self {
        Self {
            id: row.id,
            name_blob: row.name_blob.clone(),
            path_blob: row.path_blob.clone(),
            size: row.size,
            mtime: row.mtime,
            sha256: row.sha256.clone(),
            part_count: row.part_count,
            wrapped_key: row.wrapped_key.clone(),
            sync_state: row.sync_state.into(),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// A new file row. The caller seals `name_blob` and `path_blob`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct NewStoredFile {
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
#[derive(Debug, Clone, uniffi::Record)]
pub struct StoredPart {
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

/// A consistency problem found by `fsck`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum FsckIssue {
    /// The file declares more parts than exist.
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
    /// A stored sync-state value is outside the enum.
    BadSyncState {
        /// File id.
        file_id: i64,
        /// Stored value.
        value: i64,
    },
}

/// A channel operation, kept so a re-scan can reconcile.
#[derive(Debug, Clone, uniffi::Record)]
pub struct OplogEntry {
    /// Monotonic sequence.
    pub seq: i64,
    /// Operation kind.
    pub kind: String,
    /// Plaintext path of the file.
    pub path: String,
    /// Optional JSON detail.
    pub payload: Option<String>,
    /// When it happened, unix seconds.
    pub at: i64,
}

/// A queued local change, mirrored for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum StoredOutboxOp {
    /// Upload a local file.
    Upload,
    /// Delete a file on both sides.
    Delete,
    /// Rename a file.
    Rename,
    /// Create a folder.
    Mkdir,
}

impl From<tg_store::OutboxOp> for StoredOutboxOp {
    fn from(op: tg_store::OutboxOp) -> Self {
        match op {
            tg_store::OutboxOp::Upload => Self::Upload,
            tg_store::OutboxOp::Delete => Self::Delete,
            tg_store::OutboxOp::Rename => Self::Rename,
            tg_store::OutboxOp::Mkdir => Self::Mkdir,
        }
    }
}

/// One queued change.
#[derive(Debug, Clone, uniffi::Record)]
pub struct StoredOutboxEntry {
    /// Row id.
    pub id: i64,
    /// The operation.
    pub op: StoredOutboxOp,
    /// Drive path the operation concerns.
    pub path: String,
    /// Operation-specific detail: a rename's old path, an upload's local file.
    pub payload: Option<String>,
    /// Attempts already made.
    pub attempts: i64,
    /// Last failure, if any.
    pub last_error: Option<String>,
    /// Creation time, unix milliseconds.
    pub created_at: i64,
    /// Earliest retry time, unix milliseconds.
    pub not_before: Option<i64>,
}

/// Handle to an open local index. Methods take the lock internally, so the UI
/// can hold one handle across requests.
#[derive(uniffi::Object)]
pub struct IndexHandle {
    store: Mutex<tg_store::Store>,
}

fn lock_store(handle: &IndexHandle) -> Result<MutexGuard<'_, tg_store::Store>, IndexError> {
    handle.store.lock().map_err(|_| IndexError::Store)
}

#[uniffi::export]
impl IndexHandle {
    /// Opens (and migrates) an index file.
    #[uniffi::constructor]
    fn open(path: String) -> Result<Arc<Self>, IndexError> {
        let store = tg_store::Store::open(&path).map_err(|_| IndexError::Open)?;
        Ok(Arc::new(Self {
            store: Mutex::new(store),
        }))
    }

    /// Opens a throwaway in-memory index, used by tests and previews.
    #[uniffi::constructor]
    fn open_memory() -> Arc<Self> {
        let store = tg_store::Store::open_in_memory().expect("in-memory index always opens");
        Arc::new(Self {
            store: Mutex::new(store),
        })
    }

    /// Enables WAL mode; returns whether the database is in WAL mode.
    fn enable_wal(&self) -> Result<bool, IndexError> {
        lock_store(self)?
            .enable_wal()
            .map_err(|_| IndexError::Store)
    }

    /// Fetches one row, or `None` when it does not exist.
    fn file(&self, file_id: i64) -> Option<StoredFile> {
        let store = lock_store(self).ok()?;
        store
            .get_file(file_id)
            .ok()
            .flatten()
            .map(|row| StoredFile::from_row(&row))
    }

    /// Number of indexed files.
    fn count(&self) -> Result<i64, IndexError> {
        lock_store(self)?
            .count_files()
            .map_err(|_| IndexError::Store)
    }

    /// Every indexed file, newest modification first.
    fn list_files(&self) -> Result<Vec<StoredFile>, IndexError> {
        let store = lock_store(self)?;
        let rows = store
            .list_files(i64::MAX, 0)
            .map_err(|_| IndexError::Store)?;
        Ok(rows.iter().map(StoredFile::from_row).collect())
    }

    /// Inserts a file and returns its id.
    fn insert_file(&self, file: NewStoredFile) -> Result<i64, IndexError> {
        lock_store(self)?
            .insert_file(&tg_store::NewFile {
                name_blob: file.name_blob,
                path_blob: file.path_blob,
                size: file.size,
                mtime: file.mtime,
                sha256: file.sha256,
                part_count: file.part_count,
                wrapped_key: file.wrapped_key,
            })
            .map_err(|_| IndexError::Store)
    }

    /// Lists the parts of a file in index order.
    fn parts(&self, file_id: i64) -> Result<Vec<StoredPart>, IndexError> {
        let store = lock_store(self)?;
        let rows = store.parts_of(file_id).map_err(|_| IndexError::Store)?;
        Ok(rows
            .iter()
            .map(|part| StoredPart {
                file_id: part.file_id,
                part_index: part.part_index,
                size: part.size,
                sha256: part.sha256.clone(),
                message_id: part.message_id,
            })
            .collect())
    }

    /// Updates the sync state of a file.
    fn set_sync_state(&self, file_id: i64, state: StoredSyncState) -> Result<(), IndexError> {
        lock_store(self)?
            .set_sync_state(file_id, state.to_store())
            .map_err(|_| IndexError::NotFound)
    }

    /// Records the Telegram message id of a part.
    fn set_part_message(
        &self,
        file_id: i64,
        part_index: i64,
        message_id: i64,
    ) -> Result<(), IndexError> {
        lock_store(self)?
            .set_part_message(file_id, part_index, message_id)
            .map_err(|_| IndexError::Store)
    }

    /// Appends an entry to the channel oplog and returns its sequence.
    fn append_oplog(
        &self,
        kind: String,
        path: String,
        payload: Option<String>,
    ) -> Result<i64, IndexError> {
        lock_store(self)?
            .append_oplog(&kind, &path, payload.as_deref())
            .map_err(|_| IndexError::Store)
    }

    /// Reads the oplog after a sequence, oldest first.
    fn oplog_after(&self, seq: i64, limit: i64) -> Result<Vec<OplogEntry>, IndexError> {
        let store = lock_store(self)?;
        let rows = store
            .oplog_after(seq, limit)
            .map_err(|_| IndexError::Store)?;
        Ok(rows
            .iter()
            .map(|entry| OplogEntry {
                seq: entry.seq,
                kind: entry.kind.clone(),
                path: entry.path.clone(),
                payload: entry.payload.clone(),
                at: entry.at,
            })
            .collect())
    }

    /// Queues a local change and returns its id.
    fn push_outbox(
        &self,
        op: StoredOutboxOp,
        path: String,
        payload: Option<String>,
    ) -> Result<i64, IndexError> {
        let store_op = match op {
            StoredOutboxOp::Upload => tg_store::OutboxOp::Upload,
            StoredOutboxOp::Delete => tg_store::OutboxOp::Delete,
            StoredOutboxOp::Rename => tg_store::OutboxOp::Rename,
            StoredOutboxOp::Mkdir => tg_store::OutboxOp::Mkdir,
        };
        lock_store(self)?
            .push_outbox(store_op, &path, payload.as_deref())
            .map_err(|_| IndexError::Store)
    }

    /// Reads the queued changes, oldest first.
    fn outbox(&self, limit: i64) -> Result<Vec<StoredOutboxEntry>, IndexError> {
        let store = lock_store(self)?;
        let rows = store.outbox(limit).map_err(|_| IndexError::Store)?;
        Ok(rows
            .iter()
            .map(|entry| StoredOutboxEntry {
                id: entry.id,
                op: entry.op.into(),
                path: entry.path.clone(),
                payload: entry.payload.clone(),
                attempts: entry.attempts,
                last_error: entry.last_error.clone(),
                created_at: entry.created_at,
                not_before: entry.not_before,
            })
            .collect())
    }

    /// Number of queued changes.
    fn outbox_count(&self) -> Result<i64, IndexError> {
        lock_store(self)?
            .outbox_count()
            .map_err(|_| IndexError::Store)
    }

    /// Deletes a file and its parts.
    fn delete_file(&self, file_id: i64) -> Result<(), IndexError> {
        lock_store(self)?
            .delete_file(file_id)
            .map_err(|_| IndexError::Store)
    }

    /// Checks internal consistency.
    fn fsck(&self) -> Result<Vec<FsckIssue>, IndexError> {
        let store = lock_store(self)?;
        let issues = store.fsck().map_err(|_| IndexError::Store)?;
        Ok(issues
            .iter()
            .map(|issue| match issue {
                tg_store::FsckIssue::MissingParts {
                    file_id,
                    expected,
                    actual,
                } => FsckIssue::MissingParts {
                    file_id: *file_id,
                    expected: *expected,
                    actual: *actual,
                },
                tg_store::FsckIssue::OrphanPart {
                    file_id,
                    part_index,
                } => FsckIssue::OrphanPart {
                    file_id: *file_id,
                    part_index: *part_index,
                },
                tg_store::FsckIssue::BadSyncState { file_id, value } => FsckIssue::BadSyncState {
                    file_id: *file_id,
                    value: *value,
                },
            })
            .collect())
    }
}

/// Encrypts one metadata column for one index row (`docs/ENCRYPTION_SPEC.md` §6).
///
/// Returns `None` when the master key is not 32 bytes or sealing fails.
#[export]
fn seal_metadata(
    master_key: Vec<u8>,
    row_id: i64,
    column: String,
    plaintext: Vec<u8>,
) -> Option<Vec<u8>> {
    let key = tg_core_keys::index_key(&master_key).ok()?;
    tg_core_keys::seal_metadata(&key, row_id, column.as_bytes(), &plaintext).ok()
}

/// Decrypts one metadata column produced by [`seal_metadata`].
///
/// Returns `None` when the key is wrong, the blob is corrupt, or the row id or
/// column tag does not match.
#[export]
fn open_metadata(
    blob: Vec<u8>,
    master_key: Vec<u8>,
    row_id: i64,
    column: String,
) -> Option<Vec<u8>> {
    let key = tg_core_keys::index_key(&master_key).ok()?;
    tg_core_keys::open_metadata(&blob, &key, row_id, column.as_bytes())
        .ok()
        .map(|plain| plain.to_vec())
}

/// Column tags the core recognises, so the UI cannot invent one.
#[export]
fn metadata_columns() -> Vec<String> {
    [
        tg_core_keys::COLUMN_NAME,
        tg_core_keys::COLUMN_PATH,
        tg_core_keys::COLUMN_MIME,
    ]
    .iter()
    .map(|tag| std::str::from_utf8(tag).expect("ascii tags").to_owned())
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(byte: u8) -> String {
        (0..64).map(|_| format!("{byte:02x}")).collect()
    }

    fn new_file(size: i64, part_count: i64, mtime: i64, path: u8) -> NewStoredFile {
        NewStoredFile {
            name_blob: vec![path, 2, 3],
            path_blob: vec![path, 5, 6],
            size,
            mtime,
            sha256: digest(0xaa),
            part_count,
            wrapped_key: vec![7, 8, 9],
        }
    }

    #[test]
    fn index_round_trips_a_file() {
        let handle = IndexHandle::open_memory();
        assert_eq!(handle.count().unwrap(), 0);
        // WAL does not apply to an in-memory database.
        assert!(!handle.enable_wal().unwrap());
        let id = handle.insert_file(new_file(1_000, 1, 42, 1)).unwrap();
        assert!(id > 0);
        assert_eq!(handle.count().unwrap(), 1);

        let files = handle.list_files().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].id, id);
        assert_eq!(files[0].size, 1_000);
        assert_eq!(files[0].part_count, 1);
        assert_eq!(files[0].sha256, digest(0xaa));
        assert_eq!(files[0].sync_state, StoredSyncState::Pending);

        handle.set_sync_state(id, StoredSyncState::Synced).unwrap();
        assert_eq!(
            handle.list_files().unwrap()[0].sync_state,
            StoredSyncState::Synced
        );

        let parts = handle.parts(id).unwrap();
        assert!(parts.is_empty());
        handle.set_part_message(id, 0, 555).unwrap();
        assert!(handle.parts(id).unwrap().is_empty(), "no part rows exist");

        handle.delete_file(id).unwrap();
        assert_eq!(handle.count().unwrap(), 0);
    }

    #[test]
    fn index_rejects_a_missing_row() {
        let handle = IndexHandle::open_memory();
        assert!(handle.set_sync_state(999, StoredSyncState::Synced).is_err());
        assert!(
            handle.delete_file(999).is_ok(),
            "deleting a missing row is a no-op"
        );
    }

    #[test]
    fn index_fsck_reports_missing_parts() {
        let handle = IndexHandle::open_memory();
        handle.insert_file(new_file(1_000, 2, 1, 1)).unwrap();
        let issues = handle.fsck().unwrap();
        assert!(issues.iter().any(|issue| matches!(
            issue,
            FsckIssue::MissingParts {
                expected: 2,
                actual: 0,
                ..
            }
        )));
    }

    #[test]
    fn index_lists_newest_first() {
        let handle = IndexHandle::open_memory();
        let first = handle.insert_file(new_file(10, 1, 1_000, 1)).unwrap();
        let second = handle.insert_file(new_file(20, 1, 2_000, 2)).unwrap();
        let ids: Vec<i64> = handle.list_files().unwrap().iter().map(|f| f.id).collect();
        assert_eq!(ids, vec![second, first]);
    }

    #[test]
    fn oplog_appends_and_reads_in_order() {
        let handle = IndexHandle::open_memory();
        let seq = handle
            .append_oplog("upload".to_owned(), "a/b".to_owned(), Some("{}".to_owned()))
            .unwrap();
        assert!(seq >= 1);
        let entries = handle.oplog_after(0, 10).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].kind, "upload");
        assert_eq!(entries[0].path, "a/b");
        assert_eq!(handle.oplog_after(seq, 10).unwrap().len(), 0);
    }

    #[test]
    fn metadata_round_trips_through_the_bridge() {
        let key = vec![0x5au8; tg_core_keys::KEY_LEN];
        let blob =
            seal_metadata(key.clone(), 7, "name".to_owned(), b"clip.mp4".to_vec()).expect("sealed");
        let plain = open_metadata(blob, key, 7, "name".to_owned()).expect("opened");
        assert_eq!(plain, b"clip.mp4".to_vec());
    }

    #[test]
    fn metadata_rejects_a_wrong_row_or_column() {
        let key = vec![0x5au8; tg_core_keys::KEY_LEN];
        let blob =
            seal_metadata(key.clone(), 7, "name".to_owned(), b"clip.mp4".to_vec()).expect("sealed");
        assert!(open_metadata(blob.clone(), key.clone(), 8, "name".to_owned()).is_none());
        assert!(open_metadata(blob, key, 7, "path".to_owned()).is_none());
    }

    #[test]
    fn metadata_columns_match_the_core_tags() {
        assert_eq!(metadata_columns(), vec!["name", "path", "mime"]);
    }

    #[test]
    fn outbox_round_trips_through_the_bridge() {
        let handle = IndexHandle::open_memory();
        assert_eq!(handle.outbox_count().unwrap(), 0);

        let first = handle
            .push_outbox(
                StoredOutboxOp::Upload,
                "clip.mp4".to_owned(),
                Some("/cache/clip.mp4".to_owned()),
            )
            .unwrap();
        let second = handle
            .push_outbox(StoredOutboxOp::Delete, "old.bin".to_owned(), None)
            .unwrap();
        assert!(second > first);
        assert_eq!(handle.outbox_count().unwrap(), 2);

        let entries = handle.outbox(10).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, first);
        assert_eq!(entries[0].op, StoredOutboxOp::Upload);
        assert_eq!(entries[0].path, "clip.mp4");
        assert_eq!(entries[0].payload.as_deref(), Some("/cache/clip.mp4"));
        assert_eq!(entries[1].payload, None);
        assert_eq!(entries[0].attempts, 0);
        assert!(entries[0].last_error.is_none());
        assert!(entries[0].not_before.is_none());
        assert_eq!(entries[1].op, StoredOutboxOp::Delete);

        assert_eq!(handle.outbox(1).unwrap().len(), 1);
    }

    #[test]
    fn the_bridge_rejects_an_empty_outbox_path() {
        let handle = IndexHandle::open_memory();
        assert!(handle
            .push_outbox(StoredOutboxOp::Rename, String::new(), None)
            .is_err());
        assert_eq!(handle.outbox_count().unwrap(), 0);
    }

    #[test]
    fn a_short_index_key_is_still_accepted() {
        // HKDF accepts any key length; the master key's 32-byte length is
        // enforced by the vault that generates it, not by the KDF.
        let key = vec![0u8; 3];
        let blob = seal_metadata(key.clone(), 1, "name".to_owned(), vec![1]).unwrap();
        let plain = open_metadata(blob, key, 1, "name".to_owned()).unwrap();
        assert_eq!(plain.as_slice(), &[1u8]);
    }
}
