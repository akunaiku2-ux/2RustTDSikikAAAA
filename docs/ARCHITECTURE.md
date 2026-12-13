# Architecture (F0 skeleton — evolves with the phases)

## Language split

- **Rust** owns all business logic: networking, Telegram, storage, indexing,
  synchronization, splitting/merging, queues, bot pool, streaming server,
  torrent, encryption.
- **Kotlin** owns the UI and Android integration: Compose screens, permissions,
  foreground services, WorkManager, Keystore, Media3, share sheet.
- **UniFFI** is the bridge. Only plain DTOs and pure functions cross it in F0;
  later phases add async functions and callback interfaces.

The core compiles and is tested on the host (`aarch64-unknown-linux-gnu`) and
cross-checked for `aarch64-linux-android`.

## Planned Rust workspace

| Crate | Responsibility | Status |
| --- | --- | --- |
| `tg-core-types` | shared DTOs | F0 |
| `tg-core-keys` | master/index/content key hierarchy, key wrap, Argon2id backup | F3 |
| `tg-chunk` | part/chunk planning, manifest, SHA-256 | F3 |
| `tg-transfer` | queue, state machine, resume planning | F3 |
| `tg-stream` | HTTP Range → part/chunk read plan (server in F4) | F3 |
| `tg-store` | SQLite (WAL, FTS5) | planned F3 |
| `tg-telegram` | flood backoff + login state machine now; `TgClient`/grammers transport in F7 | F3 (policy) |
| `tg-botpool` | multi-bot scheduler, anti-FloodWait | planned F3 |
| `tg-index` | local index + channel snapshot/oplog, fsck | planned F4 |
| `tg-sync` | HLC conflicts, folder sync | planned F5 |
| `tg-stream` | loopback HTTP, Range→part/chunk, cache | planned F4 |
| `tg-fetch` | HTTP(S) link download | planned F6 |
| `tg-backup` | automatic backup | planned F5 |
| `tg-cache` | LRU caches, quotas | planned F4 |
| `tg-torrent` | librqbit integration | planned F6 |
| `tg-ffi` | UniFFI surface | F0 |
| `uniffi-bindgen` | workspace-local binding generator | F0 |

## Android modules (planned)

`app` (single Activity + Navigation Compose), `core-bridge` (UniFFI + secure
store), `core-designsystem`, and `feature-*` modules (drive, filedetail,
transfers, backup, foldersync, vault, torrent, player, channels, cache, sync,
settings, onboarding, accounts), plus `TransferService`, `TorrentService`,
`BackupWorker`, `MediaObserver`, `PlayerActivity`.

## Data flow (F0)

```
Compose UI ──UniFFI──> tg-ffi ──> tg-core-types
```

Later: UI ──> tg-ffi ──> tg-transfer ──> tg-telegram / tg-chunk / tg-botpool
                     └──> tg-stream (loopback HTTP) ──> Media3

## Error-handling table (Telegram)

Filled in F2/F3 after the grammers spike; see `docs/rea/SYNTHESIS.md`.
