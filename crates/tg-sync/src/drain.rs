//! Draining the outbox (`docs/SYNC_SPEC.md` §5).
//!
//! [`queue_plan`](crate::outbox::queue_plan) turns a plan into queued rows;
//! this module walks those rows in execution order and hands each one to an
//! [`OpSink`], which is where the transport lives. The loop itself is pure
//! store logic: it decides *what* to attempt and *when to retry*, never *how* to
//! move bytes.

use tg_store::{OutboxEntry, Store, StoreError};

/// Performs one queued operation.
///
/// The implementation owns the Telegram client, the file reader and the
/// encryption. Returning `Err` records the reason, bumps the attempt count and
/// defers the row; returning `Ok` drops it.
pub trait OpSink {
    /// Carries out `entry`.
    ///
    /// # Errors
    ///
    /// The `String` is the human-readable reason stored in `last_error`.
    fn perform(&mut self, entry: &OutboxEntry) -> Result<(), String>;
}

impl<F> OpSink for F
where
    F: FnMut(&OutboxEntry) -> Result<(), String>,
{
    fn perform(&mut self, entry: &OutboxEntry) -> Result<(), String> {
        self(entry)
    }
}

/// How one drain pass behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrainOptions {
    /// The clock, unix milliseconds. Injectable so a test needs no sleeps.
    pub now_ms: i64,
    /// Upper bound on operations attempted in one pass; `0` means unlimited.
    pub max_steps: usize,
    /// Delay before a failed operation is due again, unix milliseconds.
    pub retry_after_ms: i64,
}

impl Default for DrainOptions {
    fn default() -> Self {
        Self {
            now_ms: 0,
            max_steps: 0,
            retry_after_ms: 1_000,
        }
    }
}

/// What one drain pass did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DrainReport {
    /// Operations the sink was asked to perform.
    pub attempted: usize,
    /// Operations confirmed and dropped from the outbox.
    pub done: usize,
    /// Operations that failed and were deferred.
    pub failed: usize,
    /// `(outbox id, reason)` for every failure, in attempt order.
    pub errors: Vec<(i64, String)>,
}

impl DrainReport {
    /// Whether the pass had nothing to do, so the caller may sleep.
    pub fn is_idle(&self) -> bool {
        self.attempted == 0
    }
}

/// Attempts every due operation, oldest first, and records the outcome.
///
/// Entries are taken from [`Store::due_outbox`], so a row whose retry deadline
/// has not passed is left alone. A failure never removes the row: it is
/// deferred to `now_ms + retry_after_ms`.
///
/// # Errors
///
/// Returns [`StoreError`] when the store cannot be read or written. A failure
/// reported by the sink is data, not an error.
pub fn drain_once<S: OpSink>(
    store: &Store,
    sink: &mut S,
    options: DrainOptions,
) -> Result<DrainReport, StoreError> {
    let due = store.due_outbox(options.now_ms, i64::MAX)?;
    let mut report = DrainReport::default();

    for entry in due {
        if options.max_steps != 0 && report.attempted >= options.max_steps {
            break;
        }
        report.attempted += 1;
        match sink.perform(&entry) {
            Ok(()) => {
                store.outbox_done(entry.id)?;
                report.done += 1;
            }
            Err(error) => {
                store.outbox_mark_failed(
                    entry.id,
                    &error,
                    options.now_ms + options.retry_after_ms,
                )?;
                report.failed += 1;
                report.errors.push((entry.id, error));
            }
        }
    }

    Ok(report)
}

/// Milliseconds until the next queued operation is due.
///
/// `None` means nothing is waiting on a deadline, so the caller can sleep
/// without a wake-up. The absolute deadline is returned, not a delta.
///
/// # Errors
///
/// Returns [`StoreError`] when the deadline cannot be read.
pub fn next_due(store: &Store, now_ms: i64) -> Result<Option<i64>, StoreError> {
    store.outbox_next_due(now_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tg_store::OutboxOp;

    fn store_with(entries: &[(OutboxOp, &str)]) -> Store {
        let store = Store::open_in_memory().unwrap();
        for (op, path) in entries {
            store.push_outbox(*op, *path, None).unwrap();
        }
        store
    }

    #[test]
    fn a_confirmed_operation_is_dropped_in_order() {
        let store = store_with(&[
            (OutboxOp::Mkdir, "folder"),
            (OutboxOp::Upload, "folder/clip.mp4"),
        ]);
        let mut seen = Vec::new();
        let report = drain_once(
            &store,
            &mut |entry: &OutboxEntry| {
                seen.push((entry.op, entry.path.clone()));
                Ok(())
            },
            DrainOptions {
                now_ms: 1,
                ..DrainOptions::default()
            },
        )
        .unwrap();

        assert_eq!(
            seen,
            vec![
                (OutboxOp::Mkdir, "folder".to_owned()),
                (OutboxOp::Upload, "folder/clip.mp4".to_owned()),
            ]
        );
        assert_eq!(report.attempted, 2);
        assert_eq!(report.done, 2);
        assert_eq!(report.failed, 0);
        assert!(!report.is_idle());
        assert_eq!(store.outbox_count().unwrap(), 0);
    }

    #[test]
    fn a_failure_is_recorded_and_deferred() {
        let store = store_with(&[(OutboxOp::Upload, "clip.mp4")]);
        let id = store.outbox(1).unwrap()[0].id;
        let report = drain_once(
            &store,
            &mut |_entry: &OutboxEntry| Err("FLOOD_WAIT_7".to_owned()),
            DrainOptions {
                now_ms: 10,
                retry_after_ms: 5_000,
                ..DrainOptions::default()
            },
        )
        .unwrap();

        assert_eq!(report.attempted, 1);
        assert_eq!(report.failed, 1);
        assert_eq!(report.done, 0);
        assert_eq!(report.errors, vec![(id, "FLOOD_WAIT_7".to_owned())]);

        let queued = store.outbox(10).unwrap();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].attempts, 1);
        assert_eq!(queued[0].last_error.as_deref(), Some("FLOOD_WAIT_7"));
        assert_eq!(queued[0].not_before, Some(5_010));
        // Not due again before the deadline.
        assert!(store.due_outbox(5_009, 10).unwrap().is_empty());
        assert_eq!(store.due_outbox(5_010, 10).unwrap().len(), 1);
    }

    #[test]
    fn max_steps_bounds_one_pass() {
        let store = store_with(&[
            (OutboxOp::Upload, "a.bin"),
            (OutboxOp::Upload, "b.bin"),
            (OutboxOp::Upload, "c.bin"),
        ]);
        let report = drain_once(
            &store,
            &mut |_entry: &OutboxEntry| Ok(()),
            DrainOptions {
                now_ms: 1,
                max_steps: 2,
                ..DrainOptions::default()
            },
        )
        .unwrap();

        assert_eq!(report.attempted, 2);
        assert_eq!(report.done, 2);
        assert_eq!(store.outbox_count().unwrap(), 1);
    }

    #[test]
    fn an_empty_outbox_is_idle() {
        let store = Store::open_in_memory().unwrap();
        let report = drain_once(
            &store,
            &mut |_entry: &OutboxEntry| Ok(()),
            DrainOptions::default(),
        )
        .unwrap();

        assert!(report.is_idle());
        assert_eq!(report.attempted, 0);
    }

    #[test]
    fn next_due_reports_the_earliest_deadline() {
        let store = store_with(&[(OutboxOp::Upload, "a.bin")]);
        let id = store.outbox(1).unwrap()[0].id;
        store
            .outbox_set_not_before(id, Some(4_000))
            .unwrap();

        assert_eq!(next_due(&store, 1_000).unwrap(), Some(4_000));
        assert_eq!(next_due(&store, 4_000).unwrap(), None);
    }

    #[test]
    fn a_sink_closure_is_an_op_sink() {
        let store = store_with(&[(OutboxOp::Upload, "a.bin")]);
        let mut calls = 0usize;
        let report = drain_once(
            &store,
            &mut |_entry: &OutboxEntry| {
                calls += 1;
                Ok(())
            },
            DrainOptions::default(),
        )
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(report.done, 1);
    }
}
