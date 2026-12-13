# PERFORMANCE

Last updated: 2026-12-12 (F3+F4). All numbers below are **measured in CI**, not
estimated. Device numbers are [BELUM DIVERIFIKASI DI PERANGKAT].

## Measured (CI, run `49033488092`, commit `8a39dc82676ccd142257876972d44a38d3d3fdb5`)

| Measurement | Value | How |
| --- | --- | --- |
| `tg-crypto` test suite (16 tests, includes a 3×8 MiB multi-chunk round trip) | 13.22 s | `cargo test --workspace --locked` log, `reports/49072796394.md` (7.47 s in `49036539129`, 14.18 s in `49068922421` — CI runner variance) |
| `tg-core-keys` test suite (14 tests, each backup/wrap path runs Argon2id 64 MiB / t=3 / p=1) | 8.18 s | `reports/49076817679.md` (11.31 s in `49075172406`, 14.82 s in `49068922421`); implies ≈0.6 s per Argon2id derivation on a shared CI vCPU |
| `tg-chunk` test suite (22 tests, includes 1.9 GB-range planning) | 0.00 s | `reports/49072796394.md`; planning is pure arithmetic |
| `tg-transfer` test suite (21 tests, includes 1.9 GB part geometry) | 0.00 s | `reports/49075172406.md`; queue and resume planning are pure arithmetic |
| `tg-stream` test suite (18 tests, includes 1.9 GB part windows) | 0.00 s | `reports/49076817679.md`; range planning walks only the touched parts |
| `tg-telegram` test suite (13 tests, flood backoff + login state machine) | 0.00 s | `reports/49079141163.md`; pure policy, no network |
| `tg-store` test suite (20 tests, includes schema creation and `fsck`) | 0.01 s | `reports/49084057487.md`; in-memory SQLite, bundled build |
| `tg-index` test suite (19 tests, includes a live in-memory `Store` reconcile) | 0.00 s | `reports/49084057487.md`; reconciler is pure row arithmetic |
| `tg-server` test suite (17 tests, includes an 8 MiB stream and a real socket round trip) | 0.87 s | `reports/49086921117.md`; dominated by the tokio runtime, not by I/O |
| `tg-core-keys` test suite | 8.20 s | `reports/49084057487.md` (run-to-run range 8.18–14.82 s) |
| Debug APK size | 14,636,965 B (14.0 MiB) | `apk-verify.log`, run `49088911309` (14,598,295 B before `lifecycle-runtime-compose`, 14,341,071 B at F0) |
| `lib/arm64-v8a/libtg_ffi.so` | 785,704 B | `unzip -l` in `apk-verify.log` (544,864 B at F0) |
| Cold `verify` job wall time | ~2.5–3 min | Actions run timings |
| CI total (5 jobs) | ~5–6 min | Actions run timings |

The 10.56 s is dominated by the multi-chunk test allocating ~24 MiB and by
release-mode-vs-debug-mode absence: tests run in debug, so this is an upper bound
on per-chunk cost, not a throughput figure.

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
- Streaming seek should decrypt exactly one chunk; to be measured in F5.
- Target: 1080p playback start within 2 s on a mid-range arm64 device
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
