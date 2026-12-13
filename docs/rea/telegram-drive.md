# REA — caamer20/Telegram-Drive

- Commit: `e73f676f09a9e8ad6c406050ecdedb63770557d5`
- Licence: **GPL-3.0-only** (`LICENSE`, and `app/src-tauri/Cargo.toml` declares
  `license = "GPL-3.0-only"`) → clean-room only.
- Stack: Tauri 2 desktop app + React/TS UI + Rust core; **grammers** (git rev
  `d07f96f`) for MTProto; `sqlite` 0.37 bundled; `actix-web` loopback server;
  WebDAV; multi-profile (max 5 accounts); CLI.
- Role: the closest reference to this project's Rust+MTProto core; also the
  origin of TDENC2, which the plan forbids reusing without owner approval.

## Core layout [TERVERIFIKASI-KODE `app/src-tauri/src`]

`crypto/` (envelope, kdf, policy, secret, vault), `multipart/` (journal, body,
read, write, mutations, presentation), `sync_engine/` (planner, executor,
policy, state, readiness, watcher, preview), `workspace/` (packs, resume,
portability, encrypted_alias, envelope_cache, content_hash, remote_changes,
store), `transfer_engine/`, `upload_service/`, `resumable_upload.rs`,
`commands/` (fs, upload, streaming, flood, sync, search, settings, sharing).

## Multipart / split design

- `TELEGRAM_MAX_FILE_SIZE = 2_000_000_000` [TERVERIFIKASI-KODE
  `crypto/policy.rs:84`, `sync_engine/executor.rs:21`].
- `multipart/journal.rs` persists `transfer_multipart_parts(owner, peer, id)` in
  a `transfers.db` opened with `mode(0o600)` and a single regular-file check
  before SQLite opens its WAL [TERVERIFIKASI-KODE `multipart/journal.rs:1`].
- Resume: `workspace/pack_resume.rs`, `commands/fs/remote_url/resume.rs`.
- Dedup: `native_e2e/upload_dedup.rs`, `workspace/content_hash.rs`.

## Sync engine

- SQLite `sync_state` rows carry `sync_status` (`synced` etc.), `local_hash`,
  `remote_hash`, `file_size`, `local_mtime`, `remote_date`, `message_id`
  [TERVERIFIKASI-KODE `sync_engine/state.rs:111`].
- Planner emits `Put`/`Conflict`/`MassDeletionProtection`
  [TERVERIFIKASI-KODE `sync_engine/planner.rs:58,97`].
- Conflicts are resolved to `*.remote-conflict-<suffix>` and require user
  action [TERVERIFIKASI-KODE `sync_engine/executor.rs:180,956`].

## Streaming

`server.rs` implements RFC 9110 range handling (`select_range` returning
Full/Partial/Unsatisfiable, 416 with `Content-Range: bytes */size`) over
Telegram media [TERVERIFIKASI-KODE `server.rs:816-881,1024`]. No HLS; plain
HTTP ranges. Faststart/`moov` handling in `fmp4_remux.rs`, `mp4_utils.rs`,
`transcode.rs`.

## Flood handling

Per-owner cooldown: `record_flood_wait` parses FLOOD_WAIT seconds, clamps to
1–3600, and adds a random 10–20 % jitter to the deadline
[TERVERIFIKASI-KODE `commands/flood.rs:34,40`]. Cooldowns are per owner and
switched on account change.

## Encryption (TDENC2 — NOT adopted)

XChaCha20-Poly1305 envelope with a core header, key slots (Argon2id KDF
parameters in the slot), per-chunk nonces derived from a 16-byte prefix plus
the chunk index, and HMAC-SHA256 header authenticator with domain-separated AAD
[TERVERIFIKASI-KODE `crypto/envelope/header.rs`, `key_slot.rs`].

**DECISION: this project uses its own format and does not write or read
TDENC2** (plan §23 approval item). Reading TDENC2 would require adopting
another repository's format → approval needed.

## Quality

Very strong testing: `native_e2e/` covers multipart, flood wait, offline resume,
upload order/dedup, profiles, video preview; Playwright e2e in `app/tests`.
Weaknesses: large Tauri app; GPL; WebDAV + updater + supporter-service scope
far beyond a phone drive.

## Scores (1–5)

| Dimension | Score | Note |
| --- | --- | --- |
| Stability | 5 | native e2e, resumable multipart, cooldowns |
| Leanness | 1 | Tauri + React + updater + WebDAV + service |
| Complexity | 5 | envelope crypto, sync planner, resume |
| Licence risk | 5 | GPL-3.0-only → clean-room only |
