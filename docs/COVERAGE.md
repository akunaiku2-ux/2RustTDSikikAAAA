# COVERAGE

Last updated: 2026-12-12 (F3: key hierarchy crate).

## Rust unit tests (JVM-side tests are in the Android section)

Run: `cargo test --workspace --locked` in CI `verify`.

| Crate | Tests | What they cover |
| --- | --- | --- |
| `tg-core-types` | 15 | `ByteSize` display/default, RFC 9110 range selection (open-ended, bounded, clamped end, suffix, unsatisfiable, zero size, reversed, multipart fallback, malformed fallback, `Content-Range`) |
| `tg-crypto` | 16 | empty/small/multi-chunk round trips, header MAC, wrong key, tampered ciphertext, tampered header, bad magic, truncation, single-chunk seek, multi-chunk seek, zero chunk size, key length, generated keys differ, ciphertext ≠ plaintext |
| `tg-core-keys` | 14 | HKDF purpose separation, key wrap/unwrap round trip, wrong content key, tampered wrap, truncated wrap, unknown version/suite, backup round trip + fresh salt, wrong passphrase, tampered backup, truncated backup, salt-sensitive derivation, part-size ceiling |
| `tg-pool` | 8 | least-loaded selection, rotation on ties, eligibility filter, reservation/release, saturation, upload/download independence, empty pool |
| `tg-sync` | 13 | all eight `Status` values, folder-before-file ordering, upload-before-download ordering, mass-delete guard, conflict never auto-resolved |
| `tg-ffi` | 0 | UniFFI bridge only; exercised through the Android UI |
| **total** | **66** | |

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

- Run `49068922421` (commit `f427d129859b33c42fe53b06ac13a2bedaf76aca`),
  conclusion `success`: `tg-core-keys` 14/14 (14.82 s), `tg-core-types` 15/15,
  `tg-crypto` 16/16 (14.18 s), `tg-pool` 8/8, `tg-sync` 13/13 → **66 Rust
  tests**. Kotlin `FormatTest` 4/4 + lint BUILD SUCCESSFUL. APK 14,550,191 B,
  arm64-v8a only, `libtg_ffi.so` 737,600 B, zipalign OK, apksigner v2 Verifies.
  Log: `reports/49068922421.md`.
- Earlier green runs: `49036539129` (F2 SP-3), `49033488092` (SP-4),
  `49027005984` (SP-1/SP-2).
