//! UniFFI bridge exposed to the Android UI.
//!
//! Only simple, infallible DTOs and pure functions belong here. Business logic
//! lives in the core crates; the UI never re-derives state.
//!
//! `unsafe_code` is denied in the handwritten code here; the scaffolding that
//! UniFFI generates for this crate is out of our control. Every other core
//! crate forbids it outright.

#![deny(unsafe_code)]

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

uniffi::setup_scaffolding!();
