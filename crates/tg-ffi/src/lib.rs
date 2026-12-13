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
