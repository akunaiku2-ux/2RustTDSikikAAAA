# SYNC SPEC

Status: F2 design (spike SP-2). Not yet implemented. Numbers marked
[HIPOTESIS] are proposals to be measured in F5/F6.

## 1. Source of truth

Telegram holds the files. The device holds:

1. an **index** (SQLite) of what the drive contains, and
2. an **outbox** of local changes not yet confirmed by Telegram.

A change is applied locally *after* Telegram confirms it, so a failed upload
never leaves the index claiming a file exists.

## 2. Schema

```sql
CREATE TABLE sync_state (
  pair_id        INTEGER NOT NULL,   -- which folder pair is synced
  relative_path  TEXT    NOT NULL,
  local_hash     TEXT,               -- BLAKE3 of plaintext (null = no local file)
  remote_hash    TEXT,               -- hash of the remote part set (null = none)
  file_size      INTEGER,
  local_mtime    INTEGER,            -- unix seconds
  remote_date    INTEGER,            -- unix seconds
  message_id     INTEGER,            -- Telegram message that carries the file
  sync_status    TEXT    NOT NULL,   -- 'synced' | 'local_new' | 'remote_new'
                                   -- | 'local_changed' | 'remote_changed'
                                   -- | 'conflict' | 'deleted_local' | 'deleted_remote'
  PRIMARY KEY (pair_id, relative_path)
);

CREATE TABLE outbox (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  pair_id       INTEGER NOT NULL,
  relative_path TEXT    NOT NULL,
  payload       TEXT,                -- rename: old path; upload: local file
  operation     TEXT    NOT NULL,    -- 'upload' | 'delete' | 'rename' | 'mkdir'
  attempts      INTEGER NOT NULL DEFAULT 0,
  last_error    TEXT,
  created_at    INTEGER NOT NULL,
  not_before    INTEGER              -- flood/rate-limit deadline (unix ms)
);
```

### 2.1 Caption protocol

A channel part is joined to an index row by Telegram **message id**. The only
place the rest of the facts can travel is the message caption:

```text
TGCLD1|<path>|<part_index>|<size>|<sha256>
```

- The fields are read from the right, so a path may contain `|`.
- `part_index` is zero-based; `size` is the plaintext part size; `sha256` is
  64 hex characters of the plaintext part.
- A caption that does not start with `TGCLD1` belongs to another app and is
  skipped. A `TGCLD1` caption that is malformed is an error, because silently
  dropping it would hide a part the index still points at.
- Implemented by `tg_index::{format_caption, parse_caption, scan_messages}`.

## 3. Status machine

```
        ┌──────────────┐
        │  remote_new  │  (message in channel, not in index)
        └──────┬───────┘
               │ download
               ▼
        ┌──────────────┐   local edit   ┌─────────────────┐
        │   synced     │───────────────▶│  local_changed  │
        └──────┬───────┘                └────────┬────────┘
   remote edit││local delete                     │ upload
               │▼                                ▼
   ┌──────────────────┐                 ┌──────────────┐
   │ remote_changed   │                 │   synced     │
   └────────┬─────────┘                 └──────────────┘
            │ both changed
            ▼
     ┌────────────┐   user picks   ┌───────────────────┐
     │  conflict  │───────────────▶│ keep local/remote │
     └────────────┘                │ or keep both      │
                                   └───────────────────┘
```

- `local_new` / `remote_new`: only one side exists.
- `synced`: hashes match.
- `local_changed` / `remote_changed`: one side changed since the last sync.
- `conflict`: both sides changed; never resolved silently.

## 4. Planner

One pass over the union of index rows and channel messages:

1. For each path present on both sides: compare `local_hash` and `remote_hash`.
2. For each path present on one side only: emit the matching `*_new` status.
3. A deletion is only accepted below a mass-deletion threshold; above it the
   planner stops and asks (a wiped folder must not become a wiped drive).
   [HIPOTESIS] threshold: 25 % of the pair or 50 paths, whichever is smaller.
4. Emit an ordered operation list: create folders before files, uploads before
   renames, deletes last.

`tg_sync::outbox::queue_plan` writes that list into the store outbox. A
`Download` and a `Resolve` are not queued: a download is a local-side pull with
nothing to confirm, and a conflict waits for the user. Re-planning an unchanged
tree appends nothing, because an operation still pending for the same path is
skipped; a completed operation is gone from the outbox, so it can be queued
again. The store drains same-second entries in the same order
(`OutboxOp::rank`).

## 5. Conflict policy

Default is **keep both**: the local file is uploaded under a new name and the
remote file is kept. The user may instead choose "keep local" or "keep remote".
No automatic silent overwrite.

### 5.1 Repair

A reconciliation report turns into at most two store writes, and never a delete:

- a part the index points at that a **complete** scan did not see has its
  message id cleared, so it is planned again. A partial scan cannot prove the
  message is gone, so it defers instead;
- a file with a size/digest mismatch, or a structural problem (declared vs
  actual part count, part sizes not summing to the file size, a wrong part
  count, a negative value, a malformed digest) is marked `Error` so the UI
  stops presenting it as synced.

Implemented by `tg_index::repair` with `ScanScope`.

### 5.3 Upload preparation

`tg_sync::upload::prepare_part` turns one plaintext part into the two things a
send needs: an envelope file on disk and the caption. It reads in
`MTPROTO_CHUNK_SIZE` windows and hashes as it goes, so the resident plaintext is
bounded by the envelope chunk size; the caption carries the plaintext part size
and SHA-256, which is what the index stores and what a later scan compares
against. A source that ends before the declared part length is an error, and the
partial envelope is removed.

### 5.2 Drain

`tg_sync::drain::drain_once` walks the outbox in execution order and hands each
due entry to an `OpSink`, which is where the transport lives:

- a confirmed entry is dropped (`outbox_done`);
- a failure is recorded (`outbox_mark_failed`) with the reason in `last_error`
  and a new `not_before`; the row stays queued;
- `DrainOptions::max_steps` bounds one pass, so a caller can yield;
- `tg_sync::drain::next_due` returns the earliest future deadline so a worker
  can sleep instead of polling.

The sink sees the whole `OutboxEntry`, including the payload (an upload's local
file), so it never has to re-read the queue.

## 6. Offline behaviour

- While offline the planner still runs and fills the outbox; nothing is sent.
- On reconnect the outbox drains in `created_at` order, honouring `not_before`.
- A failed attempt increments `attempts` and sets `not_before` with exponential
  backoff [HIPOTESIS] starting at 1 s, capped at 15 min, jitter ±20 %.

## 7. Flood and rate limits

- The transport is `tg_telegram::transport` over `grammers-client`: it performs
  one RPC and reports the error, while the retry decision stays in the pure
  policy above (`parse_flood_wait`, `FloodPolicy`).
- Every Telegram RPC goes through a retry policy that sleeps on `FLOOD_WAIT_x`
  using the parsed `x` seconds, clamped to 1..3600, plus 10–20 % jitter.
- `PEER_FLOOD` stops the outbox for the account; it is not retried per item.
- RPCs without an idempotency token (`channels.createChannel`,
  `messages.sendMedia`) are **never** retried automatically.

## 8. What is not in scope

- No multi-master merge of two devices editing the same file: last-writer is
  not guessed, it becomes a conflict.
- No end-to-end sync against other apps.
- No TDENC2 compatibility.
