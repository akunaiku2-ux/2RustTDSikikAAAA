# STATUS

Last updated: 2026-12-14.

## F0 — skeleton: DONE (CI green)

**Evidence (BUKTI):**
- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49020301867
- Run ID: `49020301867`
- Commit: `ba684dc506e41098947d3522107ffcf195e8fae8`
- Conclusion: `success` (verify, rust-supply-chain, android-debug, apk-verify, report)
- Artifact: `apk-debug` (13,566,631 bytes), APK `app-debug.apk` 14,341,071 bytes
- Full log report: `reports/49020301867.md` (committed to the branch)

**What is verified:**
- `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace --locked`
  (2 Rust unit tests pass), `cargo check` for linux + `aarch64-linux-android`.
- Kotlin `:app:testDebugUnitTest` (4 JVM tests) and `:app:lintDebug` — BUILD SUCCESSFUL.
- `cargo deny check` and `cargo audit` clean.
- APK: `lib/arm64-v8a/libtg_ffi.so` (544,864 B) only → single ABI;
  zipalign "Verification successful"; apksigner "Verifies" (v2 scheme);
  secret scan "no obvious secrets".

**Still missing / next:** F1 REA is complete (`docs/rea/*`), F2+ not started.
`docs/STATUS.md`, `docs/DECISION_LOG.md`, `docs/COVERAGE.md`,
`docs/ARCHITECTURE.md`, `docs/TEST_REPORT.md`, `docs/PERFORMANCE.md`,
`docs/LIMITATIONS.md` still describe the F0 skeleton only and must be updated as
phases land.

## F2 spikes: SP-1 and SP-2 DONE

**Evidence (BUKTI):**
- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49027005984
- Run ID: `49027005984`, commit `8acfff3e5a17c5c17611d982ab1605d58b4db665`
- Conclusion: `success` (verify, rust-supply-chain, android-debug, apk-verify)
- `crates/tg-pool` — 8 tests, least-loaded bot selection with round-robin ties
- `crates/tg-sync` — 13 tests, three-way planner, 8 statuses, mass-delete guard
- `docs/SYNC_SPEC.md`, `docs/ENCRYPTION_SPEC.md`, `docs/rea/*` written
- Rust tests total 23; Kotlin JVM tests 4

**F2 spikes: SP-4 encryption envelope DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49033488092
- Run ID: `49033488092`, commit `8a39dc82676ccd142257876972d44a38d3d3fdb5`
- Conclusion: `success` (verify, rust-supply-chain, android-debug, apk-verify)
- `crates/tg-crypto` — 16 tests, chunked XChaCha20-Poly1305 envelope, header MAC,
  single-chunk seek, tamper detection; 10.56 s test time
- Rust tests total 39; Kotlin JVM tests 4

**F2 spikes: SP-3 streaming ranges DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49036539129
- Run ID: `49036539129`, commit `c3767cd36193e7c7774d4fcef599b62b1727a1f3`
- Conclusion: `success`
- `tg-core-types::select_range` — 13 tests, RFC 9110 single-range parsing,
  suffix ranges, clamping, unsatisfiable cases, multipart/malformed fallback
- Rust tests total 52; Kotlin JVM tests 4

All four F2 spikes are now implemented and green. F2 is complete.

**F3 core crates started: key hierarchy DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49068922421
- Run ID: `49068922421`, commit `f427d129859b33c42fe53b06ac13a2bedaf76aca`
- Conclusion: `success`
- `crates/tg-core-keys` — 14 tests: HKDF-SHA256 purpose keys (index/content),
  per-file key wrap/unwrap, passphrase → key with Argon2id, master-key backup
  envelope (salted, authenticated), tamper/truncation/wrong-key rejection
- `crates/tg-ffi` — exposes `key_params()`, `derive_index_key()`,
  `planned_part_size()` so the UI never hard-codes core parameters
- Rust tests total 66; Kotlin JVM tests 4
- Argon2id cost 64 MiB / t=3 / p=1 measured at ~1 s per derivation on the CI
  runner (`tg-core-keys` suite 10.79 s) — recorded in `docs/PERFORMANCE.md`

**F3: chunk/manifest crate DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49072796394
- Run ID: `49072796394`, commit `6fa30d284344017a13673610e14e99ffcd0b0dad`
- Conclusion: `success` (all five jobs)
- `crates/tg-chunk` — 22 tests: part planning (1.9 GB parts, contiguous ranges,
  zero-byte file), 512 KiB MTProto chunk planning, SHA-256 hasher, and a
  versioned JSON manifest with strict validation
- `crates/tg-ffi` — adds `part_plan()` and `chunk_count_for()`
- Rust tests total 88; Kotlin JVM tests 4; APK 14,579,543 B, arm64-v8a, signed v2
- CI hardening: every Gradle invocation now retries twice on transient
  dependency-resolution failures (run `49072027983` failed on a plugin-marker
  fetch, `49072796394` green)

**F3: transfer queue and resume planning DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49075172406
- Run ID: `49075172406`, commit `0dc6cba8056965e3762da07d95d8f2d83e4d6a99`
- Conclusion: `success` (all five jobs)
- `crates/tg-transfer` — 21 tests: per-part chunk counters, exact byte
  accounting for a partially sent part, resume step planning across parts,
  state machine, per-kind concurrency limits, queue operations
- `crates/tg-ffi` — adds `TransferState`, `can_transition()`,
  `max_active_uploads()`, `max_active_downloads()`, `chunks_in_part()`
- Rust tests total 109; Kotlin JVM tests 4; APK 14,598,295 B, arm64-v8a, signed v2

**F3: streaming read planner DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49076817679
- Run ID: `49076817679`, commit `6f88553f9ca480be84f420c24fd112bc0067484d`
- Conclusion: `success` (all five jobs)
- `crates/tg-stream` — 18 tests: maps an HTTP `Range` header plus a manifest to
  the status, `Content-Range`, `Content-Length` and the exact chunk reads
  (whole-chunk read range + the intersection to send), so a player can seek
- Rust tests total 127; Kotlin JVM tests 4; APK 14,598,295 B, arm64-v8a, signed v2

**F3: Telegram policy layer DONE (flood backoff + login state machine).**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49079141163
- Run ID: `49079141163`, commit `3ce0027861a8f997f99972913f9848b02735804d`
- Conclusion: `success` (all five jobs)
- `crates/tg-telegram` — 13 tests: `FLOOD_WAIT_X` parsing, flood-wait override,
  exponential backoff with a cap and clamped jitter, give-up threshold, phone
  validation, and the login state machine (including illegal transitions)
- Deliberately no grammers dependency yet: the `grammers` transport is F7 and
  is gated on real credentials; the policy it needs is proven here first
- Rust tests total 140; Kotlin JVM tests 4; APK 14,598,295 B, arm64-v8a, signed v2

**F3: local index store DONE (SQLite).**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49081092555
- Run ID: `49081092555`, commit `8218cdd`
- Conclusion: `success` (all five jobs)
- `crates/tg-store` — 20 tests: `rusqlite` with the `bundled` feature (no system
  SQLite on Android), schema v1 (`files`, `parts`, `oplog`) applied idempotently
  with a `user_version` migration, `SyncState` round trip, part replace/list,
  message-id recording, oplog append/read, delete cascade, and `fsck` reporting
  missing parts, orphan parts and bad sync states. Names and paths are stored as
  encrypted blobs; size/mtime/sha256/sync_state stay plaintext for sorting
- CI: the bundled SQLite C build needs a cross C compiler, so `verify` now
  installs `gcc-aarch64-linux-gnu` for the linux cross check and the Android
  toolchain action exports the NDK clang for `aarch64-linux-android`
- Rust tests total 160; Kotlin JVM tests 4; APK 14,598,295 B, arm64-v8a, signed v2

**F3: index facade and channel reconciler DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49084057487
- Run ID: `49084057487`, commit `d0da10a647ee758e40ea7e8b121608f4cb1d7244`
- Conclusion: `success` (all five jobs)
- `crates/tg-index` — 19 tests: a pure reconciler that joins an index snapshot
  to a Telegram channel scan by message id and reports confirmed, unconfirmed,
  missing, mismatched (size, digest, both) and orphan parts, plus internally
  inconsistent rows (declared-vs-actual part count, size sum, wrong part count
  for the size, negative values, malformed digests). `scan_issues` validates a
  fresh scan for gaps, duplicates and non-zero-based runs. The
  `IndexSource`/`StoreSource`/`Index` facade is read-only over `tg-store`
- Rust tests total 179; Kotlin JVM tests 4; APK 14,598,295 B, arm64-v8a, signed v2
- **F3 is complete.** Next: F4 (loopback HTTP streaming server + first UI).

**F4: loopback HTTP streaming server DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49086921117
- Run ID: `49086921117`, commit `6c5983a2f3b7b27bcaec81f3689aa185d367e6db`
- Conclusion: `success` (all five jobs)
- `crates/tg-server` — 17 tests: an axum server on `127.0.0.1` with an
  ephemeral port and a required bearer token. It reuses `tg-stream`'s Range
  plan, reads one chunk at a time from a `Content` source and sends only the
  requested slice, so a full-range request never buffers the file. Covers
  200/206/416, HEAD, suffix and cross-chunk/cross-part ranges, a zero-length
  empty file, a short chunk (stream error), a manifest failure (500), a real
  socket round trip, and rejects tokens in the query string
- Rust tests total 196; Kotlin JVM tests 4; APK unchanged (14,598,295 B) —
  `tg-server` is not yet a `tg-ffi` dependency

**F4: Compose drive screen DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49088911309
- Run ID: `49088911309`, commit `32c72ffefe041374484c0f9218fe7f7540fb4677`
- Conclusion: `success` (all five jobs)
- `MainActivity` now hosts a Material 3 drive list: `DriveRepository` seam,
  `DriveViewModel` (`StateFlow<DriveUiState>` + `collectAsStateWithLifecycle`),
  `DriveScreen` (top bar, refresh, empty state, extended FAB, per-file rows with
  size, part count and sync state). Shapes use the Expressive corner radii.
- Strings ship in English (`values`) and Indonesian (`values-id`).
- `Format.bytes` takes a `Locale`; the UI passes `LocalLocale.current`.
- Kotlin JVM tests: `FormatTest` 5 + `DriveUiStateTest` 4; lint BUILD SUCCESSFUL.
  APK 14,636,965 B (was 14,598,295 B — the added `lifecycle-runtime-compose`).
- Lint caught `NonObservableLocale` on `Locale.getDefault()` in a composable
  (run `49088158996`); fixed in `32c72ff`.
- The list is empty by design until the `tg-store` bridge lands (F5).

**F5: on-device index → the drive list DONE.**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49098705092
- Run ID: `49098705092`, commit `594187fdefcda8493de6bb8fa68b30e787e6c12f`
- Conclusion: `success` (all five jobs)
- `crates/tg-ffi` grew the store bridge: `IndexHandle`
  (`open`/`open_memory`/`enable_wal`/`count`/`list_files`/`file`/`insert_file`/
  `parts`/`set_sync_state`/`set_part_message`/`append_oplog`/`oplog_after`/
  `delete_file`/`fsck`) plus `seal_metadata`/`open_metadata`/`metadata_columns`
  taking the master key directly. `crates/tg-ffi/uniffi.toml` sets
  `android_cleaner = true` and `java_8_compatible = true` so the generated
  `tg_ffi.kt` passes lint at minSdk 26.
- `tg-store` is now a `tg-ffi` dependency; `libtg_ffi.so` grew 785,704 B →
  3,253,376 B (SQLite is linked in).
- Android: `KeyStoreVault` (Android Keystore AES-256-GCM wrapping a random
  32-byte master key, sealed blob in private storage), `IndexBridge` over the
  UniFFI handle, `StoreDriveRepository`, and a pure `StoredFileMapper` with a
  `MetaDecryptor` seam. `MainActivity` opens the real index and loads off the
  main dispatcher.
- Rust tests total 213 (`tg-ffi` 8 new, `tg-core-keys` 23); Kotlin JVM tests
  21 (`StoredFileMapperTest` 5 + `ProfilerTest` 7 new). APK 17,137,405 B,
  arm64-v8a, signed v2, lint BUILD SUCCESSFUL.
- F5 device measurements: `StoreDriveRepository` records `vault` / `index` /
  `decrypt` timings per refresh and `DeviceMetrics` logs them under the
  `TGCloudMetrics` logcat tag; `docs/DEVICE_TEST_PLAN.md` has the read
  command. The numbers themselves are [BELUM DIVERIFIKASI DI PERANGKAT].
- F6: `apk-verify` now fails when the debug APK is not below the 25 MiB budget
  from `docs/PERFORMANCE.md` (17,137,405 B at run `49101227248`).

**F7: integration pieces DONE (grammers transport in; device run pending).**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49217084165
- Run ID: `49217084165`, commit `ceb12cab00776c79fe572ec939019edc40fb32e7`
- Conclusion: `success` (all five jobs)
- `tg-store` grew the **outbox** (`docs/SYNC_SPEC.md` §2/§6): `outbox` table,
  `OutboxOp` (upload/delete/rename/mkdir), `push_outbox`, `outbox`,
  `due_outbox` (honours `not_before`, drains in `created_at` order),
  `outbox_mark_failed` (attempts + `last_error` + deadline), `outbox_done`.
  Schema version 1 → 2, created idempotently so an existing database migrates
  on open.
- `tg-index` grew the **caption protocol**: `TGCLD1|path|part|size|sha256`,
  parsed from the right so a path may contain `|`. `format_caption` /
  `parse_caption` / `CaptionError` / `RawMessage` / `scan_messages`, which
  skips captions that are not ours and fails on one that is ours but malformed.
- `tg-crypto` grew `ChunkReader`: verifies the header once, then seeks to one
  record and decrypts exactly that chunk; `read_range` decrypts only the chunks
  a range touches. This is the primitive that makes a seek cheap.
- `tg-server` grew `FileContent`, a `Content` source over an envelope on disk,
  so a downloaded file plays through the loopback server with no network round
  trip and no full-file buffering. Its manifest is one part covering the file.
- `tg-index` gained `repair`, which closes the loop from a report to a safe
  store write: exactly two writes, nothing deleted. A `Missing` part's message
  id is cleared only under `ScanScope::Complete` (a partial listing cannot
  prove a message is gone), and a file with a mismatch or a structural problem
  is marked `Error`. `tg-store` gained `clear_part_message`.
- The UI can see the outbox: `DriveRepository.pendingCount` →
  `IndexBridge.outboxCount` → `IndexHandle::outbox_count`, shown as a chip in
  the drive app bar when non-zero (English and Indonesian strings).
- The planner reaches the outbox: `tg_sync::outbox::queue_plan` maps plan
  actions to store operations (folders, uploads, renames, deletes), skips
  operations already pending, and leaves downloads and conflicts unqueued.
  The store drains same-second entries in that order via `OutboxOp::rank`.
- `tg-telegram` grew the **grammers transport**: `Telegram::connect` opens a
  stored `TlSession`, `scan` reads a channel as id + caption pairs, `upload`
  sends one part as a document with a `TGCLD1` caption, `edit_caption` and
  `delete` maintain it. The flood/login policy stays pure.
- `grammers-session` depends on the `sqlite` crate unconditionally, which links
  a second native `sqlite3` that cargo rejects next to `rusqlite`'s bundled
  `libsqlite3-sys`. The workspace patches in `vendor/sqlite`, a documented
  stand-in whose operations all fail; the app uses the file session only.
- The upload action is wired: the FAB opens the document picker, copies the
  choice into the cache and queues an upload outbox row (drive path + local
  file); the pending chip reflects it. `DriveRepository.queueUpload` →
  `IndexBridge.queueUpload` → `IndexHandle::push_outbox`.
- The outbox carries a payload (schema v2 → v3, altered in place on open):
  a rename's old path or an upload's local file. `push_outbox` takes it and the
  FFI exposes it, so a producer can now describe those two operations.
- `tg-index`'s report can now say what still has to be uploaded:
  `Report::pending_uploads` lists `(file_id, part_index)` for an unconfirmed
  part (no message id) and for a part a complete repair just cleared. The sync
  worker uses it as its work list.
- The outbox now has an engine: `tg_sync::drain::drain_once` walks due rows in
  execution order, hands each to an `OpSink` (where the transport lives), drops
  confirmed rows and defers failures with a retry deadline.
  `DrainOptions::max_steps` bounds one pass and `next_due` returns the earliest
  future deadline so a worker can sleep instead of polling. `tg-store` gained
  `outbox_next_due`.
- `tg-crypto` gained a streaming `Sealer`: `seal` holds the whole plaintext,
  which cannot work for a 1.9 GB part, while `Sealer` buffers one 8 MiB chunk
  at a time and writes the envelope incrementally. The declared length is
  checked on write and on finish. This is what keeps the upload path's resident
  plaintext bounded by the chunk size (F6 RAM budget).
- `tg-sync` grew the upload preparation step: `prepare_part` reads the
  plaintext in 512 KiB windows, hashes it and streams it into an envelope, then
  builds the caption from the plaintext size and digest. The transport is not
  involved, so a sink prepares first and sends second. A failed prepare removes
  the partial envelope.
- **F6**: `SyncService` is a `dataSync` foreground service that keeps the
  outbox draining while the app is backgrounded. Its loop asks a
  `SyncController` for one pass, sleeps for `SyncScheduler`'s delay and stops
  when the queue is idle; the scheduler is pure and unit-tested. There is no
  Telegram transport behind the app's FFI yet, so the service resolves to
  `SyncController.None` and stops at once — the loop, the scheduling and the
  trigger (started when an upload is queued) are the delivered part.
- The app asks for `POST_NOTIFICATIONS` on Android 13+; without the grant the
  sync service's foreground notification is suppressed.
- §7 backup is now a crate: `tg-backup` owns the
  `tgcloud-backup-<timestamp>.tgclouddb` name protocol (so the app can find its
  own backup among every other document in the channel) and the read/write
  helpers around `tg_core_keys::seal_backup`. `is_backup_name` only accepts a
  numeric timestamp between the prefix and suffix, so a foreign document can
  never be mistaken for a backup. A test asserts the written file contains no
  plaintext master.
- `tg-sync::upload` can seal a byte range: `prepare_part_at` seeks to a part's
  offset, and `next_part` picks the lowest-index part with no confirmed message.
  The read window is capped at the remaining part bytes, so a source holding
  more than one part cannot overrun the envelope length.
- Rust tests total **307** (`tg-backup` 8, `tg-crypto` 32, `tg-store` 34,
  `tg-sync` 33, `tg-index` 43, `tg-ffi` 11, `tg-server` 23, `tg-telegram` 16)
  plus one `Sealer` doctest; Kotlin JVM tests 34. APK 17,215,304 B, under the
  25 MiB budget, arm64-v8a, signed v2, lint BUILD SUCCESSFUL.
- Still [BELUM DIVERIFIKASI DI PERANGKAT]: a real account run that fills
  `RawMessage` from a live channel and drains the outbox.

**CI optimization DONE (caching, dedupe, release build).**

- Actions run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49222353899
- Run ID: `49222353899`, commit `caa55f86de3a4d31858bcefefcafd27f1d75f270`
  (workflow dispatch)
- Conclusion: `success` — `verify`, `rust-supply-chain`, `android-debug`,
  `android-release`, `apk-verify`, `report`, 6m17s wall.
- `Swatinem/rust-cache@v2` in every job that builds Rust. `rust-supply-chain`
  fell from minutes to **14 s**: the `cargo-deny`/`cargo-audit` binaries and the
  registry were already cached.
- `ci.yml`'s `concurrency` group is keyed on
  `github.head_ref || github.ref_name`, so a push to a branch and the
  `pull_request` run it triggers share one group and the newer run cancels the
  older. Observed directly: the push run for `e2d339f` was cancelled by the
  dispatch run in the same group instead of building the same commit twice.
- New `android-release` job builds the R8/minified APK on push to `main` and on
  manual dispatch; `android-debug` covers pull requests and working branches.
  Release APK **5,116,169 B** against the 17,215,304 B debug APK, arm64-v8a,
  signed v2, secret scan clean.
- `apk-verify` accepts whichever artifact the run produced; the `report` job now
  also runs on `workflow_dispatch`, so a manual run of the main-only job leaves
  its log on the branch.

## Phase checklist

- [x] F0 skeleton, CI, APK
- [x] F1 REA of the five reference repositories (clean-room; licences recorded)
- [x] F2 SP-1 bot pool, SP-2 sync planner, SP-3 HTTP ranges, SP-4 envelope
- [x] F3 core crates (keys, chunk/manifest, transfer queue, stream planner, telegram policy, store, index)
- [x] F4 UI shell (loopback streaming server + Compose drive list)
- [ ] F5 device measurements (bridge + vault are in; measurement pending)
- [x] F6 performance: upload RAM bound, foreground service (cold start still
      [BELUM DIVERIFIKASI DI PERANGKAT])
- [x] F7 integration (caption protocol, outbox, planner wiring, grammers transport in)
- [ ] F8 release
- [ ] F9 hardening

## Open items carried forward

- `android-debug` runs `cargo ndk -t arm64-v8a`; the produced `libtg_ffi.so` is
  present in the APK (verified above), so cargo-ndk works.
- `Format.bytes(Long.MAX_VALUE)` now yields `8192.0 PB` (Long.MAX = 8 EiB − 1 B);
  the test asserts that.
- `uniffi-bindgen` prints a harmless ktlint NotFound warning (no ktlint on PATH);
  generation still succeeds.
- `cargo audit` reports `basic-toml` **unmaintained** (warning, not a
  vulnerability). No fix yet; see `docs/DEPENDENCY_POLICY.md`.
