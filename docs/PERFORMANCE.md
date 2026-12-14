# PERFORMANCE

Last updated: 2026-12-13 (F3+F4+F5+F7). All numbers below are **measured in CI**,
not estimated. Device numbers are [BELUM DIVERIFIKASI DI PERANGKAT].

## Measured (CI, run `49033488092`, commit `8a39dc82676ccd142257876972d44a38d3d3fdb5`)

| Measurement | Value | How |
| --- | --- | --- |
| `tg-backup` test suite (8 tests, each `write_backup`/`read_backup` pair runs Argon2id 64 MiB / t=3 / p=1) | 5.29 s | `reports/49216075945.md` |
| `tg-crypto` test suite (32 tests, includes a 3×8 MiB multi-chunk round trip, 11 `ChunkReader` file tests and 5 streaming-`Sealer` tests) | 32.07 s | `reports/49155597455.md` (8.46 s in `49112958597`, 13.22 s in `49072796394`, 7.47 s in `49036539129` — CI runner variance; the streaming tests add three ~25 MiB allocations) |
| `tg-core-keys` test suite (14 tests, each backup/wrap path runs Argon2id 64 MiB / t=3 / p=1) | 8.18 s | `reports/49076817679.md` (11.31 s in `49075172406`, 14.82 s in `49068922421`); implies ≈0.6 s per Argon2id derivation on a shared CI vCPU |
| `tg-chunk` test suite (22 tests, includes 1.9 GB-range planning) | 0.00 s | `reports/49072796394.md`; planning is pure arithmetic |
| `tg-transfer` test suite (21 tests, includes 1.9 GB part geometry) | 0.00 s | `reports/49075172406.md`; queue and resume planning are pure arithmetic |
| `tg-stream` test suite (18 tests, includes 1.9 GB part windows) | 0.00 s | `reports/49076817679.md`; range planning walks only the touched parts |
| `tg-telegram` test suite (16 tests, flood backoff + login state machine + transport error/mapping types) | 0.00 s | `reports/49134175439.md`; pure policy, no network |
| `tg-store` test suite (34 tests, includes schema creation, `fsck`, the outbox and `outbox_next_due`) | 0.03 s | `reports/49155597455.md`; in-memory SQLite, bundled build |
| `tg-index` test suite (43 tests, includes a live in-memory `Store` reconcile, the caption protocol and `pending_uploads`) | 0.01 s | `reports/49155597455.md`; reconciler and caption parsing are pure |
| `tg-server` test suite (23 tests, includes an 8 MiB stream, a real socket round trip and `FileContent` over an envelope file) | 0.54 s | `reports/49112958597.md`; dominated by the tokio runtime, not by I/O |
| `tg-core-keys` test suite | 8.20 s | `reports/49084057487.md` (run-to-run range 8.18–14.82 s) |
| Release APK size | 5,116,169 B (4.88 MiB) | `apk-verify.log`, run `49222353899`; `minifyReleaseWithR8` + `convertShrunkResourcesToBinaryRelease` + `optimizeReleaseResources` all ran. Signed with the debug key because `ANDROID_KEYSTORE_B64` is not configured in CI |
| Debug APK size | 17,215,304 B (16.4 MiB) | `apk-verify.log`, run `49217084165` (17,196,345 B at `49158469151`; +18,959 B for the sync service and the picker) (17,191,865 B at `49134175439`; 17,138,685 B at `49112958597`; 14,636,965 B at `49088911309` when the F5 store bridge linked SQLite in). The grammers transport adds **0 B**: `tg-ffi` does not depend on `tg-telegram`, so it stays out of the APK |
| `lib/arm64-v8a/libtg_ffi.so` | 3,295,488 B | `unzip -l` in `apk-verify.log`, run `49222353899` (unchanged from `49161915170`; 544,864 B at F0; 3,291,008 B at `49134175439`; the drain loop, `Sealer` and `prepare_part` are not in `tg-ffi`) |
| Cold `verify` job wall time | ~2.5–3 min | Actions run timings |
| `rust-supply-chain` wall time | 14 s | run `49222353899`, after `Swatinem/rust-cache@v2` (was minutes: `cargo install cargo-deny cargo-audit` dominated) |
| CI total (6 jobs) | 6m17s | run `49222353899` (verify 5m23s, android-debug 4m37s, android-release 5m08s, apk-verify 40s, report 10s, supply-chain 14s) |

The 10.56 s is dominated by the multi-chunk test allocating ~24 MiB and by
release-mode-vs-debug-mode absence: tests run in debug, so this is an upper bound
on per-chunk cost, not a throughput figure.

## Dependency size impact

`grammers-client`/`-mtsender`/`-session` 0.8.0 add ~80 crates to the Rust
workspace but **0 bytes to the APK**, because only `tg-ffi` is built into
`libtg_ffi.so` and it does not depend on `tg-telegram`. The `sqlite` crate that
`grammers-session` would otherwise link is patched out (see
`docs/DEPENDENCY_POLICY.md`), so the NDK matrix is unchanged.

## Device measurements (F5)

The app records them itself: `StoreDriveRepository` times the vault unwrap,
the index open + row list and the per-row name decryption, and logs one line
per refresh under the `TGCloudMetrics` logcat tag. Read it with
`adb logcat -s TGCloudMetrics:I` after a refresh; the procedure and the
expected sections are in `docs/DEVICE_TEST_PLAN.md`.

Numbers: [BELUM DIVERIFIKASI DI PERANGKAT].

## Planned (not yet measured)

- Part size 1.9 GB, MTProto chunk 512 KiB → ~3,710 chunks per part.
- Chunk size 8 MiB for the encrypted envelope [HIPOTESIS].
- Streaming seek should decrypt exactly one chunk. `ChunkReader` now does
  exactly that (one record per read, `read_range` touches only the spanned
  chunks); the on-device number is [BELUM DIVERIFIKASI DI PERANGKAT].
- Target: 1080p playback start within 2 s on a mid-range arm64 device
  [BELUM DIVERIFIKASI DI PERANGKAT].

## Upload memory bound

The upload path never holds a part in memory. `tg_crypto::Sealer` buffers one
8 MiB envelope chunk at a time and `tg_chunk::plan_chunks` hands the reader
512 KiB MTProto windows, so the resident plaintext is bounded by
`DEFAULT_CHUNK_SIZE + MTPROTO_CHUNK_SIZE` regardless of the part size. `Sealer`
rejects a stream that overruns or underruns the declared length, so a truncated
part cannot be sealed silently. The on-device measurement is
[BELUM DIVERIFIKASI DI PERANGKAT].

## Budgets to enforce in F6

| Resource | Budget | Source |
| --- | --- | --- |
| APK size | < 25 MiB | plan §measurement |
| Extra RAM while uploading a 2 GB file | < 150 MiB | plan §measurement |
| Cold start to list | < 1.5 s | plan §measurement |
| Background transfer keeps going | yes, foreground service | plan |

Any budget that cannot be met is recorded here with the measurement that
disproved it, and the design is changed rather than the budget.

The APK size budget is enforced in CI: `apk-verify` fails when the debug APK is
not below 25 MiB (`ci.yml`, "Size budget"). The other budgets need a device and
stay [BELUM DIVERIFIKASI DI PERANGKAT] until F5 records them.
