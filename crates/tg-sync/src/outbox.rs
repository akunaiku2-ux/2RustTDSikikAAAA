//! Turning a plan into queued store operations (`docs/SYNC_SPEC.md` §4).
//!
//! The planner is pure; this module is the only place that writes a plan into
//! the outbox. Downloads and conflicts are deliberately not queued: a download
//! is a local-side pull with nothing to confirm, and a conflict waits for the
//! user.

use crate::{Action, Plan};
use tg_store::{OutboxOp, Store, StoreError};

/// The outbox operation a plan action maps to.
pub fn op_for(action: &Action) -> Option<(OutboxOp, &str)> {
    match action {
        Action::CreateFolder { path } => Some((OutboxOp::Mkdir, path)),
        Action::Upload { path } => Some((OutboxOp::Upload, path)),
        Action::DeleteRemote { path } | Action::DeleteLocal { path } => {
            Some((OutboxOp::Delete, path))
        }
        Action::Download { .. } | Action::Resolve { .. } => None,
    }
}

/// Queues every actionable operation of [plan] and returns how many were
/// appended. An identical operation already queued for the same path is
/// skipped, so re-planning an unchanged tree does not duplicate work; a
/// completed operation is gone from the outbox, so it can be queued again.
///
/// # Errors
///
/// Returns [`StoreError::EmptyPath`] for an empty path and
/// [`StoreError::BadOutboxOp`] if the outbox holds an unknown operation.
pub fn queue_plan(store: &Store, plan: &Plan) -> Result<usize, StoreError> {
    let pending: Vec<(OutboxOp, String)> = store
        .outbox(i64::MAX)?
        .into_iter()
        .map(|entry| (entry.op, entry.path))
        .collect();

    let mut queued = 0usize;
    for action in &plan.actions {
        let Some((op, path)) = op_for(action) else {
            continue;
        };
        if pending.contains(&(op, path.to_owned())) {
            continue;
        }
        store.push_outbox(op, path)?;
        queued += 1;
    }
    Ok(queued)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{plan, Policy, Side, Snapshot, Status};
    use std::collections::BTreeMap;

    fn side(hash: &str, size: u64) -> Side {
        Side {
            hash: Some(hash.to_owned()),
            size,
            modified: 1,
        }
    }

    fn snapshot() -> Snapshot {
        let mut local = BTreeMap::new();
        local.insert("folder/clip.mp4".to_owned(), side("h-clip", 10));
        Snapshot {
            local,
            remote: BTreeMap::new(),
            synced: BTreeMap::new(),
        }
    }

    #[test]
    fn actions_map_to_the_spec_order() {
        assert_eq!(
            op_for(&Action::CreateFolder {
                path: "folder".to_owned()
            }),
            Some((OutboxOp::Mkdir, "folder"))
        );
        assert_eq!(
            op_for(&Action::Upload {
                path: "clip.mp4".to_owned()
            }),
            Some((OutboxOp::Upload, "clip.mp4"))
        );
        assert_eq!(
            op_for(&Action::DeleteRemote {
                path: "old.bin".to_owned()
            }),
            Some((OutboxOp::Delete, "old.bin"))
        );
        assert!(op_for(&Action::Download {
            path: "pull.bin".to_owned()
        })
        .is_none());
        assert!(op_for(&Action::Resolve {
            path: "both.bin".to_owned()
        })
        .is_none());
    }

    #[test]
    fn a_plan_is_queued_in_execution_order() {
        let store = Store::open_in_memory().unwrap();
        let plan = plan(&snapshot(), &Policy::default()).unwrap();
        assert_eq!(queue_plan(&store, &plan).unwrap(), 2);

        let queued: Vec<(OutboxOp, String)> = store
            .outbox(10)
            .unwrap()
            .iter()
            .map(|entry| (entry.op, entry.path.clone()))
            .collect();
        assert_eq!(
            queued,
            vec![
                (OutboxOp::Mkdir, "folder".to_owned()),
                (OutboxOp::Upload, "folder/clip.mp4".to_owned()),
            ]
        );
    }

    #[test]
    fn re_planning_an_unchanged_tree_does_not_duplicate() {
        let store = Store::open_in_memory().unwrap();
        let plan = plan(&snapshot(), &Policy::default()).unwrap();
        assert_eq!(queue_plan(&store, &plan).unwrap(), 2);
        assert_eq!(queue_plan(&store, &plan).unwrap(), 0);
        assert_eq!(store.outbox_count().unwrap(), 2);
    }

    #[test]
    fn a_conflict_is_not_queued() {
        let store = Store::open_in_memory().unwrap();
        let mut snap = snapshot();
        snap.remote
            .insert("folder/clip.mp4".to_owned(), side("h-remote", 10));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(
            plan.status.get("folder/clip.mp4"),
            Some(&Status::Conflict)
        );
        assert_eq!(queue_plan(&store, &plan).unwrap(), 0);
        assert_eq!(store.outbox_count().unwrap(), 0);
    }
}
