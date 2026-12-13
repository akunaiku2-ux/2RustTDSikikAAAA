# COVERAGE

Last updated: 2026-12-12 (F3: key hierarchy, chunk/manifest, transfer queue).

## Rust unit tests (JVM-side tests are in the Android section)

Run: `cargo test --workspace --locked` in CI `verify`.

| Crate | Tests | What they cover |
| --- | --- | --- |
| `tg-core-types` | 15 | `ByteSize` display/default, RFC 9110 range selection (open-ended, bounded, clamped end, suffix, unsatisfiable, zero size, reversed, multipart fallback, malformed fallback, `Content-Range`) |
| `tg-crypto` | 16 | empty/small/multi-chunk round trips, header MAC, wrong key, tampered ciphertext, tampered header, bad magic, truncation, single-chunk seek, multi-chunk seek, zero chunk size, key length, generated keys differ, ciphertext ≠ plaintext |
| `tg-core-keys` | 14 | HKDF purpose separation, key wrap/unwrap round trip, wrong content key, tampered wrap, truncated wrap, unknown version/suite, backup round trip + fresh salt, wrong passphrase, tampered backup, truncated backup, salt-sensitive derivation, part-size ceiling |
| `tg-chunk` | 22 | part planning (zero/small/exact/non-multiple/contiguity), MTProto chunk planning, whole-file chunk coverage, part-index lookup, SHA-256 known vector, incremental hasher, manifest JSON round trip, `chunks_for_part`, part-count/empty-name/overlong-name/size/gap/hash/version/JSON rejection, zero-size manifest |
| `tg-transfer` | 21 | chunk counts, per-part byte accounting (including a partial last chunk), resume step planning, multi-part ordering, agreement with `tg-chunk` geometry, state machine legal/illegal moves, terminal/slot predicates, per-kind concurrency limits, slot release, duplicate/empty-name rejection, unknown-id and illegal-transition rejection, chunk recording + auto-complete, queue removal only when not running |
| `tg-pool` | 8 | least-loaded selection, rotation on ties, eligibility filter, reservation/release, saturation, upload/download independence, empty pool |
| `tg-sync` | 13 | all eight `Status` values, folder-before-file ordering, upload-before-download ordering, mass-delete guard, conflict never auto-resolved |
| `tg-ffi` | 0 | UniFFI bridge only; exercised through the Android UI |
| **total** | **109** | |

## Kotlin JVM tests

| Test | Count | Covers |
| --- | --- | --- |
| `FormatTest` | 4 | byte formatting at B/KB/MB/GB/TB/PB boundaries |

Run: `gradle :app:testDebugUnitTest` in CI `verify` and `android-debug`.

## Not covered yet

- No test talks to Telegram. All Telegram behaviour is
  [BELUM DIVERIFIKASI DI PERANGKAT] until F7.
- No Android Keystore interaction yet: the vault unwraps the master key on the
  Kotlin side and passes it in. [BELUM DIVERIFIKASI DI PERANGKAT]
- No streaming server test yet (F4).
- No multi-bot pool with real connections (only the pure policy is tested).
- No database/DAO tests (Room/SQLite not yet wired).

## Evidence

- Run `49075172406` (commit `0dc6cba8056965e3762da07d95d8f2d83e4d6a99`),
  conclusion `success`: `tg-chunk` 22/22, `tg-core-keys` 14/14 (11.31 s),
  `tg-core-types` 15/15, `tg-crypto` 16/16 (10.61 s), `tg-pool` 8/8,
  `tg-sync` 13/13, `tg-transfer` 21/21 → **109 Rust tests**. Kotlin
  `FormatTest` 4/4 + lint BUILD SUCCESSFUL. APK 14,598,295 B, arm64-v8a only,
  `libtg_ffi.so` 785,704 B, zipalign OK, apksigner v2 Verifies.
  Log: `reports/49075172406.md`.
- Earlier green runs: `49072796394` (chunk/manifest), `49068922421`
  (key hierarchy), `49036539129` (F2 SP-3), `49033488092` (SP-4),
  `49027005984` (SP-1/SP-2).
