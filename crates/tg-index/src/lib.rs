//! Local index facade and channel reconciler (F3).
//!
//! `tg-store` owns the SQLite schema. This crate owns the *decisions*: given a
//! snapshot of the index and a scan of the Telegram channel, it reports which
//! parts agree, which are missing, which are orphans, and which rows are
//! internally inconsistent.
//!
//! It performs no I/O of its own — the caller supplies the rows — so the rules
//! are unit-testable without a database, a network or a real account. The thin
//! [`IndexSource`] / [`StoreSource`] / [`Index`] facade is the only place that
//! touches a live [`Store`], and it only reads.
//!
//! ## What the reconciler can and cannot see
//!
//! File names and paths are stored as encrypted blobs
//! (`docs/ENCRYPTION_SPEC.md` §6), so the reconciler never compares plaintext
//! paths. The join key between the index and a channel scan is therefore the
//! Telegram **message id**: a channel part is matched to an index part when the
//! index recorded that message id. A channel part whose message id no index row
//! references is an [`Action::Orphan`].
//!
//! The reconciler cannot tell that a message id recorded in the index was later
//! reassigned to a different file after a delete; it only sees the id. Proving
//! ownership needs the plaintext caption, which only the caller holds.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use tg_chunk::{plan_parts, SHA256_HEX_LEN};
use tg_store::{FileRow, PartRow, Store, StoreError, SyncState};

/// A part as observed in a Telegram channel scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelPart {
    /// Telegram message id.
    pub message_id: i64,
    /// Plaintext path taken from the message caption.
    pub path: String,
    /// Zero-based part index.
    pub part_index: i64,
    /// Part size in bytes.
    pub size: i64,
    /// SHA-256 hex of the plaintext part.
    pub sha256: String,
}

/// The result of a channel scan, in any order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChannelView {
    /// Parts seen in the channel.
    pub parts: Vec<ChannelPart>,
}

impl ChannelView {
    /// An empty scan.
    pub const fn new() -> Self {
        Self { parts: Vec::new() }
    }

    /// Number of parts seen.
    pub fn len(&self) -> usize {
        self.parts.len()
    }

    /// Whether nothing was seen.
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}

/// The caption prefix that marks a message as one of ours.
pub const CAPTION_PREFIX: &str = "TGCLD1";

/// The separator between caption fields. It is `|` so a path that itself
/// contains `|` still parses: the caption is split from the right.
pub const CAPTION_SEPARATOR: char = '|';

/// A parsed message caption: which part of which file this message carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caption {
    /// Plaintext drive path, exactly as the uploader wrote it.
    pub path: String,
    /// Zero-based part index.
    pub part_index: i64,
    /// Plaintext part size in bytes.
    pub size: i64,
    /// SHA-256 hex of the plaintext part.
    pub sha256: String,
}

impl Caption {
    /// Turns this caption into the channel part a message carries.
    pub fn to_channel_part(&self, message_id: i64) -> ChannelPart {
        ChannelPart {
            message_id,
            path: self.path.clone(),
            part_index: self.part_index,
            size: self.size,
            sha256: self.sha256.clone(),
        }
    }
}

/// Why a caption could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptionError {
    /// The caption is not a `TGCLD1` caption.
    NotOurs,
    /// A field is absent.
    MissingField {
        /// Which field.
        field: &'static str,
    },
    /// The path is empty.
    EmptyPath,
    /// A negative part index or size.
    Negative {
        /// Which field.
        field: &'static str,
        /// The offending text.
        value: String,
    },
    /// A part index or size is not a number.
    NotANumber {
        /// Which field.
        field: &'static str,
        /// The offending text.
        value: String,
    },
    /// The digest is not 64 hex characters.
    BadDigest(String),
}

impl std::fmt::Display for CaptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotOurs => write!(f, "not a TGCLD1 caption"),
            Self::MissingField { field } => write!(f, "caption is missing {field}"),
            Self::EmptyPath => write!(f, "caption path is empty"),
            Self::Negative { field, value } => write!(f, "caption {field} is negative: {value}"),
            Self::NotANumber { field, value } => {
                write!(f, "caption {field} is not a number: {value}")
            }
            Self::BadDigest(value) => write!(f, "caption sha256 is not 64 hex characters: {value}"),
        }
    }
}

impl std::error::Error for CaptionError {}

fn parse_count(field: &'static str, value: &str) -> Result<i64, CaptionError> {
    let parsed = value.parse::<i64>().map_err(|_| CaptionError::NotANumber {
        field,
        value: value.to_owned(),
    })?;
    if parsed < 0 {
        return Err(CaptionError::Negative {
            field,
            value: value.to_owned(),
        });
    }
    Ok(parsed)
}

/// Builds the caption for one uploaded part.
///
/// # Errors
///
/// Returns a [`CaptionError`] when the path is empty, the counts are negative
/// or the digest is not 64 hex characters, so a bad caption can never be
/// written.
pub fn format_caption(
    path: &str,
    part_index: i64,
    size: i64,
    sha256: &str,
) -> Result<String, CaptionError> {
    if path.is_empty() {
        return Err(CaptionError::EmptyPath);
    }
    if part_index < 0 {
        return Err(CaptionError::Negative {
            field: "part index",
            value: part_index.to_string(),
        });
    }
    if size < 0 {
        return Err(CaptionError::Negative {
            field: "size",
            value: size.to_string(),
        });
    }
    if !is_hex_digest(sha256) {
        return Err(CaptionError::BadDigest(sha256.to_owned()));
    }
    Ok([
        CAPTION_PREFIX,
        path,
        &part_index.to_string(),
        &size.to_string(),
        sha256,
    ]
    .join(&CAPTION_SEPARATOR.to_string()))
}

/// Reads a caption back.
///
/// # Errors
///
/// Returns [`CaptionError::NotOurs`] when the caption belongs to another app,
/// and the other variants when a `TGCLD1` caption is malformed.
pub fn parse_caption(caption: &str) -> Result<Caption, CaptionError> {
    // `prefix|path|part|size|sha256`, where the path may itself contain the
    // separator, so the fields are taken from the right and the path is
    // whatever sits between the prefix and them.
    let fields: Vec<&str> = caption.split(CAPTION_SEPARATOR).collect();
    if fields.first().copied() != Some(CAPTION_PREFIX) {
        return Err(CaptionError::NotOurs);
    }
    if fields.len() < 5 {
        let field = match 5 - fields.len() {
            1 => "sha256",
            2 => "size",
            3 => "part index",
            _ => "path",
        };
        return Err(CaptionError::MissingField { field });
    }

    let sha256 = fields[fields.len() - 1];
    let size = fields[fields.len() - 2];
    let part_index = fields[fields.len() - 3];
    let path = fields[1..fields.len() - 3].join(&CAPTION_SEPARATOR.to_string());

    if path.is_empty() {
        return Err(CaptionError::EmptyPath);
    }
    if !is_hex_digest(sha256) {
        return Err(CaptionError::BadDigest(sha256.to_owned()));
    }
    Ok(Caption {
        part_index: parse_count("part index", part_index)?,
        size: parse_count("size", size)?,
        path,
        sha256: sha256.to_owned(),
    })
}

/// One message from a channel listing, before its caption is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMessage {
    /// Telegram message id, the join key with the index.
    pub message_id: i64,
    /// The message caption, which may belong to another app.
    pub caption: String,
}

/// A listing turned into a channel view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    /// Parts recognised as ours.
    pub view: ChannelView,
    /// Message ids whose caption is not a `TGCLD1` caption.
    pub ignored: Vec<i64>,
}

/// Turns a channel listing into a [`ChannelView`].
///
/// Captions that are not ours are skipped and reported in [`Scan::ignored`]; a
/// `TGCLD1` caption that is malformed is an error, because silently dropping it
/// would hide a part the index still points at.
///
/// # Errors
///
/// Returns the first [`CaptionError`] for a malformed `TGCLD1` caption.
pub fn scan_messages(messages: &[RawMessage]) -> Result<Scan, CaptionError> {
    let mut parts = Vec::new();
    let mut ignored = Vec::new();
    for message in messages {
        match parse_caption(&message.caption) {
            Ok(caption) => parts.push(caption.to_channel_part(message.message_id)),
            Err(CaptionError::NotOurs) => ignored.push(message.message_id),
            Err(error) => return Err(error),
        }
    }
    Ok(Scan {
        view: ChannelView { parts },
        ignored,
    })
}

/// An in-memory view of the index, in any order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// File rows.
    pub files: Vec<FileRow>,
    /// Part rows.
    pub parts: Vec<PartRow>,
}

impl Snapshot {
    /// An empty snapshot.
    pub const fn new() -> Self {
        Self {
            files: Vec::new(),
            parts: Vec::new(),
        }
    }

    /// Groups part rows by owning file id.
    fn parts_by_file(&self) -> BTreeMap<i64, Vec<&PartRow>> {
        let mut map: BTreeMap<i64, Vec<&PartRow>> = BTreeMap::new();
        for part in &self.parts {
            map.entry(part.file_id).or_default().push(part);
        }
        for rows in map.values_mut() {
            rows.sort_by_key(|part| part.part_index);
        }
        map
    }
}

/// Why a channel part disagrees with its index row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MismatchReason {
    /// The sizes differ.
    Size {
        /// Size recorded in the index.
        index: i64,
        /// Size seen in the channel.
        channel: i64,
    },
    /// The digests differ.
    Digest {
        /// Digest recorded in the index.
        index: String,
        /// Digest seen in the channel.
        channel: String,
    },
    /// Both the size and the digest differ.
    SizeAndDigest {
        /// Size recorded in the index.
        index_size: i64,
        /// Size seen in the channel.
        channel_size: i64,
    },
}

/// One decision about one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// The index and the channel agree.
    Confirmed {
        /// File id.
        file_id: i64,
        /// Part index.
        part_index: i64,
        /// Telegram message id.
        message_id: i64,
    },
    /// The index part has no message id yet: the upload never completed.
    Unconfirmed {
        /// File id.
        file_id: i64,
        /// Part index.
        part_index: i64,
    },
    /// The index points at a message that is absent from the scan.
    Missing {
        /// File id.
        file_id: i64,
        /// Part index.
        part_index: i64,
        /// Message id the index recorded.
        message_id: i64,
    },
    /// The channel part's size or digest differs from the index.
    Mismatch {
        /// File id.
        file_id: i64,
        /// Part index.
        part_index: i64,
        /// Telegram message id.
        message_id: i64,
        /// What differs.
        reason: MismatchReason,
    },
    /// A channel part no index row references.
    Orphan {
        /// Telegram message id.
        message_id: i64,
        /// Plaintext path from the caption.
        path: String,
        /// Part index.
        part_index: i64,
    },
    /// The file's declared part count disagrees with the rows present.
    Inconsistent {
        /// File id.
        file_id: i64,
        /// Declared part count.
        declared: i64,
        /// Rows present.
        actual: i64,
    },
    /// A file with no part rows at all.
    Empty {
        /// File id.
        file_id: i64,
    },
    /// Stored part sizes do not add up to the file size.
    SizeMismatch {
        /// File id.
        file_id: i64,
        /// Declared file size.
        file_size: i64,
        /// Sum of the stored part sizes.
        parts_size: i64,
    },
    /// The declared part count disagrees with the plan for the file size.
    WrongPartCount {
        /// File id.
        file_id: i64,
        /// Declared part count.
        declared: i64,
        /// Parts the planner produces for this size.
        planned: u32,
    },
    /// A negative size or count.
    Negative {
        /// File id.
        file_id: i64,
        /// Field name, for example `size`.
        field: &'static str,
        /// The offending value.
        value: i64,
    },
    /// A digest that is not 64 hex characters.
    BadDigest {
        /// File id.
        file_id: i64,
        /// The offending value.
        value: String,
    },
}

impl Action {
    /// The file id this action concerns, when it concerns one.
    pub const fn file_id(&self) -> Option<i64> {
        match self {
            Self::Confirmed { file_id, .. }
            | Self::Unconfirmed { file_id, .. }
            | Self::Missing { file_id, .. }
            | Self::Mismatch { file_id, .. }
            | Self::Inconsistent { file_id, .. }
            | Self::Empty { file_id }
            | Self::SizeMismatch { file_id, .. }
            | Self::WrongPartCount { file_id, .. }
            | Self::Negative { file_id, .. }
            | Self::BadDigest { file_id, .. } => Some(*file_id),
            Self::Orphan { .. } => None,
        }
    }

    /// Whether this action is a problem rather than an agreement.
    pub const fn is_problem(&self) -> bool {
        !matches!(self, Self::Confirmed { .. })
    }
}

/// The outcome of a reconciliation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// Decisions, in a deterministic order.
    pub actions: Vec<Action>,
}

impl Report {
    /// An empty report.
    pub const fn new() -> Self {
        Self {
            actions: Vec::new(),
        }
    }

    /// Number of parts the index and the channel agree on.
    pub fn confirmed(&self) -> usize {
        self.actions
            .iter()
            .filter(|action| matches!(action, Action::Confirmed { .. }))
            .count()
    }

    /// Every action that is not an agreement.
    pub fn problems(&self) -> Vec<&Action> {
        self.actions
            .iter()
            .filter(|action| action.is_problem())
            .collect()
    }

    /// Whether the index and the channel agree everywhere.
    pub fn is_clean(&self) -> bool {
        self.actions.iter().all(|action| !action.is_problem())
    }

    /// The parts that still have to be uploaded, in report order.
    ///
    /// An [`Action::Unconfirmed`] part is one the index knows but no confirmed
    /// message backs; an [`Action::Missing`] part under a complete scan is one
    /// whose message id was just cleared. Both need an upload.
    pub fn pending_uploads(&self) -> Vec<(i64, i64)> {
        self.actions
            .iter()
            .filter_map(|action| match action {
                Action::Unconfirmed {
                    file_id,
                    part_index,
                }
                | Action::Missing {
                    file_id,
                    part_index,
                    ..
                } => Some((*file_id, *part_index)),
                _ => None,
            })
            .collect()
    }
}

/// A structural problem in a channel scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanIssue {
    /// Two messages claim the same part index.
    DuplicatePart {
        /// Plaintext path.
        path: String,
        /// Part index both messages claim.
        part_index: i64,
        /// The later message id.
        message_id: i64,
    },
    /// A part index is absent between zero and the highest one seen.
    MissingPart {
        /// Plaintext path.
        path: String,
        /// The absent part index.
        part_index: i64,
    },
    /// A file's parts do not start at index zero.
    NotZeroBased {
        /// Plaintext path.
        path: String,
        /// Lowest part index seen.
        first: i64,
    },
}

/// Checks that every path in a scan is a complete, gap-free, zero-based run.
///
/// This is the scan-side companion to [`reconcile`]: it needs no index rows, so
/// it can validate a fresh channel listing before anything is written.
pub fn scan_issues(view: &ChannelView) -> Vec<ScanIssue> {
    let mut by_path: BTreeMap<&str, BTreeMap<i64, i64>> = BTreeMap::new();
    for part in &view.parts {
        by_path
            .entry(part.path.as_str())
            .or_default()
            .insert(part.part_index, part.message_id);
    }

    let mut issues = Vec::new();
    for (path, indices) in &by_path {
        let path = (*path).to_owned();
        let mut seen: Vec<i64> = indices.keys().copied().collect();
        seen.sort_unstable();
        if seen.first().is_some_and(|first| *first != 0) {
            issues.push(ScanIssue::NotZeroBased {
                path: path.clone(),
                first: seen[0],
            });
        }
        let highest = seen.last().copied().unwrap_or(0);
        for index in 0..=highest {
            if !indices.contains_key(&index) {
                issues.push(ScanIssue::MissingPart {
                    path: path.clone(),
                    part_index: index,
                });
            }
        }
    }

    let mut counts: BTreeMap<(&str, i64), i64> = BTreeMap::new();
    for part in &view.parts {
        *counts
            .entry((part.path.as_str(), part.part_index))
            .or_default() += 1;
    }
    for (part, &count) in &counts {
        if count > 1 {
            issues.push(ScanIssue::DuplicatePart {
                path: part.0.to_owned(),
                part_index: part.1,
                message_id: by_path[part.0][&part.1],
            });
        }
    }

    issues
}

fn is_hex_digest(value: &str) -> bool {
    value.len() == SHA256_HEX_LEN && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Reconciles an index snapshot against a channel scan.
///
/// The returned [`Report`] is deterministic: files are visited in id order, a
/// file's parts in index order, and orphan channel parts in message-id order.
pub fn reconcile(snapshot: &Snapshot, channel: &ChannelView) -> Report {
    let parts_by_file = snapshot.parts_by_file();
    let mut channel_by_message: BTreeMap<i64, &ChannelPart> = BTreeMap::new();
    for part in &channel.parts {
        channel_by_message.insert(part.message_id, part);
    }

    let mut actions: Vec<Action> = Vec::new();
    let mut files: Vec<&FileRow> = snapshot.files.iter().collect();
    files.sort_by_key(|file| file.id);

    for file in files {
        let rows = parts_by_file.get(&file.id);
        let actual: i64 = rows.map_or(0, |rows| rows.len() as i64);

        if file.size < 0 {
            actions.push(Action::Negative {
                file_id: file.id,
                field: "size",
                value: file.size,
            });
        }
        if file.part_count < 0 {
            actions.push(Action::Negative {
                file_id: file.id,
                field: "part_count",
                value: file.part_count,
            });
        }
        if !is_hex_digest(&file.sha256) {
            actions.push(Action::BadDigest {
                file_id: file.id,
                value: file.sha256.clone(),
            });
        }
        if file.part_count != actual {
            actions.push(Action::Inconsistent {
                file_id: file.id,
                declared: file.part_count,
                actual,
            });
        }
        if rows.is_none_or(|rows| rows.is_empty()) {
            actions.push(Action::Empty { file_id: file.id });
        }
        if let Ok(planned) = plan_parts(file.size.max(0) as u64) {
            if planned.len() as i64 != file.part_count {
                actions.push(Action::WrongPartCount {
                    file_id: file.id,
                    declared: file.part_count,
                    planned: planned.len() as u32,
                });
            }
        }

        let mut parts_size: i64 = 0;
        if let Some(rows) = rows {
            for row in rows {
                if row.size < 0 {
                    actions.push(Action::Negative {
                        file_id: file.id,
                        field: "part size",
                        value: row.size,
                    });
                    continue;
                }
                parts_size = parts_size.saturating_add(row.size);
                match row.message_id {
                    None => actions.push(Action::Unconfirmed {
                        file_id: file.id,
                        part_index: row.part_index,
                    }),
                    Some(message_id) => match channel_by_message.get(&message_id) {
                        None => actions.push(Action::Missing {
                            file_id: file.id,
                            part_index: row.part_index,
                            message_id,
                        }),
                        Some(seen) => {
                            let size_differs = seen.size != row.size;
                            let digest_differs = !seen.sha256.eq_ignore_ascii_case(&row.sha256);
                            let reason = match (size_differs, digest_differs) {
                                (true, true) => Some(MismatchReason::SizeAndDigest {
                                    index_size: row.size,
                                    channel_size: seen.size,
                                }),
                                (true, false) => Some(MismatchReason::Size {
                                    index: row.size,
                                    channel: seen.size,
                                }),
                                (false, true) => Some(MismatchReason::Digest {
                                    index: row.sha256.clone(),
                                    channel: seen.sha256.clone(),
                                }),
                                (false, false) => None,
                            };
                            match reason {
                                None => actions.push(Action::Confirmed {
                                    file_id: file.id,
                                    part_index: row.part_index,
                                    message_id,
                                }),
                                Some(reason) => actions.push(Action::Mismatch {
                                    file_id: file.id,
                                    part_index: row.part_index,
                                    message_id,
                                    reason,
                                }),
                            }
                        }
                    },
                }
            }
        }
        if parts_size != file.size {
            actions.push(Action::SizeMismatch {
                file_id: file.id,
                file_size: file.size,
                parts_size,
            });
        }
    }

    let referenced: std::collections::BTreeSet<i64> = snapshot
        .parts
        .iter()
        .filter_map(|part| part.message_id)
        .collect();
    for part in &channel.parts {
        if !referenced.contains(&part.message_id) {
            actions.push(Action::Orphan {
                message_id: part.message_id,
                path: part.path.clone(),
                part_index: part.part_index,
            });
        }
    }

    Report { actions }
}

/// How much of the channel a scan covered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanScope {
    /// The whole channel history was listed, so a message the index points at
    /// and the scan did not see is really gone.
    Complete,
    /// Only a window was listed, so absence is not evidence and no message id
    /// may be cleared.
    Partial,
}

/// What [`repair`] changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RepairSummary {
    /// Parts whose stored message id was cleared.
    pub cleared: u32,
    /// Files marked [`SyncState::Error`].
    pub marked_error: u32,
    /// `Missing` parts left alone because the scan was partial.
    pub deferred: u32,
}

/// Applies the store-side repairs a report justifies.
///
/// Exactly two writes are ever made, and nothing is deleted:
///
/// - an [`Action::Missing`] part has its message id cleared so the upload is
///   planned again — only under [`ScanScope::Complete`], because a partial
///   listing cannot prove a message is gone;
/// - a file with a [`Action::Mismatch`], [`Action::Inconsistent`],
///   [`Action::Empty`], [`Action::SizeMismatch`], [`Action::WrongPartCount`],
///   [`Action::Negative`] or [`Action::BadDigest`] is marked
///   [`SyncState::Error`] so the UI stops presenting it as synced.
///
/// [`Action::Confirmed`], [`Action::Unconfirmed`] and [`Action::Orphan`] cause
/// no write: the first is agreement, the second is still uploading, and an
/// orphan is a channel-side row the index does not know about.
///
/// # Errors
///
/// Returns [`StoreError`] when a write fails.
pub fn repair(
    store: &Store,
    report: &Report,
    scope: ScanScope,
) -> Result<RepairSummary, StoreError> {
    let mut summary = RepairSummary::default();
    let mut marked: BTreeSet<i64> = BTreeSet::new();

    for action in &report.actions {
        match action {
            Action::Missing {
                file_id,
                part_index,
                ..
            } => {
                if scope == ScanScope::Complete {
                    store.clear_part_message(*file_id, *part_index)?;
                    summary.cleared += 1;
                } else {
                    summary.deferred += 1;
                }
            }
            Action::Mismatch { file_id, .. }
            | Action::Inconsistent { file_id, .. }
            | Action::Empty { file_id }
            | Action::SizeMismatch { file_id, .. }
            | Action::WrongPartCount { file_id, .. }
            | Action::Negative { file_id, .. }
            | Action::BadDigest { file_id, .. } => {
                marked.insert(*file_id);
            }
            Action::Confirmed { .. } | Action::Unconfirmed { .. } | Action::Orphan { .. } => {}
        }
    }

    for file_id in marked {
        store.set_sync_state(file_id, SyncState::Error)?;
        summary.marked_error += 1;
    }

    Ok(summary)
}

/// Read access to the index, so the reconciler can run against a live store
/// without owning a connection.
pub trait IndexSource {
    /// Builds a snapshot of the index.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the underlying store cannot be read.
    fn snapshot(&self) -> Result<Snapshot, StoreError>;
}

/// Adapts a [`Store`] to [`IndexSource`].
pub struct StoreSource<'a>(pub &'a Store);

impl IndexSource for StoreSource<'_> {
    fn snapshot(&self) -> Result<Snapshot, StoreError> {
        let files = self.0.list_files(i64::MAX, 0)?;
        let mut parts = Vec::new();
        for file in &files {
            parts.extend(self.0.parts_of(file.id)?);
        }
        Ok(Snapshot { files, parts })
    }
}

/// Facade over an [`IndexSource`]: snapshot, then reconcile.
#[derive(Debug, Clone, Copy)]
pub struct Index<S> {
    source: S,
}

impl<S: IndexSource> Index<S> {
    /// Wraps a source.
    pub const fn new(source: S) -> Self {
        Self { source }
    }

    /// Reads the current snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the source cannot be read.
    pub fn snapshot(&self) -> Result<Snapshot, StoreError> {
        self.source.snapshot()
    }

    /// Reconciles the current snapshot against a channel scan.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the source cannot be read.
    pub fn reconcile(&self, channel: &ChannelView) -> Result<Report, StoreError> {
        Ok(reconcile(&self.source.snapshot()?, channel))
    }

    /// Checks the index against an empty channel, which surfaces every row that
    /// has no confirmed Telegram message behind it.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the source cannot be read.
    pub fn verify(&self) -> Result<Report, StoreError> {
        self.reconcile(&ChannelView::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tg_store::{NewFile, SyncState};

    fn file(id: i64, size: i64, part_count: i64) -> FileRow {
        FileRow {
            id,
            name_blob: vec![0u8; 32],
            path_blob: vec![0u8; 32],
            size,
            mtime: 1_700_000_000,
            sha256: "a".repeat(SHA256_HEX_LEN),
            part_count,
            wrapped_key: vec![0u8; 48],
            sync_state: SyncState::Synced,
            created_at: 1_700_000_000,
            updated_at: 1_700_000_000,
        }
    }

    fn part(file_id: i64, part_index: i64, size: i64, message_id: Option<i64>) -> PartRow {
        PartRow {
            file_id,
            part_index,
            size,
            sha256: "b".repeat(SHA256_HEX_LEN),
            message_id,
        }
    }

    fn seen(message_id: i64, path: &str, part_index: i64, size: i64) -> ChannelPart {
        ChannelPart {
            message_id,
            path: path.to_owned(),
            part_index,
            size,
            sha256: "b".repeat(SHA256_HEX_LEN),
        }
    }

    fn empty_view() -> ChannelView {
        ChannelView::new()
    }

    #[test]
    fn empty_snapshot_is_clean() {
        let report = reconcile(&Snapshot::new(), &empty_view());
        assert!(report.is_clean());
        assert_eq!(report.confirmed(), 0);
        assert!(report.problems().is_empty());
    }

    #[test]
    fn confirmed_part_is_not_a_problem() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 1_000)],
        };
        let report = reconcile(&snapshot, &channel);
        assert!(report.is_clean());
        assert_eq!(report.confirmed(), 1);
        assert_eq!(
            report.actions,
            vec![Action::Confirmed {
                file_id: 1,
                part_index: 0,
                message_id: 7
            }]
        );
    }

    #[test]
    fn unconfirmed_part_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, None)],
        };
        let report = reconcile(&snapshot, &empty_view());
        assert!(!report.is_clean());
        assert_eq!(
            report.problems(),
            vec![&Action::Unconfirmed {
                file_id: 1,
                part_index: 0
            }]
        );
    }

    #[test]
    fn missing_message_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(9))],
        };
        let report = reconcile(&snapshot, &empty_view());
        assert_eq!(
            report.problems(),
            vec![&Action::Missing {
                file_id: 1,
                part_index: 0,
                message_id: 9
            }]
        );
    }

    #[test]
    fn pending_uploads_lists_unconfirmed_and_missing() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1), file(2, 2_000, 1)],
            parts: vec![
                part(1, 0, 1_000, None),
                part(2, 0, 2_000, Some(9)),
                part(2, 1, 500, Some(10)),
            ],
        };
        let report = reconcile(&snapshot, &empty_view());
        assert_eq!(report.pending_uploads(), vec![(1, 0), (2, 0), (2, 1)]);
    }

    #[test]
    fn pending_uploads_is_empty_when_confirmed() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 1_000)],
        };
        assert!(reconcile(&snapshot, &channel).pending_uploads().is_empty());
    }

    #[test]
    fn size_mismatch_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 900)],
        };
        let report = reconcile(&snapshot, &channel);
        assert_eq!(
            report.problems(),
            vec![&Action::Mismatch {
                file_id: 1,
                part_index: 0,
                message_id: 7,
                reason: MismatchReason::Size {
                    index: 1_000,
                    channel: 900
                }
            }]
        );
    }

    #[test]
    fn digest_mismatch_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![ChannelPart {
                sha256: "c".repeat(SHA256_HEX_LEN),
                ..seen(7, "a/b.bin", 0, 1_000)
            }],
        };
        let report = reconcile(&snapshot, &channel);
        assert!(matches!(
            report.problems()[0],
            Action::Mismatch {
                reason: MismatchReason::Digest { .. },
                ..
            }
        ));
    }

    #[test]
    fn size_and_digest_mismatch_is_reported_together() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![ChannelPart {
                size: 900,
                sha256: "c".repeat(SHA256_HEX_LEN),
                ..seen(7, "a/b.bin", 0, 1_000)
            }],
        };
        let report = reconcile(&snapshot, &channel);
        assert!(matches!(
            report.problems()[0],
            Action::Mismatch {
                reason: MismatchReason::SizeAndDigest { .. },
                ..
            }
        ));
    }

    #[test]
    fn orphan_channel_part_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 1_000), seen(8, "a/other.bin", 0, 10)],
        };
        let report = reconcile(&snapshot, &channel);
        assert_eq!(report.confirmed(), 1);
        assert_eq!(
            report.problems(),
            vec![&Action::Orphan {
                message_id: 8,
                path: "a/other.bin".to_owned(),
                part_index: 0
            }]
        );
    }

    #[test]
    fn declared_count_disagreeing_with_rows_is_inconsistent() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 2)],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 1_000)],
        };
        let report = reconcile(&snapshot, &channel);
        assert!(report.problems().iter().any(|action| matches!(
            action,
            Action::Inconsistent {
                declared: 2,
                actual: 1,
                ..
            }
        )));
    }

    #[test]
    fn file_without_parts_is_empty() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 0)],
            parts: vec![],
        };
        let report = reconcile(&snapshot, &empty_view());
        assert!(report
            .problems()
            .iter()
            .any(|action| matches!(action, Action::Empty { file_id: 1 })));
    }

    #[test]
    fn wrong_part_count_for_size_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 3)],
            parts: vec![
                part(1, 0, 400, Some(1)),
                part(1, 1, 400, Some(2)),
                part(1, 2, 200, Some(3)),
            ],
        };
        let channel = ChannelView {
            parts: vec![
                seen(1, "a/b.bin", 0, 400),
                seen(2, "a/b.bin", 1, 400),
                seen(3, "a/b.bin", 2, 200),
            ],
        };
        let report = reconcile(&snapshot, &channel);
        assert!(report.problems().iter().any(|action| matches!(
            action,
            Action::WrongPartCount {
                file_id: 1,
                declared: 3,
                planned: 1
            }
        )));
    }

    #[test]
    fn part_sizes_not_adding_up_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, 1_000, 1)],
            parts: vec![part(1, 0, 900, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 900)],
        };
        let report = reconcile(&snapshot, &channel);
        assert!(report.problems().iter().any(|action| matches!(
            action,
            Action::SizeMismatch {
                file_size: 1_000,
                parts_size: 900,
                ..
            }
        )));
    }

    #[test]
    fn negative_size_is_reported() {
        let snapshot = Snapshot {
            files: vec![file(1, -1, 1)],
            parts: vec![part(1, 0, -1, None)],
        };
        let report = reconcile(&snapshot, &empty_view());
        assert_eq!(
            report
                .problems()
                .iter()
                .filter(|action| matches!(action, Action::Negative { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn bad_digest_is_reported() {
        let mut broken = file(1, 1_000, 1);
        broken.sha256 = "not-a-digest".to_owned();
        let snapshot = Snapshot {
            files: vec![broken],
            parts: vec![part(1, 0, 1_000, Some(7))],
        };
        let channel = ChannelView {
            parts: vec![seen(7, "a/b.bin", 0, 1_000)],
        };
        let report = reconcile(&snapshot, &channel);
        assert_eq!(
            report.problems(),
            vec![&Action::BadDigest {
                file_id: 1,
                value: "not-a-digest".to_owned()
            }]
        );
    }

    #[test]
    fn actions_are_deterministic_across_input_order() {
        let snapshot = Snapshot {
            files: vec![file(2, 10, 1), file(1, 20, 1)],
            parts: vec![part(2, 0, 10, Some(20)), part(1, 0, 20, Some(10))],
        };
        let mut channel = ChannelView {
            parts: vec![seen(10, "b", 0, 20), seen(20, "a", 0, 10)],
        };
        let first = reconcile(&snapshot, &channel);
        channel.parts.reverse();
        let second = reconcile(&snapshot, &channel);
        assert_eq!(first, second);
        assert_eq!(first.actions[0].file_id(), Some(1));
    }

    #[test]
    fn scan_issues_detect_gaps_and_duplicates() {
        let view = ChannelView {
            parts: vec![
                seen(1, "a", 0, 10),
                seen(2, "a", 2, 10),
                seen(3, "b", 1, 10),
                seen(4, "b", 1, 10),
            ],
        };
        let issues = scan_issues(&view);
        assert!(issues.iter().any(|issue| matches!(
            issue,
            ScanIssue::MissingPart { path, part_index: 1 } if path == "a"
        )));
        assert!(issues.iter().any(|issue| matches!(
            issue,
            ScanIssue::NotZeroBased { path, first: 1 } if path == "b"
        )));
        assert!(issues.iter().any(|issue| matches!(
            issue,
            ScanIssue::DuplicatePart { path, part_index: 1, message_id: 4 } if path == "b"
        )));
    }

    #[test]
    fn scan_issues_accepts_a_complete_run() {
        let view = ChannelView {
            parts: vec![seen(1, "a", 0, 10), seen(2, "a", 1, 10)],
        };
        assert!(scan_issues(&view).is_empty());
    }

    #[test]
    fn store_source_reads_a_live_index() {
        let store = Store::open_in_memory().unwrap();
        store
            .insert_file(&NewFile {
                name_blob: vec![1],
                path_blob: vec![2],
                size: 10,
                mtime: 5,
                sha256: "a".repeat(SHA256_HEX_LEN),
                part_count: 1,
                wrapped_key: vec![3],
            })
            .unwrap();
        let id = store.list_files(1, 0).unwrap()[0].id;
        store.replace_parts(&[part(id, 0, 10, Some(7))]).unwrap();

        let index = Index::new(StoreSource(&store));
        let snapshot = index.snapshot().unwrap();
        assert_eq!(snapshot.files.len(), 1);
        assert_eq!(snapshot.parts.len(), 1);

        let report = index
            .reconcile(&ChannelView {
                parts: vec![seen(7, "a", 0, 10)],
            })
            .unwrap();
        assert!(report.is_clean());
    }

    #[test]
    fn verify_flags_every_unconfirmed_row() {
        let store = Store::open_in_memory().unwrap();
        store
            .insert_file(&NewFile {
                name_blob: vec![1],
                path_blob: vec![2],
                size: 10,
                mtime: 5,
                sha256: "a".repeat(SHA256_HEX_LEN),
                part_count: 1,
                wrapped_key: vec![3],
            })
            .unwrap();
        let id = store.list_files(1, 0).unwrap()[0].id;
        store.replace_parts(&[part(id, 0, 10, None)]).unwrap();

        let index = Index::new(StoreSource(&store));
        let report = index.verify().unwrap();
        assert_eq!(report.confirmed(), 0);
        assert_eq!(report.problems().len(), 1);
    }

    fn digest(byte: u8) -> String {
        (0..SHA256_HEX_LEN / 2)
            .map(|_| format!("{byte:02x}"))
            .collect()
    }

    fn message(message_id: i64, caption: &str) -> RawMessage {
        RawMessage {
            message_id,
            caption: caption.to_owned(),
        }
    }

    #[test]
    fn a_caption_round_trips() {
        let caption = format_caption("folder/video.mp4", 3, 1_900_000_000, &digest(0xab)).unwrap();
        assert_eq!(
            caption,
            format!("TGCLD1|folder/video.mp4|3|1900000000|{}", digest(0xab))
        );
        let parsed = parse_caption(&caption).unwrap();
        assert_eq!(parsed.path, "folder/video.mp4");
        assert_eq!(parsed.part_index, 3);
        assert_eq!(parsed.size, 1_900_000_000);
        assert_eq!(parsed.sha256, digest(0xab));
    }

    #[test]
    fn a_path_may_contain_the_separator_and_spaces() {
        let path = "weird | name/with spaces.bin";
        let caption = format_caption(path, 0, 10, &digest(1)).unwrap();
        let parsed = parse_caption(&caption).unwrap();
        assert_eq!(parsed.path, path);
    }

    #[test]
    fn a_caption_of_another_app_is_not_ours() {
        assert_eq!(parse_caption("hello world"), Err(CaptionError::NotOurs));
        assert_eq!(parse_caption(""), Err(CaptionError::NotOurs));
        assert_eq!(
            parse_caption(&format!("TGCLD2|a|0|1|{}", digest(2))),
            Err(CaptionError::NotOurs)
        );
    }

    #[test]
    fn a_caption_with_too_few_fields_is_rejected() {
        assert!(matches!(
            parse_caption("TGCLD1|a|0|1"),
            Err(CaptionError::MissingField { field: "sha256" })
        ));
        assert!(matches!(
            parse_caption("TGCLD1|a|0"),
            Err(CaptionError::MissingField { field: "size" })
        ));
    }

    #[test]
    fn an_empty_path_is_rejected() {
        assert!(matches!(
            parse_caption(&format!("TGCLD1||0|1|{}", digest(3))),
            Err(CaptionError::EmptyPath)
        ));
        assert_eq!(
            format_caption("", 0, 1, &digest(3)),
            Err(CaptionError::EmptyPath)
        );
    }

    #[test]
    fn negative_counts_are_rejected() {
        assert!(matches!(
            parse_caption(&format!("TGCLD1|a|-1|1|{}", digest(4))),
            Err(CaptionError::Negative {
                field: "part index",
                ..
            })
        ));
        assert!(matches!(
            parse_caption(&format!("TGCLD1|a|0|-1|{}", digest(4))),
            Err(CaptionError::Negative { field: "size", .. })
        ));
        assert_eq!(
            format_caption("a", -1, 1, &digest(4)),
            Err(CaptionError::Negative {
                field: "part index",
                value: "-1".to_owned()
            })
        );
        assert_eq!(
            format_caption("a", 0, -1, &digest(4)),
            Err(CaptionError::Negative {
                field: "size",
                value: "-1".to_owned()
            })
        );
    }

    #[test]
    fn a_non_numeric_count_is_rejected() {
        assert!(matches!(
            parse_caption(&format!("TGCLD1|a|x|1|{}", digest(5))),
            Err(CaptionError::NotANumber {
                field: "part index",
                ..
            })
        ));
        assert!(matches!(
            parse_caption(&format!("TGCLD1|a|0|y|{}", digest(5))),
            Err(CaptionError::NotANumber { field: "size", .. })
        ));
    }

    #[test]
    fn a_digest_of_the_wrong_shape_is_rejected() {
        assert!(matches!(
            parse_caption("TGCLD1|a|0|1|zz"),
            Err(CaptionError::BadDigest(_))
        ));
        assert_eq!(
            format_caption("a", 0, 1, "short"),
            Err(CaptionError::BadDigest("short".to_owned()))
        );
    }

    #[test]
    fn scan_messages_splits_ours_from_the_rest() {
        let messages = vec![
            message(11, "a normal channel message"),
            message(12, &format_caption("a.bin", 0, 5, &digest(6)).unwrap()),
            message(13, ""),
            message(14, &format_caption("a.bin", 1, 5, &digest(7)).unwrap()),
        ];
        let scan = scan_messages(&messages).unwrap();
        assert_eq!(scan.ignored, vec![11, 13]);
        assert_eq!(scan.view.len(), 2);
        assert_eq!(scan.view.parts[0].message_id, 12);
        assert_eq!(scan.view.parts[0].path, "a.bin");
        assert_eq!(scan.view.parts[1].message_id, 14);
    }

    #[test]
    fn a_malformed_caption_is_an_error_not_a_skip() {
        let messages = vec![message(21, "not ours"), message(22, "TGCLD1|a|0|1|bad")];
        assert!(matches!(
            scan_messages(&messages),
            Err(CaptionError::BadDigest(_))
        ));
    }

    #[test]
    fn an_empty_listing_is_an_empty_view() {
        let scan = scan_messages(&[]).unwrap();
        assert!(scan.view.is_empty());
        assert!(scan.ignored.is_empty());
    }

    #[test]
    fn a_caption_becomes_a_channel_part() {
        let caption = Caption {
            path: "a.bin".to_owned(),
            part_index: 2,
            size: 9,
            sha256: digest(8),
        };
        let part = caption.to_channel_part(77);
        assert_eq!(part.message_id, 77);
        assert_eq!(part.path, "a.bin");
        assert_eq!(part.part_index, 2);
        assert_eq!(part.size, 9);
        assert_eq!(part.sha256, digest(8));
    }

    #[test]
    fn scan_issues_still_apply_to_a_parsed_view() {
        let messages = vec![
            message(31, &format_caption("a.bin", 1, 5, &digest(9)).unwrap()),
            message(32, &format_caption("a.bin", 2, 5, &digest(9)).unwrap()),
        ];
        let scan = scan_messages(&messages).unwrap();
        let issues = scan_issues(&scan.view);
        // Parts 1 and 2 of one path: the run does not start at zero and index 0
        // is absent.
        assert_eq!(issues.len(), 2);
        assert!(matches!(
            &issues[0],
            ScanIssue::NotZeroBased { path, first: 1 } if path == "a.bin"
        ));
        assert!(matches!(
            &issues[1],
            ScanIssue::MissingPart { path, part_index: 0 } if path == "a.bin"
        ));
    }

    fn one_part_store(size: i64, message_id: Option<i64>) -> (Store, i64) {
        let store = Store::open_in_memory().unwrap();
        let id = store
            .insert_file(&NewFile {
                name_blob: vec![1],
                path_blob: vec![2],
                size,
                mtime: 5,
                sha256: "a".repeat(SHA256_HEX_LEN),
                part_count: 1,
                wrapped_key: vec![3],
            })
            .unwrap();
        store
            .replace_parts(&[part(id, 0, size, message_id)])
            .unwrap();
        (store, id)
    }

    fn message_id_of(store: &Store, file_id: i64) -> Option<i64> {
        store.parts_of(file_id).unwrap()[0].message_id
    }

    #[test]
    fn a_complete_scan_clears_a_missing_message() {
        let (store, id) = one_part_store(10, Some(9));
        let index = Index::new(StoreSource(&store));
        let report = index.verify().unwrap();
        assert_eq!(report.problems().len(), 1);

        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary.cleared, 1);
        assert_eq!(summary.deferred, 0);
        assert_eq!(summary.marked_error, 0);
        assert_eq!(message_id_of(&store, id), None);
        // Clearing the message id does not by itself mark the file.
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Pending
        );
    }

    #[test]
    fn a_partial_scan_defers_a_missing_message() {
        let (store, id) = one_part_store(10, Some(9));
        let index = Index::new(StoreSource(&store));
        let report = index.verify().unwrap();

        let summary = repair(&store, &report, ScanScope::Partial).unwrap();
        assert_eq!(summary.cleared, 0);
        assert_eq!(summary.deferred, 1);
        assert_eq!(summary.marked_error, 0);
        assert_eq!(message_id_of(&store, id), Some(9));
    }

    #[test]
    fn a_mismatch_marks_the_file_as_error() {
        let (store, id) = one_part_store(10, Some(7));
        let channel = ChannelView {
            parts: vec![seen(7, "a.bin", 0, 11)],
        };
        let index = Index::new(StoreSource(&store));
        let report = index.reconcile(&channel).unwrap();
        assert!(!report.is_clean());

        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary.marked_error, 1);
        assert_eq!(summary.cleared, 0);
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Error
        );
    }

    #[test]
    fn a_clean_report_changes_nothing() {
        let (store, id) = one_part_store(10, Some(7));
        let channel = ChannelView {
            parts: vec![seen(7, "a.bin", 0, 10)],
        };
        let index = Index::new(StoreSource(&store));
        let report = index.reconcile(&channel).unwrap();
        assert!(report.is_clean());

        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary, RepairSummary::default());
        assert_eq!(message_id_of(&store, id), Some(7));
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Pending
        );
    }

    #[test]
    fn an_unconfirmed_part_is_left_alone() {
        let (store, id) = one_part_store(10, None);
        let index = Index::new(StoreSource(&store));
        let report = index.verify().unwrap();

        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary, RepairSummary::default());
        assert_eq!(message_id_of(&store, id), None);
    }

    #[test]
    fn an_inconsistent_file_is_marked_as_error() {
        let store = Store::open_in_memory().unwrap();
        let id = store
            .insert_file(&NewFile {
                name_blob: vec![1],
                path_blob: vec![2],
                size: 10,
                mtime: 5,
                sha256: "a".repeat(SHA256_HEX_LEN),
                part_count: 2,
                wrapped_key: vec![3],
            })
            .unwrap();
        store.replace_parts(&[part(id, 0, 10, Some(7))]).unwrap();

        let report = reconcile(
            &Snapshot {
                files: vec![store.get_file(id).unwrap().unwrap()],
                parts: store.parts_of(id).unwrap(),
            },
            &ChannelView::new(),
        );
        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary.marked_error, 1);
        assert_eq!(
            store.get_file(id).unwrap().unwrap().sync_state,
            SyncState::Error
        );
    }

    #[test]
    fn repair_never_deletes_a_row() {
        let (store, id) = one_part_store(10, Some(9));
        let index = Index::new(StoreSource(&store));
        let report = index.verify().unwrap();

        repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(store.count_files().unwrap(), 1);
        assert_eq!(store.parts_of(id).unwrap().len(), 1);
        assert!(store.fsck().unwrap().is_empty());
    }

    #[test]
    fn one_file_is_marked_once_however_many_problems_it_has() {
        let store = Store::open_in_memory().unwrap();
        let id = store
            .insert_file(&NewFile {
                name_blob: vec![1],
                path_blob: vec![2],
                size: 10,
                mtime: 5,
                sha256: "a".repeat(SHA256_HEX_LEN),
                part_count: 1,
                wrapped_key: vec![3],
            })
            .unwrap();
        store.replace_parts(&[part(id, 0, 5, Some(9))]).unwrap();

        let report = Report {
            actions: vec![
                Action::Inconsistent {
                    file_id: id,
                    declared: 2,
                    actual: 1,
                },
                Action::SizeMismatch {
                    file_id: id,
                    file_size: 10,
                    parts_size: 5,
                },
                Action::Missing {
                    file_id: id,
                    part_index: 0,
                    message_id: 9,
                },
            ],
        };
        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary.cleared, 1);
        assert_eq!(summary.marked_error, 1);
        assert_eq!(message_id_of(&store, id), None);
    }

    #[test]
    fn an_orphan_causes_no_write() {
        let report = Report {
            actions: vec![Action::Orphan {
                message_id: 5,
                path: "x.bin".to_owned(),
                part_index: 0,
            }],
        };
        let store = Store::open_in_memory().unwrap();
        let summary = repair(&store, &report, ScanScope::Complete).unwrap();
        assert_eq!(summary, RepairSummary::default());
        assert_eq!(store.count_files().unwrap(), 0);
    }
}
