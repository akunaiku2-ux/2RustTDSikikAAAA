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
| `tg-core-types` | shared DTOs (`ByteSize`, RFC 9110 range selection) | done F2 |
| `tg-core-keys` | master/index/content key hierarchy, key wrap, Argon2id backup | done F3 |
| `tg-chunk` | part/chunk planning, versioned manifest, SHA-256 | done F3 |
| `tg-crypto` | chunked XChaCha20-Poly1305 envelope with header MAC; `ChunkReader` random access | done F2, F7 |
| `tg-pool` | multi-bot least-loaded scheduler | done F2 |
| `tg-sync` | three-way sync planner (pure) | done F2 |
| `tg-transfer` | queue, state machine, resume planning | done F3 |
| `tg-stream` | HTTP Range → part/chunk read plan | done F3 |
| `tg-telegram` | flood backoff + login state machine; grammers transport in F7 | done F3 (policy) |
| `tg-store` | SQLite index: schema v2 (`files`/`parts`/`oplog`/`outbox`), WAL, `fsck` | done F3, F7 |
| `tg-index` | channel reconciler, `TGCLD1` caption protocol, read-only facade over `tg-store` | done F3, F7 |
| `tg-ffi` | UniFFI surface | done F0 |
| `uniffi-bindgen` | workspace-local binding generator | done F0 |
| `tg-server` | loopback HTTP streaming server (127.0.0.1, random port + token); `FileContent` over a local envelope | done F4, F7 |
| `tg-backup` | passphrase-sealed master-key backup: `tgcloud-backup-<ts>.tgclouddb` name protocol, read/write | done F7 |
| `tg-cache` | LRU caches, quotas | planned F4 |
| `tg-backup` | automatic backup | planned F5 |
| `tg-fetch` | HTTP(S) link download | planned F6 |
| `tg-torrent` | librqbit integration | planned F6 |

## Android modules

One `app` module today: `MainActivity` + `ui/theme`, `ui/drive`
(`DriveScreen`, `DriveViewModel`, `DriveUiState`), `data`
(`DriveRepository`, `DriveFile`, `SyncState`, `KeyStoreVault`, `IndexBridge`,
`StoreDriveRepository`, `StoredFileMapper`) and `util/Format`. Planned split:
`core-bridge` (UniFFI + secure store), `core-designsystem`, and `feature-*`
modules (filedetail, transfers, backup, foldersync, vault, torrent, player,
channels, cache, sync, settings, onboarding, accounts), plus `TransferService`,
`TorrentService`, `BackupWorker`, `MediaObserver`, `PlayerActivity`.

## Data flow (F5)

```
KeyStoreVault ──master key──> tg-ffi::open_metadata ──> file name
Compose UI ──> DriveViewModel ──> StoreDriveRepository ──> IndexBridge
        ──UniFFI IndexHandle──> tg-ffi ──> tg-store (SQLite) ──> StoredFile
        ──> StoredFileMapper + MetaDecryptor ──> DriveFile ──> DriveScreen
```

`MainActivity` builds one `KeyStoreVault` and one `StoreDriveRepository` for the
process lifetime; `DriveViewModel.refresh()` runs the repository on
`Dispatchers.IO`. The master key is used only to decrypt names; the index rows
stay encrypted at rest.

Later: UI ──> tg-ffi ──> tg-transfer ──> tg-telegram / tg-chunk / tg-botpool
                     └──> tg-stream (loopback HTTP) ──> Media3

## Error-handling table (Telegram)

Filled in F2/F3 after the grammers spike; see `docs/rea/SYNTHESIS.md`.
