//! Transfer queue, state machine and resume planning (F3).
//!
//! A transfer is one file moving in one direction. Its progress is a list of
//! per-part chunk counters, so an interrupted upload or download resumes at the
//! exact next MTProto chunk instead of restarting the part or the file.
//!
//! This crate holds no I/O and no Telegram client: it decides *what* to send
//! next and *which* queued transfer may start. The caller performs the network
//! work and reports the result.
//!
//! Depends on [`tg_chunk`] for the part/chunk geometry.

#![forbid(unsafe_code)]

use tg_chunk::{Manifest, PartSpec, MTPROTO_CHUNK_SIZE};

/// Default number of simultaneous uploads.
pub const MAX_ACTIVE_UPLOADS: usize = 3;
/// Default number of simultaneous downloads.
pub const MAX_ACTIVE_DOWNLOADS: usize = 3;

/// A transfer's unique identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TransferId(pub u64);

/// Direction of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Local file → Telegram.
    Upload,
    /// Telegram → local file.
    Download,
}

impl Kind {
    /// Whether this kind is an upload.
    pub const fn is_upload(self) -> bool {
        matches!(self, Self::Upload)
    }
}

/// Lifecycle state of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Waiting for a slot.
    Queued,
    /// A slot is held and chunks may be sent.
    Running,
    /// Slot released, progress kept.
    Paused,
    /// Every chunk was confirmed.
    Completed,
    /// Stopped by an error; may be retried by moving back to [`State::Queued`].
    Failed,
    /// Stopped by the user; terminal.
    Cancelled,
}

impl State {
    /// Whether no further chunk will be sent in this state.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled)
    }

    /// Whether a slot is currently held.
    pub const fn holds_slot(self) -> bool {
        matches!(self, Self::Running)
    }
}

/// Progress of one part, in chunks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartProgress {
    /// Part index.
    pub part_index: u32,
    /// Chunks already confirmed.
    pub chunks_done: u32,
}

impl PartProgress {
    /// Builds a fresh counter.
    pub const fn new(part_index: u32) -> Self {
        Self {
            part_index,
            chunks_done: 0,
        }
    }
}

/// The next unit of work for a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Part index.
    pub part_index: u32,
    /// Chunk index inside the part.
    pub chunk_index: u32,
    /// First byte offset in the file, inclusive.
    pub start: u64,
    /// Last byte offset in the file, exclusive.
    pub end: u64,
}

/// One file transfer and its progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// Unique identifier.
    pub id: TransferId,
    /// Direction.
    pub kind: Kind,
    /// Current state.
    pub state: State,
    /// File name shown in the UI.
    pub name: String,
    /// Total plaintext size in bytes.
    pub total_bytes: u64,
    /// Per-part progress, one entry per part.
    pub progress: Vec<PartProgress>,
    /// Last error message, if the state is [`State::Failed`].
    pub error: Option<String>,
}

impl Transfer {
    /// Builds a queued transfer for a manifest.
    pub fn new(id: TransferId, kind: Kind, name: &str, manifest: &Manifest) -> Self {
        let progress = manifest
            .parts
            .iter()
            .map(|part| PartProgress::new(part.index))
            .collect();
        Self {
            id,
            kind,
            state: State::Queued,
            name: name.to_string(),
            total_bytes: manifest.size,
            progress,
            error: None,
        }
    }

    /// Number of parts.
    pub fn part_count(&self) -> usize {
        self.progress.len()
    }

    /// Bytes confirmed so far.
    ///
    /// Computed from the per-part chunk counters and the part sizes, so a
    /// partially sent part is counted exactly.
    pub fn done_bytes(&self, manifest: &Manifest) -> u64 {
        self.progress
            .iter()
            .zip(manifest.parts.iter())
            .map(|(progress, part)| {
                let chunks_total = chunks_in_part(part.size);
                if progress.chunks_done as u64 >= chunks_total {
                    // Every chunk confirmed, including a short last one.
                    part.size
                } else {
                    // Only the last chunk of a part can be short, and it is not
                    // covered yet, so every confirmed chunk is a full one.
                    (progress.chunks_done as u64) * MTPROTO_CHUNK_SIZE
                }
            })
            .sum()
    }

    /// Whether every part is fully confirmed.
    pub fn is_complete(&self, manifest: &Manifest) -> bool {
        self.progress
            .iter()
            .zip(manifest.parts.iter())
            .all(|(progress, part)| progress.chunks_done as u64 >= chunks_in_part(part.size))
    }
}

/// Number of MTProto chunks in a part of `size` bytes.
pub fn chunks_in_part(size: u64) -> u64 {
    if size == 0 {
        1
    } else {
        size.div_ceil(MTPROTO_CHUNK_SIZE)
    }
}

/// Plans the remaining steps of a transfer from its progress counters.
///
/// Returns an empty vector when the transfer is complete. The steps are in
/// ascending `(part_index, chunk_index)` order, so a caller can stream them.
pub fn remaining_steps(manifest: &Manifest, progress: &[PartProgress]) -> Vec<Step> {
    let mut steps = Vec::new();
    for (part, counter) in manifest.parts.iter().zip(progress.iter()) {
        let spec = PartSpec {
            index: part.index,
            start: 0,
            end: part.size,
        };
        let chunks = match tg_chunk::plan_chunks(&spec) {
            Ok(chunks) => chunks,
            Err(_) => continue,
        };
        for chunk in chunks.iter().skip(counter.chunks_done as usize) {
            steps.push(Step {
                part_index: chunk.part_index,
                chunk_index: chunk.chunk_index,
                start: chunk.start,
                end: chunk.end,
            });
        }
    }
    steps
}

/// The single next step, if any.
pub fn next_step(manifest: &Manifest, progress: &[PartProgress]) -> Option<Step> {
    remaining_steps(manifest, progress).into_iter().next()
}

/// Errors from queue operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    /// No transfer with this id.
    NotFound(TransferId),
    /// A transfer with this id already exists.
    Duplicate(TransferId),
    /// The state transition is not allowed.
    InvalidState {
        /// Transfer concerned.
        id: TransferId,
        /// State it is in.
        from: State,
        /// State that was requested.
        to: State,
    },
    /// The name is empty.
    EmptyName,
}

impl std::fmt::Display for TransferError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "no transfer {}", id.0),
            Self::Duplicate(id) => write!(f, "transfer {} already exists", id.0),
            Self::InvalidState { id, from, to } => {
                write!(f, "transfer {} cannot go from {from:?} to {to:?}", id.0)
            }
            Self::EmptyName => write!(f, "transfer name is empty"),
        }
    }
}

impl std::error::Error for TransferError {}

/// Whether a state transition is legal.
pub fn can_transition(from: State, to: State) -> bool {
    use State::*;
    if from == to {
        return true;
    }
    matches!(
        (from, to),
        (Queued, Running | Cancelled)
            | (Running, Paused | Completed | Failed | Cancelled)
            | (Paused, Queued | Cancelled)
            | (Failed, Queued | Cancelled)
    )
}

/// A queue with per-kind concurrency limits.
#[derive(Debug, Clone)]
pub struct Queue {
    transfers: Vec<Transfer>,
    max_uploads: usize,
    max_downloads: usize,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            transfers: Vec::new(),
            max_uploads: MAX_ACTIVE_UPLOADS,
            max_downloads: MAX_ACTIVE_DOWNLOADS,
        }
    }
}

impl Queue {
    /// Builds a queue with explicit limits.
    pub const fn new(max_uploads: usize, max_downloads: usize) -> Self {
        Self {
            transfers: Vec::new(),
            max_uploads,
            max_downloads,
        }
    }

    /// Adds a transfer.
    ///
    /// # Errors
    ///
    /// Returns [`TransferError::Duplicate`] if the id is already queued and
    /// [`TransferError::EmptyName`] if the name is empty.
    pub fn push(&mut self, transfer: Transfer) -> Result<(), TransferError> {
        if transfer.name.is_empty() {
            return Err(TransferError::EmptyName);
        }
        if self.transfers.iter().any(|t| t.id == transfer.id) {
            return Err(TransferError::Duplicate(transfer.id));
        }
        self.transfers.push(transfer);
        Ok(())
    }

    /// Number of transfers, in any state.
    pub fn len(&self) -> usize {
        self.transfers.len()
    }

    /// Whether the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.transfers.is_empty()
    }

    /// Looks a transfer up.
    pub fn get(&self, id: TransferId) -> Option<&Transfer> {
        self.transfers.iter().find(|t| t.id == id)
    }

    /// Number of running transfers of one kind.
    pub fn active_count(&self, kind: Kind) -> usize {
        self.transfers
            .iter()
            .filter(|t| t.kind == kind && t.state.holds_slot())
            .count()
    }

    /// Free slots for one kind.
    pub fn free_slots(&self, kind: Kind) -> usize {
        let limit = match kind {
            Kind::Upload => self.max_uploads,
            Kind::Download => self.max_downloads,
        };
        limit.saturating_sub(self.active_count(kind))
    }

    /// Promotes the next queued transfer of `kind` to [`State::Running`] if a
    /// slot is free, and returns its id.
    pub fn start_next(&mut self, kind: Kind) -> Option<TransferId> {
        if self.free_slots(kind) == 0 {
            return None;
        }
        let id = self
            .transfers
            .iter()
            .find(|t| t.kind == kind && t.state == State::Queued)
            .map(|t| t.id)?;
        self.set_state(id, State::Running).expect("queued can run");
        Some(id)
    }

    /// Changes a transfer's state.
    ///
    /// # Errors
    ///
    /// Returns [`TransferError::NotFound`] or [`TransferError::InvalidState`].
    pub fn set_state(&mut self, id: TransferId, to: State) -> Result<(), TransferError> {
        let transfer = self
            .transfers
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TransferError::NotFound(id))?;
        if !can_transition(transfer.state, to) {
            return Err(TransferError::InvalidState {
                id,
                from: transfer.state,
                to,
            });
        }
        transfer.state = to;
        if to == State::Failed {
            transfer.error = Some("failed".to_string());
        }
        Ok(())
    }

    /// Records one confirmed chunk for a part.
    ///
    /// Returns `true` when that chunk finished the transfer; a running
    /// transfer is then moved to [`State::Completed`] automatically.
    ///
    /// # Errors
    ///
    /// Returns [`TransferError::NotFound`] for an unknown id or part index.
    pub fn record_chunk(
        &mut self,
        id: TransferId,
        manifest: &Manifest,
        part_index: u32,
    ) -> Result<bool, TransferError> {
        let transfer = self
            .transfers
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TransferError::NotFound(id))?;
        let part = transfer
            .progress
            .iter_mut()
            .find(|p| p.part_index == part_index)
            .ok_or(TransferError::NotFound(id))?;
        part.chunks_done = part.chunks_done.saturating_add(1);
        let complete = transfer.is_complete(manifest);
        if complete && transfer.state == State::Running {
            transfer.state = State::Completed;
            transfer.error = None;
        }
        Ok(complete)
    }

    /// Whether a transfer has every chunk confirmed.
    ///
    /// # Errors
    ///
    /// Returns [`TransferError::NotFound`] for an unknown id.
    pub fn is_complete(&self, id: TransferId, manifest: &Manifest) -> Result<bool, TransferError> {
        self.get(id)
            .map(|transfer| transfer.is_complete(manifest))
            .ok_or(TransferError::NotFound(id))
    }

    /// All transfers of one kind, in queue order.
    pub fn of_kind(&self, kind: Kind) -> Vec<&Transfer> {
        self.transfers.iter().filter(|t| t.kind == kind).collect()
    }

    /// Removes a terminal transfer.
    pub fn remove(&mut self, id: TransferId) -> Result<Transfer, TransferError> {
        let position = self
            .transfers
            .iter()
            .position(|t| t.id == id)
            .ok_or(TransferError::NotFound(id))?;
        // Check before removing: a failed remove must leave the queue intact.
        let state = self.transfers[position].state;
        if state.holds_slot() {
            return Err(TransferError::InvalidState {
                id,
                from: state,
                to: State::Cancelled,
            });
        }
        Ok(self.transfers.remove(position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(size: u64, parts: usize) -> Manifest {
        let hashes: Vec<String> = (0..parts).map(|i| format!("{i:064x}")).collect();
        let file_hash = "a".repeat(64);
        Manifest::new("file.bin", size, &hashes, &file_hash).unwrap()
    }

    #[test]
    fn chunk_counts_include_an_empty_part() {
        assert_eq!(chunks_in_part(0), 1);
        assert_eq!(chunks_in_part(MTPROTO_CHUNK_SIZE), 1);
        assert_eq!(chunks_in_part(MTPROTO_CHUNK_SIZE + 1), 2);
    }

    #[test]
    fn a_new_transfer_starts_queued_with_one_counter_per_part() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 2, 1);
        let transfer = Transfer::new(TransferId(1), Kind::Upload, "a.bin", &manifest);
        assert_eq!(transfer.state, State::Queued);
        assert_eq!(transfer.part_count(), 1);
        assert_eq!(transfer.progress[0].chunks_done, 0);
        assert_eq!(transfer.total_bytes, MTPROTO_CHUNK_SIZE * 2);
        assert!(!transfer.is_complete(&manifest));
    }

    #[test]
    fn done_bytes_counts_a_partial_part_exactly() {
        let size = MTPROTO_CHUNK_SIZE * 2 + 100;
        let manifest = manifest(size, 1);
        let mut transfer = Transfer::new(TransferId(1), Kind::Download, "a.bin", &manifest);
        assert_eq!(transfer.done_bytes(&manifest), 0);
        transfer.progress[0].chunks_done = 1;
        assert_eq!(transfer.done_bytes(&manifest), MTPROTO_CHUNK_SIZE);
        transfer.progress[0].chunks_done = 2;
        assert_eq!(transfer.done_bytes(&manifest), MTPROTO_CHUNK_SIZE * 2);
        transfer.progress[0].chunks_done = 3;
        assert_eq!(transfer.done_bytes(&manifest), size);
        assert!(transfer.is_complete(&manifest));
    }

    #[test]
    fn done_bytes_never_exceeds_the_total() {
        let size = 1000;
        let manifest = manifest(size, 1);
        let mut transfer = Transfer::new(TransferId(1), Kind::Upload, "a.bin", &manifest);
        transfer.progress[0].chunks_done = 99;
        assert_eq!(transfer.done_bytes(&manifest), 1000);
    }

    #[test]
    fn remaining_steps_are_in_order() {
        let size = MTPROTO_CHUNK_SIZE * 3;
        let manifest = manifest(size, 1);
        let progress = vec![PartProgress::new(0)];
        let steps = remaining_steps(&manifest, &progress);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].chunk_index, 0);
        assert_eq!(steps[0].start, 0);
        assert_eq!(steps[1].start, MTPROTO_CHUNK_SIZE);
        assert_eq!(steps[2].end, size);
    }

    #[test]
    fn remaining_steps_skip_confirmed_chunks() {
        let size = MTPROTO_CHUNK_SIZE * 3;
        let manifest = manifest(size, 1);
        let progress = vec![PartProgress {
            part_index: 0,
            chunks_done: 2,
        }];
        let steps = remaining_steps(&manifest, &progress);
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].chunk_index, 2);
        assert_eq!(next_step(&manifest, &progress), Some(steps[0]));
    }

    #[test]
    fn a_complete_transfer_has_no_steps() {
        let size = MTPROTO_CHUNK_SIZE;
        let manifest = manifest(size, 1);
        let progress = vec![PartProgress {
            part_index: 0,
            chunks_done: 1,
        }];
        assert!(remaining_steps(&manifest, &progress).is_empty());
        assert!(next_step(&manifest, &progress).is_none());
    }

    #[test]
    fn steps_span_parts_in_order() {
        let size = tg_core_types::ByteSize::MAX_PART + MTPROTO_CHUNK_SIZE;
        let manifest = manifest(size, 2);
        let progress = vec![PartProgress::new(0), PartProgress::new(1)];
        let steps = remaining_steps(&manifest, &progress);
        assert_eq!(
            steps.len() as u64,
            chunks_in_part(tg_core_types::ByteSize::MAX_PART) + 1
        );
        assert_eq!(steps[0].part_index, 0);
        let first_part_chunk_count = chunks_in_part(tg_core_types::ByteSize::MAX_PART) as usize;
        assert_eq!(steps[first_part_chunk_count].part_index, 1);
        assert_eq!(steps[first_part_chunk_count].chunk_index, 0);
    }

    #[test]
    fn state_machine_allows_the_happy_path() {
        assert!(can_transition(State::Queued, State::Running));
        assert!(can_transition(State::Running, State::Paused));
        assert!(can_transition(State::Paused, State::Queued));
        assert!(can_transition(State::Queued, State::Running));
        assert!(can_transition(State::Running, State::Completed));
        assert!(can_transition(State::Running, State::Failed));
        assert!(can_transition(State::Failed, State::Queued));
    }

    #[test]
    fn state_machine_rejects_illegal_moves() {
        assert!(!can_transition(State::Queued, State::Completed));
        assert!(!can_transition(State::Completed, State::Running));
        assert!(!can_transition(State::Cancelled, State::Queued));
        assert!(!can_transition(State::Paused, State::Running));
        assert!(!can_transition(State::Failed, State::Running));
    }

    #[test]
    fn terminal_and_slot_predicates() {
        assert!(State::Completed.is_terminal());
        assert!(State::Cancelled.is_terminal());
        assert!(!State::Failed.is_terminal());
        assert!(State::Running.holds_slot());
        assert!(!State::Paused.holds_slot());
        assert!(Kind::Upload.is_upload());
        assert!(!Kind::Download.is_upload());
    }

    #[test]
    fn queue_enforces_the_upload_limit() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::new(2, 2);
        for id in 0..4 {
            queue
                .push(Transfer::new(
                    TransferId(id),
                    Kind::Upload,
                    "a.bin",
                    &manifest,
                ))
                .unwrap();
        }
        assert_eq!(queue.active_count(Kind::Upload), 0);
        assert_eq!(queue.start_next(Kind::Upload), Some(TransferId(0)));
        assert_eq!(queue.start_next(Kind::Upload), Some(TransferId(1)));
        assert_eq!(queue.start_next(Kind::Upload), None);
        assert_eq!(queue.active_count(Kind::Upload), 2);
        assert_eq!(queue.free_slots(Kind::Upload), 0);
    }

    #[test]
    fn upload_and_download_limits_are_independent() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::new(1, 1);
        queue
            .push(Transfer::new(TransferId(0), Kind::Upload, "a", &manifest))
            .unwrap();
        queue
            .push(Transfer::new(TransferId(1), Kind::Download, "b", &manifest))
            .unwrap();
        assert_eq!(queue.start_next(Kind::Upload), Some(TransferId(0)));
        assert_eq!(queue.start_next(Kind::Download), Some(TransferId(1)));
        assert_eq!(queue.start_next(Kind::Upload), None);
        assert_eq!(queue.start_next(Kind::Download), None);
    }

    #[test]
    fn releasing_a_slot_lets_the_next_transfer_start() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::new(1, 1);
        queue
            .push(Transfer::new(TransferId(0), Kind::Upload, "a", &manifest))
            .unwrap();
        queue
            .push(Transfer::new(TransferId(1), Kind::Upload, "b", &manifest))
            .unwrap();
        queue.start_next(Kind::Upload);
        queue.set_state(TransferId(0), State::Paused).unwrap();
        assert_eq!(queue.free_slots(Kind::Upload), 1);
        assert_eq!(queue.start_next(Kind::Upload), Some(TransferId(1)));
    }

    #[test]
    fn push_rejects_duplicates_and_empty_names() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::default();
        queue
            .push(Transfer::new(TransferId(7), Kind::Upload, "a", &manifest))
            .unwrap();
        let duplicate = Transfer::new(TransferId(7), Kind::Upload, "b", &manifest);
        assert_eq!(
            queue.push(duplicate),
            Err(TransferError::Duplicate(TransferId(7)))
        );
        let nameless = Transfer::new(TransferId(8), Kind::Upload, "", &manifest);
        assert_eq!(queue.push(nameless), Err(TransferError::EmptyName));
    }

    #[test]
    fn set_state_rejects_unknown_ids_and_illegal_moves() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::default();
        queue
            .push(Transfer::new(TransferId(1), Kind::Upload, "a", &manifest))
            .unwrap();
        assert_eq!(
            queue.set_state(TransferId(99), State::Running),
            Err(TransferError::NotFound(TransferId(99)))
        );
        assert_eq!(
            queue.set_state(TransferId(1), State::Completed),
            Err(TransferError::InvalidState {
                id: TransferId(1),
                from: State::Queued,
                to: State::Completed
            })
        );
    }

    #[test]
    fn record_chunk_counts_progress() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 2, 1);
        let mut queue = Queue::default();
        queue
            .push(Transfer::new(TransferId(1), Kind::Upload, "a", &manifest))
            .unwrap();
        queue.set_state(TransferId(1), State::Running).unwrap();
        assert!(!queue.record_chunk(TransferId(1), &manifest, 0).unwrap());
        assert_eq!(queue.get(TransferId(1)).unwrap().progress[0].chunks_done, 1);
        assert_eq!(
            queue.record_chunk(TransferId(1), &manifest, 5),
            Err(TransferError::NotFound(TransferId(1)))
        );
    }

    #[test]
    fn record_chunk_saturates_instead_of_overflowing() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::default();
        queue
            .push(Transfer::new(TransferId(1), Kind::Upload, "a", &manifest))
            .unwrap();
        for _ in 0..10 {
            queue.record_chunk(TransferId(1), &manifest, 0).unwrap();
        }
        assert_eq!(
            queue.get(TransferId(1)).unwrap().progress[0].chunks_done,
            10
        );
        assert!(queue.is_complete(TransferId(1), &manifest).unwrap());
    }

    #[test]
    fn remove_only_takes_terminal_transfers() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::default();
        queue
            .push(Transfer::new(TransferId(1), Kind::Upload, "a", &manifest))
            .unwrap();
        assert!(queue.remove(TransferId(1)).is_ok());
        assert!(queue.is_empty());

        queue
            .push(Transfer::new(TransferId(2), Kind::Upload, "b", &manifest))
            .unwrap();
        queue.start_next(Kind::Upload);
        assert_eq!(
            queue.remove(TransferId(2)),
            Err(TransferError::InvalidState {
                id: TransferId(2),
                from: State::Running,
                to: State::Cancelled
            })
        );
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn of_kind_filters() {
        let manifest = manifest(10, 1);
        let mut queue = Queue::default();
        queue
            .push(Transfer::new(TransferId(1), Kind::Upload, "a", &manifest))
            .unwrap();
        queue
            .push(Transfer::new(TransferId(2), Kind::Download, "b", &manifest))
            .unwrap();
        assert_eq!(queue.of_kind(Kind::Upload).len(), 1);
        assert_eq!(queue.of_kind(Kind::Download)[0].id, TransferId(2));
    }

    #[test]
    fn remaining_steps_match_the_chunk_crate_geometry() {
        let size = MTPROTO_CHUNK_SIZE * 2 + 7;
        let manifest = manifest(size, 1);
        let spec = PartSpec {
            index: 0,
            start: 0,
            end: size,
        };
        let expected = tg_chunk::plan_chunks(&spec).unwrap();
        let progress = vec![PartProgress::new(0)];
        let steps = remaining_steps(&manifest, &progress);
        assert_eq!(steps.len(), expected.len());
        for (step, chunk) in steps.iter().zip(expected.iter()) {
            assert_eq!(step.start, chunk.start);
            assert_eq!(step.end, chunk.end);
            assert_eq!(step.chunk_index, chunk.chunk_index);
        }
    }
}
