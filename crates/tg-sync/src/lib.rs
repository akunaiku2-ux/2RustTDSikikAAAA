//! Offline sync planner (F2 spike SP-2, `docs/SYNC_SPEC.md`).
//!
//! Pure decision logic: given the local tree, the remote tree and the last
//! synced state, produce the status of every path plus an ordered operation
//! list. No I/O, no Telegram client, so the whole policy is unit-testable.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

pub mod drain;
pub mod outbox;
pub mod upload;

/// A path relative to the synced folder, `/`-separated.
pub type Path = String;

/// SHA-256 hex of the plaintext file, or of the remote part set.
pub type Hash = String;

/// What a path looks like on one side.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Side {
    /// Content hash; `None` means the path is absent on this side.
    pub hash: Option<Hash>,
    /// Size in bytes.
    pub size: u64,
    /// Last modification time, unix seconds.
    pub modified: u64,
}

impl Side {
    fn present(&self) -> bool {
        self.hash.is_some()
    }
}

/// The three-way inputs to a planning pass.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// Local files, relative to the synced folder.
    pub local: BTreeMap<Path, Side>,
    /// Files currently in the Telegram channel.
    pub remote: BTreeMap<Path, Side>,
    /// Last synced state per path.
    pub synced: BTreeMap<Path, Side>,
}

/// The planner's verdict for one path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Both sides agree.
    Synced,
    /// Only the local side exists (or the remote was deleted).
    LocalNew,
    /// Only the remote side exists (or the local was deleted).
    RemoteNew,
    /// The local side changed since the last sync.
    LocalChanged,
    /// The remote side changed since the last sync.
    RemoteChanged,
    /// Both sides changed since the last sync; never resolved silently.
    Conflict,
    /// Deleted locally after being synced.
    DeletedLocal,
    /// Deleted remotely after being synced.
    DeletedRemote,
}

/// One unit of work, in execution order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Create the folder (and its parents) before any file inside it.
    CreateFolder {
        /// Folder path, `/`-separated, relative to the synced folder.
        path: Path,
    },
    /// Upload a local file to Telegram.
    Upload {
        /// File path, `/`-separated, relative to the synced folder.
        path: Path,
    },
    /// Download a remote file.
    Download {
        /// File path, `/`-separated, relative to the synced folder.
        path: Path,
    },
    /// Delete the remote file (the local delete won).
    DeleteRemote {
        /// File path, `/`-separated, relative to the synced folder.
        path: Path,
    },
    /// Remove the local file (the remote delete won).
    DeleteLocal {
        /// File path, `/`-separated, relative to the synced folder.
        path: Path,
    },
    /// Ask the user; nothing is done automatically.
    Resolve {
        /// Conflicted file path, `/`-separated, relative to the synced folder.
        path: Path,
    },
}

/// A planned pass.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Status of every path the pass looked at.
    pub status: BTreeMap<Path, Status>,
    /// Work to perform, already ordered.
    pub actions: Vec<Action>,
}

/// Mass-deletion guard: a wipe must not become a wiped drive.
#[derive(Debug, Clone, Copy)]
pub struct Policy {
    /// Stop and refuse when this many paths would be deleted at once.
    pub max_deletions: usize,
}

impl Default for Policy {
    fn default() -> Self {
        Self { max_deletions: 50 }
    }
}

/// Plan one pass.
pub fn plan(snapshot: &Snapshot, policy: &Policy) -> Result<Plan, PlanError> {
    let mut status = BTreeMap::new();
    let mut actions = Vec::new();

    let mut paths: Vec<&Path> = Vec::new();
    for key in snapshot.local.keys() {
        paths.push(key);
    }
    for key in snapshot.remote.keys() {
        if !snapshot.local.contains_key(key) {
            paths.push(key);
        }
    }
    for key in snapshot.synced.keys() {
        if !snapshot.local.contains_key(key) && !snapshot.remote.contains_key(key) {
            paths.push(key);
        }
    }
    paths.sort();
    paths.dedup();

    let mut deletions = 0usize;
    let mut folders: Vec<Path> = Vec::new();

    for path in paths {
        let local = snapshot.local.get(path);
        let remote = snapshot.remote.get(path);
        let synced = snapshot.synced.get(path);

        let local_present = local.map(Side::present).unwrap_or(false);
        let remote_present = remote.map(Side::present).unwrap_or(false);
        let synced_present = synced.map(Side::present).unwrap_or(false);

        let local_changed = match (local, synced) {
            (Some(l), Some(s)) => l.hash != s.hash,
            (Some(l), None) => l.present(),
            _ => false,
        };
        let remote_changed = match (remote, synced) {
            (Some(r), Some(s)) => r.hash != s.hash,
            (Some(r), None) => r.present(),
            _ => false,
        };

        let state = match (local_present, remote_present, synced_present) {
            (true, true, true) => {
                if local_changed && remote_changed {
                    Status::Conflict
                } else if local_changed {
                    Status::LocalChanged
                } else if remote_changed {
                    Status::RemoteChanged
                } else {
                    Status::Synced
                }
            }
            (true, true, false) => {
                if local == remote {
                    Status::Synced
                } else {
                    Status::Conflict
                }
            }
            (true, false, true) => Status::DeletedRemote,
            (false, true, true) => Status::DeletedLocal,
            (true, false, false) => Status::LocalNew,
            (false, true, false) => Status::RemoteNew,
            (false, false, true) => {
                // Present in the index only: both sides are gone.
                deletions += 1;
                Status::DeletedRemote
            }
            (false, false, false) => continue,
        };

        match state {
            Status::Synced => {}
            Status::LocalNew | Status::LocalChanged => {
                collect_folders(path, &mut folders);
                actions.push(Action::Upload { path: path.clone() });
            }
            Status::RemoteNew | Status::RemoteChanged => {
                collect_folders(path, &mut folders);
                actions.push(Action::Download { path: path.clone() });
            }
            Status::DeletedRemote => {
                // Local copy is gone and so is the synced state: drop the row.
                deletions += 1;
            }
            Status::DeletedLocal => {
                deletions += 1;
                actions.push(Action::DeleteRemote { path: path.clone() });
            }
            Status::Conflict => {
                actions.push(Action::Resolve { path: path.clone() });
            }
        }

        status.insert(path.clone(), state);
    }

    if deletions > policy.max_deletions {
        return Err(PlanError::TooManyDeletions {
            deletions,
            limit: policy.max_deletions,
        });
    }

    let mut ordered = Vec::new();
    for folder in folders {
        ordered.push(Action::CreateFolder { path: folder });
    }
    // Uploads before downloads, deletes last: a rename is delete + upload, so
    // the delete must not free the name before the new file lands.
    let mut remaining = Vec::new();
    for action in actions {
        match action {
            Action::Upload { .. } | Action::Resolve { .. } => ordered.push(action),
            other => remaining.push(other),
        }
    }
    let mut deletes = Vec::new();
    for action in remaining {
        match action {
            Action::Download { .. } => ordered.push(action),
            other => deletes.push(other),
        }
    }
    // Anything left is a delete; it runs last.
    ordered.extend(deletes);

    Ok(Plan {
        status,
        actions: ordered,
    })
}

/// Every ancestor folder of `path`, outermost first, excluding `path` itself.
fn collect_folders(path: &str, out: &mut Vec<Path>) {
    let mut end = path.len();
    while let Some(pos) = path[..end].rfind('/') {
        let folder = path[..pos].to_string();
        if !folder.is_empty() && !out.contains(&folder) {
            out.push(folder);
        }
        end = pos;
    }
    out.sort();
}

/// Why a plan was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    /// More paths would be deleted than the policy allows.
    TooManyDeletions {
        /// How many paths the planner wanted to delete.
        deletions: usize,
        /// The configured limit.
        limit: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(hash: &str) -> Side {
        Side {
            hash: Some(hash.to_string()),
            size: 10,
            modified: 1,
        }
    }

    fn snapshot() -> Snapshot {
        Snapshot::default()
    }

    #[test]
    fn identical_sides_are_synced() {
        let mut snap = snapshot();
        snap.local.insert("a.txt".into(), side("h1"));
        snap.remote.insert("a.txt".into(), side("h1"));
        snap.synced.insert("a.txt".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::Synced);
        assert!(plan.actions.is_empty());
    }

    #[test]
    fn new_local_file_is_uploaded() {
        let mut snap = snapshot();
        snap.local.insert("a.txt".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::LocalNew);
        assert_eq!(
            plan.actions,
            vec![Action::Upload {
                path: "a.txt".into()
            }]
        );
    }

    #[test]
    fn new_remote_file_is_downloaded() {
        let mut snap = snapshot();
        snap.remote.insert("a.txt".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::RemoteNew);
        assert_eq!(
            plan.actions,
            vec![Action::Download {
                path: "a.txt".into()
            }]
        );
    }

    #[test]
    fn local_change_is_uploaded() {
        let mut snap = snapshot();
        snap.synced.insert("a.txt".into(), side("h1"));
        snap.local.insert("a.txt".into(), side("h2"));
        snap.remote.insert("a.txt".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::LocalChanged);
        assert_eq!(
            plan.actions,
            vec![Action::Upload {
                path: "a.txt".into()
            }]
        );
    }

    #[test]
    fn remote_change_is_downloaded() {
        let mut snap = snapshot();
        snap.synced.insert("a.txt".into(), side("h1"));
        snap.local.insert("a.txt".into(), side("h1"));
        snap.remote.insert("a.txt".into(), side("h2"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::RemoteChanged);
        assert_eq!(
            plan.actions,
            vec![Action::Download {
                path: "a.txt".into()
            }]
        );
    }

    #[test]
    fn both_changed_is_a_conflict_and_asks() {
        let mut snap = snapshot();
        snap.synced.insert("a.txt".into(), side("h1"));
        snap.local.insert("a.txt".into(), side("h2"));
        snap.remote.insert("a.txt".into(), side("h3"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::Conflict);
        assert_eq!(
            plan.actions,
            vec![Action::Resolve {
                path: "a.txt".into()
            }]
        );
    }

    #[test]
    fn local_delete_removes_the_remote_file() {
        let mut snap = snapshot();
        snap.synced.insert("a.txt".into(), side("h1"));
        snap.remote.insert("a.txt".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::DeletedLocal);
        assert_eq!(
            plan.actions,
            vec![Action::DeleteRemote {
                path: "a.txt".into()
            }]
        );
    }

    #[test]
    fn remote_delete_removes_the_local_file() {
        let mut snap = snapshot();
        snap.synced.insert("a.txt".into(), side("h1"));
        snap.local.insert("a.txt".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(plan.status["a.txt"], Status::DeletedRemote);
        assert_eq!(plan.actions, vec![]);
    }

    #[test]
    fn folders_are_created_before_their_files() {
        let mut snap = snapshot();
        snap.local.insert("Media/2026/photo.jpg".into(), side("h1"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert_eq!(
            plan.actions,
            vec![
                Action::CreateFolder {
                    path: "Media".into()
                },
                Action::CreateFolder {
                    path: "Media/2026".into()
                },
                Action::Upload {
                    path: "Media/2026/photo.jpg".into()
                },
            ]
        );
    }

    #[test]
    fn uploads_run_before_downloads() {
        let mut snap = snapshot();
        snap.local.insert("up.txt".into(), side("h1"));
        snap.remote.insert("down.txt".into(), side("h2"));
        let plan = plan(&snap, &Policy::default()).unwrap();
        let upload = plan
            .actions
            .iter()
            .position(|a| matches!(a, Action::Upload { .. }));
        let download = plan
            .actions
            .iter()
            .position(|a| matches!(a, Action::Download { .. }));
        assert!(upload < download);
    }

    #[test]
    fn a_mass_delete_is_refused() {
        let mut snap = snapshot();
        for i in 0..60 {
            let path = format!("f{i}.txt");
            snap.synced.insert(path.clone(), side("h1"));
            snap.remote.insert(path, side("h1"));
        }
        let err = plan(&snap, &Policy::default()).unwrap_err();
        assert_eq!(
            err,
            PlanError::TooManyDeletions {
                deletions: 60,
                limit: 50
            }
        );
    }

    #[test]
    fn an_allowed_number_of_deletions_passes() {
        let mut snap = snapshot();
        for i in 0..10 {
            let path = format!("f{i}.txt");
            snap.synced.insert(path.clone(), side("h1"));
            snap.remote.insert(path, side("h1"));
        }
        assert!(plan(&snap, &Policy::default()).is_ok());
    }

    #[test]
    fn unknown_paths_are_ignored() {
        let snap = snapshot();
        let plan = plan(&snap, &Policy::default()).unwrap();
        assert!(plan.status.is_empty());
        assert!(plan.actions.is_empty());
    }
}
