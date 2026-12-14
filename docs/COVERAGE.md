# COVERAGE

Last updated: 2026-12-13 (F5 done; F7: outbox, caption protocol, local playback).

## Rust unit tests (JVM-side tests are in the Android section)

Run: `cargo test --workspace --locked` in CI `verify`.

| Crate | Tests | What they cover |
| --- | --- | --- |
| `tg-core-types` | 15 | `ByteSize` display/default, RFC 9110 range selection (open-ended, bounded, clamped end, suffix, unsatisfiable, zero size, reversed, multipart fallback, malformed fallback, `Content-Range`) |
| `tg-crypto` | 27 | empty/small/multi-chunk round trips, header MAC, wrong key, tampered ciphertext, tampered header, bad magic, truncation, single-chunk seek, multi-chunk seek, zero chunk size, key length, generated keys differ, ciphertext ≠ plaintext; `ChunkReader`: per-chunk reads, ranges spanning chunks, offset→chunk mapping, wrong key, out-of-range, truncated record, short file, altered header, empty file, single chunk, header exposure |
| `tg-core-keys` | 23 | HKDF purpose separation, key wrap/unwrap round trip, wrong content key, tampered wrap, truncated wrap, unknown version/suite, backup round trip + fresh salt, wrong passphrase, tampered backup, truncated backup, salt-sensitive derivation, part-size ceiling |
| `tg-chunk` | 22 | part planning (zero/small/exact/non-multiple/contiguity), MTProto chunk planning, whole-file chunk coverage, part-index lookup, SHA-256 known vector, incremental hasher, manifest JSON round trip, `chunks_for_part`, part-count/empty-name/overlong-name/size/gap/hash/version/JSON rejection, zero-size manifest |
| `tg-transfer` | 21 | chunk counts, per-part byte accounting (including a partial last chunk), resume step planning, multi-part ordering, agreement with `tg-chunk` geometry, state machine legal/illegal moves, terminal/slot predicates, per-kind concurrency limits, slot release, duplicate/empty-name rejection, unknown-id and illegal-transition rejection, chunk recording + auto-complete, queue removal only when not running |
| `tg-stream` | 18 | 200/206/416 selection, `Content-Range`/`Content-Length`, whole-file reads, single-chunk seek, cross-chunk intersection, open-ended and suffix ranges, over-long suffix, unsatisfiable (past EOF, reversed, zero suffix), malformed and multipart fallback, zero-size file with and without a header, part-window filtering, last-part addressing, ordered non-overlapping reads, exact byte coverage |
| `tg-telegram` | 16 | `FLOOD_WAIT_X` / `FLOOD_PREMIUM_WAIT_X` parsing, flood-wait override, exponential backoff, cap, clamped jitter, give-up threshold, phone validation, happy login path, passwordless login, invalid phone, illegal transitions, terminal states, `Failed` reachable from any active state; transport: an RPC failure keeps its message, an io failure is labeled, a channel message keeps the join key and caption |
| `tg-pool` | 8 | least-loaded selection, rotation on ties, eligibility filter, reservation/release, saturation, upload/download independence, empty pool |
| `tg-sync` | 17 | all eight `Status` values, folder-before-file ordering, upload-before-download ordering, mass-delete guard, conflict never auto-resolved; outbox: action→op mapping (download/conflict skipped), a plan queued folders-then-uploads, re-planning appends nothing, a conflict queues nothing |
| `tg-store` | 33 | schema creation and `user_version`, insert/get/list/count, sync-state round trip and bad values, part replace/list, message-id recording, oplog append/read, delete cascade, `fsck` (missing parts, orphan part, bad sync state), negative rejection; outbox: empty, oldest-first, empty path, deferred deadline, deadline == now, `mark_failed` attempt count and error, idempotent `done`, limit, op round trip, same-second rank ordering, unknown op reported; outbox payload round trip + default none, a v2 database gains the payload column on open |
| `tg-index` | 41 | empty snapshot, confirmed/unconfirmed/missing/mismatch (size, digest, both), orphan channel part, declared-vs-actual part count, empty file, wrong part count for the size, size sum, negative size and count, bad digest, deterministic ordering, scan gaps/duplicates/non-zero-based, live `Store` facade, `verify()` against an empty channel; captions: round trip, path containing the separator, another app's caption, missing fields, empty path, negative and non-numeric counts, bad digest, `scan_messages` skip/error split, empty listing, caption→part, parsed view fed to `scan_issues`; repair: complete scan clears a missing message, partial scan defers, mismatch/inconsistent mark Error, clean report and unconfirmed/orphan cause no write, no row is deleted, one file marked once |
| `tg-server` | 23 | token required on `/health` and file routes, missing/wrong token, unknown id, 200 full stream, 206 with `Content-Range`/`Content-Length`, suffix range, range spanning a chunk and a part, 416, HEAD headers without a body, zero-length empty file, empty file with a range, short chunk as a stream error, manifest failure as 500, query-string token rejected, loopback ephemeral bind, a real socket round trip; `FileContent`: envelope streamed over a socket (full, ranged, suffix), unknown id 404, single-part manifest verifies, direct chunk reads, wrong key, bad envelope |
| `tg-ffi` | 11 | store bridge: open/count/list, insert + parts, sync state, message id, oplog ordering, delete, `fsck` missing parts, newest-first order, metadata round trip, wrong row/column, column tags, short key; outbox: push/list/count round trip, empty path rejected |
| **total** | **275** | |

## Kotlin JVM tests

| Test | Count | Covers |
| --- | --- | --- |
| `FormatTest` | 5 | byte formatting at B/KB/MB/GB/TB/PB boundaries |
| `DriveUiStateTest` | 4 | domain→UI mapping, display ordering (failed first, then largest, then name), case-insensitive name order, initial state |
| `StoredFileMapperTest` | 5 | row→domain mapping, every stored sync state, undecryptable name falls back to the row id, empty name falls back, name column passed to the decryptor |
| `ProfilerTest` | 7 | section order, unstarted section ignored, reset, `timed` return value, section ended on throw, null profiler, restarting a section |

Run: `gradle :app:testDebugUnitTest` in CI `verify` and `android-debug`.

## Not covered yet

- No test talks to Telegram: `tg-telegram` covers the flood-backoff, the login
  state policy and the transport's pure error/mapping types; the `grammers`
  calls are compiled but never exercised without an account. The caption
  protocol is tested against parsed strings. Real MTProto behaviour is
  [BELUM DIVERIFIKASI DI PERANGKAT].
- No Android Keystore interaction yet: the vault unwraps the master key on the
  Kotlin side and passes it in. [BELUM DIVERIFIKASI DI PERANGKAT]
- The Compose screen and the picker are not unit-tested. `DriveViewModel`'s
  state mapping is plain and the queue call is a one-liner, but the picker path
  itself is [BELUM DIVERIFIKASI DI PERANGKAT].
- `SyncService` itself is not instrumented: starting a foreground service and
  its notification need a device [BELUM DIVERIFIKASI DI PERANGKAT]. The loop's
  timing policy (`SyncScheduler`) and the drain loop (`tg_sync::drain`) are
  unit-tested, and `SyncController.None` is the seam the real transport will
  replace.
- `tg-server` has a local `FileContent` source and an in-memory test source; a
  Telegram-backed source (F7) is [BELUM DIVERIFIKASI DI PERANGKAT].
- The Compose screen is not covered by an instrumented test yet
  [BELUM DIVERIFIKASI DI PERANGKAT]; only the pure state mapping is unit-tested.
- `KeyStoreVault` is not unit-tested: the Keystore needs a device or
  emulator [BELUM DIVERIFIKASI DI PERANGKAT]. The vault/bridge seam is
  covered by `StoredFileMapperTest`, and the refresh timings by `ProfilerTest`.
- No multi-bot pool with real connections (only the pure policy is tested).
- The `tg-index` reconciler is tested against hand-built snapshots; joining it
  to a real channel scan (F7) is [BELUM DIVERIFIKASI DI PERANGKAT].

## Evidence

- Run `49222353899` (commit `caa55f86de3a4d31858bcefefcafd27f1d75f270`,
  workflow dispatch), conclusion `success` (all six jobs): **307 Rust tests**
  plus one `Sealer` doctest and Kotlin 34. Debug APK 17,215,304 B and release
  APK 5,116,169 B, budget 26,214,400 B. Log: `reports/49222353899.md`.
- Earlier green run `49217084165` (commit `ceb12cab00776c79fe572ec939019edc40fb32e7`),
  conclusion `success` (all five jobs): **307 Rust tests** plus one `Sealer`
  doctest and Kotlin 34. APK 17,215,304 B, budget 26,214,400 B. Log:
  `reports/49217084165.md`.
- Earlier green run `49216075945` (commit `3e17ae44a98bac5feeedd7302e176acae44a4713`),
  conclusion `success` (all five jobs): **307 Rust tests** plus one `Sealer`
  doctest and Kotlin 34. APK 17,215,304 B, budget 26,214,400 B. Log:
  `reports/49216075945.md`.
- Earlier green run `49161915170` (commit `cedf9438b0c7dc5884a2cceaeca9f00b745e1d16`),
  conclusion `success` (all five jobs): **294 Rust tests** plus one `Sealer`
  doctest and Kotlin `FormatTest` 5/5, `DriveUiStateTest` 5/5,
  `StoredFileMapperTest` 5/5, `ProfilerTest` 7/7, `SyncSchedulerTest` 7/7,
  `UploadNamesTest` 5/5. APK 17,215,304 B, budget 26,214,400 B. Log:
  `reports/49161915170.md`.
- Earlier green run `49158469151` (commit `c0ff26b096d1ca5d4e24da300629c1b005452863`),
  conclusion `success` (all five jobs): **294 Rust tests** plus one `Sealer`
  doctest and Kotlin `FormatTest` 5/5, `DriveUiStateTest` 5/5,
  `StoredFileMapperTest` 5/5, `ProfilerTest` 7/7. APK 17,196,345 B, budget
  26,214,400 B. Log: `reports/49158469151.md`.
- Earlier green run `49155597455` (commit `8cbcf7713492da403f547bc52d53c75a029a02e6`),
  conclusion `success` (all five jobs): **289 Rust tests** plus one `Sealer`
  doctest and Kotlin `FormatTest` 5/5, `DriveUiStateTest` 5/5,
  `StoredFileMapperTest` 5/5, `ProfilerTest` 7/7. APK 17,196,345 B, budget
  26,214,400 B. Log: `reports/49155597455.md`.
- Earlier green run `49145227097` (commit
  `971efc217c7cfb1c979615d9e0f4a9ad03e331ff`): **277 Rust tests**, APK
  17,196,217 B. Log: `reports/49145227097.md`.
- Run `49140902882` (commit `eb8d6e81294ba1755d38a2299ba070af48419850`),
  conclusion `success` (all five jobs): **275 Rust tests** plus Kotlin
  `FormatTest` 5/5, `DriveUiStateTest` 5/5, `StoredFileMapperTest` 5/5,
  `ProfilerTest` 7/7. APK 17,196,217 B, budget 26,214,400 B. Log:
  `reports/49140902882.md`.
- Earlier green run `49134175439` (commit
  `d2f1421cd957baabbb9def2d316a384c0433f655`): **273 Rust tests**.
  `FormatTest` 5/5, `DriveUiStateTest` 5/5, `StoredFileMapperTest` 5/5,
  `ProfilerTest` 7/7. APK 17,191,865 B, budget 26,214,400 B. Log:
  `reports/49134175439.md`.
- Earlier green run `49119448307` (commit
  `fe7684c529ef8796c3952f1b90247ae117fee19a`): **270 Rust tests**.
  `FormatTest` 5/5, `DriveUiStateTest` 5/5, `StoredFileMapperTest` 5/5,
  `ProfilerTest` 7/7. APK 17,191,865 B, budget 26,214,400 B. Log:
  `reports/49119448307.md`.
- Earlier green run `49115594480` (commit
  `3fadb92b3f98a10038f65e7b7f6758c002bd82ca`): **262 Rust tests**. Log:
  `reports/49115594480.md`.
- Earlier green run `49112958597` (commit `a62c79cfc7b2d8487d2976e2670a87d77c12b1b5`),
  conclusion `success`: **253 Rust tests**. APK 17,138,685 B, arm64-v8a only,
  zipalign OK, apksigner v2 Verifies, size budget 17,138,685 / 26,214,400 B.
  Log: `reports/49112958597.md`.
- Earlier green run `49098705092` (commit `594187fdefcda8493de6bb8fa68b30e787e6c12f`),
  conclusion `success`: **213 Rust tests**.
  APK 17,137,405 B, arm64-v8a only, `libtg_ffi.so` 3,253,376 B, zipalign OK,
  apksigner v2 Verifies. Log: `reports/49098705092.md`.
- Earlier green run `49090487274` (commit `24b23ab`), conclusion `success`:
  205 Rust tests. Log: `reports/49090487274.md`.
- Earlier green run `49088911309` (commit `32c72ffefe041374484c0f9218fe7f7540fb4677`),
  conclusion `success`: 196 Rust tests (all crates above) plus Kotlin
  `FormatTest` 5/5, `DriveUiStateTest` 4/4, lint BUILD SUCCESSFUL. APK
  14,636,965 B, arm64-v8a only, `libtg_ffi.so` 785,704 B, zipalign OK,
  apksigner v2 Verifies. Log: `reports/49088911309.md`.
- Earlier green run `49086921117` (commit `6c5983a2f3b7b27bcaec81f3689aa185d367e6db`),
  conclusion `success`: `tg-chunk` 22/22, `tg-core-keys` 14/14, `tg-core-types`
  15/15, `tg-crypto` 16/16, `tg-index` 19/19, `tg-pool` 8/8, `tg-server` 17/17,
  `tg-store` 20/20, `tg-stream` 18/18, `tg-sync` 13/13, `tg-telegram` 13/13,
  `tg-transfer` 21/21 → **196 Rust tests**. Kotlin `FormatTest` 4/4 + lint
  BUILD SUCCESSFUL. APK 14,598,295 B, arm64-v8a only, `libtg_ffi.so` 785,704 B,
  zipalign OK, apksigner v2 Verifies. Log: `reports/49086921117.md`.
- Earlier green runs: `49084057487` (index), `49081092555` (store),
  `49079141163` (telegram policy),
  `49076817679` (stream planner), `49075172406` (transfer queue),
  `49072796394` (chunk/manifest), `49068922421` (key hierarchy),
  `49036539129` (F2 SP-3), `49033488092` (SP-4), `49027005984` (SP-1/SP-2).
