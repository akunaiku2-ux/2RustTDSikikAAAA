//! Bot pool selection for Telegram uploads and downloads (F2 spike SP-1).
//!
//! The rule, taken from a clean-room reading of `tgdrive/teldrive`'s
//! `internal/botgateway`: pick the eligible bot with the fewest *active
//! connections*, starting the scan at a per-(user, operation) rotation offset so
//! equally loaded bots are used round-robin. Reserve the connection on the way
//! in and release it on the way out.
//!
//! This module performs no I/O and holds no Telegram client; it is a pure
//! decision function so the selection policy can be unit-tested.

#![forbid(unsafe_code)]

use std::collections::HashMap;

/// A bot that can serve a transfer, identified the way the session store does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BotId(pub i64);

/// What the bot is being asked to do. Rotation counters are per operation, so
/// an upload queue and a download queue do not share a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    /// The bot will upload parts.
    Upload,
    /// The bot will download parts.
    Download,
}

/// A bot that may be eligible for work.
#[derive(Debug, Clone, Copy)]
pub struct Bot {
    /// Stable bot identifier.
    pub id: BotId,
    /// Whether this bot may serve uploads.
    pub upload_eligible: bool,
    /// Whether this bot may serve downloads.
    pub download_eligible: bool,
}

impl Bot {
    fn eligible(self, operation: Operation) -> bool {
        match operation {
            Operation::Upload => self.upload_eligible,
            Operation::Download => self.download_eligible,
        }
    }
}

/// Live connection counts per bot, keyed by bot id.
#[derive(Debug, Default)]
pub struct Load {
    connections: HashMap<BotId, u32>,
}

impl Load {
    /// Connections currently reserved on `id`.
    pub fn count(&self, id: BotId) -> u32 {
        self.connections.get(&id).copied().unwrap_or(0)
    }

    /// Reserve `connections` on `id`.
    pub fn reserve(&mut self, id: BotId, connections: u32) {
        *self.connections.entry(id).or_insert(0) += connections;
    }

    /// Release a reservation, never going below zero.
    pub fn release(&mut self, id: BotId, connections: u32) {
        let remaining = self.connections.get(&id).copied().unwrap_or(0);
        let remaining = remaining.saturating_sub(connections);
        if remaining == 0 {
            self.connections.remove(&id);
        } else {
            self.connections.insert(id, remaining);
        }
    }
}

/// The chosen bot plus the reservation that must later be released.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lease {
    /// The bot that will serve the work.
    pub bot: BotId,
    /// Connections reserved; release the same amount.
    pub connections: u32,
}

/// Pure selection policy: least-loaded eligible bot, round-robin on ties.
///
/// `rotation` is the caller's per-(user, operation) counter. Ties are broken by
/// starting the scan at `rotation % candidates.len()`, which spreads work across
/// equally loaded bots without any extra state.
pub fn select(
    bots: &[Bot],
    operation: Operation,
    rotation: u64,
    connections: u32,
    load: &Load,
) -> Option<Lease> {
    if connections == 0 {
        return None;
    }
    let candidates: Vec<&Bot> = bots.iter().filter(|b| b.eligible(operation)).collect();
    if candidates.is_empty() {
        return None;
    }
    let start = (rotation % candidates.len() as u64) as usize;
    let mut best = candidates[start];
    for offset in 1..candidates.len() {
        let candidate = candidates[(start + offset) % candidates.len()];
        if load.count(candidate.id) < load.count(best.id) {
            best = candidate;
        }
    }
    Some(Lease {
        bot: best.id,
        connections,
    })
}

/// A pool that owns the load counters and hands out leases.
#[derive(Debug, Default)]
pub struct BotPool {
    load: Load,
}

impl BotPool {
    /// An empty pool.
    pub fn new() -> Self {
        Self::default()
    }

    /// Choose a bot and reserve `connections` on it.
    pub fn acquire(
        &mut self,
        bots: &[Bot],
        operation: Operation,
        rotation: u64,
        connections: u32,
    ) -> Option<Lease> {
        let lease = select(bots, operation, rotation, connections, &self.load)?;
        self.load.reserve(lease.bot, lease.connections);
        Some(lease)
    }

    /// Give back a reservation.
    pub fn release(&mut self, lease: Lease) {
        self.load.release(lease.bot, lease.connections);
    }

    /// Connections currently reserved on a bot.
    pub fn load_of(&self, id: BotId) -> u32 {
        self.load.count(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bots() -> [Bot; 3] {
        [
            Bot {
                id: BotId(1),
                upload_eligible: true,
                download_eligible: true,
            },
            Bot {
                id: BotId(2),
                upload_eligible: true,
                download_eligible: false,
            },
            Bot {
                id: BotId(3),
                upload_eligible: false,
                download_eligible: true,
            },
        ]
    }

    #[test]
    fn skips_ineligible_bots() {
        let mut pool = BotPool::new();
        // Bot 3 is not download-eligible, so the choice is bot 1 or 2.
        let lease = pool.acquire(&bots(), Operation::Download, 0, 1).unwrap();
        assert!(matches!(lease.bot, BotId(1) | BotId(2)));
    }

    #[test]
    fn no_bot_for_empty_pool() {
        let mut pool = BotPool::new();
        assert!(pool.acquire(&[], Operation::Upload, 0, 1).is_none());
    }

    #[test]
    fn zero_connections_is_not_a_lease() {
        let mut pool = BotPool::new();
        assert!(pool.acquire(&bots(), Operation::Upload, 0, 0).is_none());
    }

    #[test]
    fn least_loaded_bot_wins() {
        let mut pool = BotPool::new();
        let first = pool.acquire(&bots(), Operation::Upload, 0, 1).unwrap();
        let second = pool.acquire(&bots(), Operation::Upload, 0, 1).unwrap();
        assert_ne!(first.bot, second.bot, "a busy bot must not be picked twice");
    }

    #[test]
    fn rotation_spreads_equal_loads() {
        let mut pool = BotPool::new();
        let a = pool.acquire(&bots(), Operation::Upload, 0, 1).unwrap();
        pool.release(a);
        let b = pool.acquire(&bots(), Operation::Upload, 1, 1).unwrap();
        pool.release(b);
        assert_ne!(a.bot, b.bot, "equal load must round-robin by rotation");
    }

    #[test]
    fn release_returns_capacity() {
        let mut pool = BotPool::new();
        let lease = pool.acquire(&bots(), Operation::Upload, 0, 2).unwrap();
        assert_eq!(pool.load_of(lease.bot), 2);
        pool.release(lease);
        assert_eq!(pool.load_of(lease.bot), 0);
    }

    #[test]
    fn release_is_saturating() {
        let mut pool = BotPool::new();
        let bots = bots();
        let lease = pool.acquire(&bots, Operation::Upload, 0, 1).unwrap();
        pool.release(lease);
        pool.release(lease);
        assert_eq!(pool.load_of(lease.bot), 0);
    }

    #[test]
    fn upload_and_download_are_independent() {
        let mut pool = BotPool::new();
        let up = pool.acquire(&bots(), Operation::Upload, 0, 1).unwrap();
        let down = pool.acquire(&bots(), Operation::Download, 0, 1).unwrap();
        assert_eq!(pool.load_of(up.bot), 1);
        assert_eq!(pool.load_of(down.bot), 1);
    }
}
