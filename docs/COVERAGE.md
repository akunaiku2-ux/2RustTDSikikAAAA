# COVERAGE

Last updated: 2026-12-12 (F2 spikes SP-1 and SP-2).

## Rust unit tests (JVM-side tests are in the Android section)

Run: `cargo test --workspace --locked` in CI `verify`.

| Crate | Tests | What they cover |
| --- | --- | --- |
| `tg-core-types` | 2 | `ByteSize` display, default zero |
| `tg-crypto` | 16 | empty/small/multi-chunk round trips, header MAC, wrong key, tampered ciphertext, tampered header, bad magic, truncation, single-chunk seek, multi-chunk seek, zero chunk size, key length, generated keys differ, ciphertext ≠ plaintext |
| `tg-pool` | 8 | least-loaded selection, rotation on ties, eligibility filter, reservation/release, saturation, upload/download independence, empty pool |
| `tg-sync` | 13 | all eight `Status` values, folder-before-file ordering, upload-before-download ordering, mass-delete guard, conflict never auto-resolved |
| `tg-ffi` | 0 | UniFFI bridge only; exercised through the Android UI |
| **total** | **39** | |

## Kotlin JVM tests

| Test | Count | Covers |
| --- | --- | --- |
| `FormatTest` | 4 | byte formatting at B/KB/MB/GB/TB/PB boundaries |

Run: `gradle :app:testDebugUnitTest` in CI `verify` and `android-debug`.

## Not covered yet

- No test talks to Telegram. All Telegram behaviour is
  [BELUM DIVERIFIKASI DI PERANGKAT] until F7.
- No encryption round-trip test (F2 SP-4 not implemented).
- No streaming/range test (F2 SP-3 not implemented).
- No multi-bot pool with real connections (only the pure policy is tested).
- No database/DAO tests (Room/SQLite not yet wired).

## Evidence

- Run `49033488092` (commit `8a39dc82676ccd142257876972d44a38d3d3fdb5`),
  conclusion `success`: `tg-crypto` 16/16 (10.56 s), `tg-pool` 8/8,
  `tg-sync` 13/13, `tg-core-types` 2/2. Log: `reports/49033488092.md`.
- Earlier green run for SP-1/SP-2: `49027005984`
  (`8acfff3e5a17c5c17611d982ab1605d58b4db665`).
