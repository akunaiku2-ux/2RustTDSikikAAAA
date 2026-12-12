# TEST REPORT

Last updated: 2026-12-12.

## How tests are run

Everything runs in GitHub Actions; the sandbox has no Rust, JDK or Android SDK.

- `verify` (CI): `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace --locked`, `cargo check` for `x86_64-unknown-linux-gnu`
  and `aarch64-linux-android`, Kotlin `:app:testDebugUnitTest`, `:app:lintDebug`.
- `android-debug` (CI): `cargo ndk -t arm64-v8a`, UniFFI Kotlin bindings,
  `assembleDebug`, JVM tests, lint, upload APK.
- `apk-verify` (CI): ABI check, zipalign, apksigner, secret scan.
- `rust-supply-chain` (CI): `cargo deny check`, `cargo audit`.

## Latest green run

- Run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49036539129
- Run ID: `49036539129`
- Commit: `c3767cd36193e7c7774d4fcef599b62b1727a1f3`
- Conclusion: `success` (verify, rust-supply-chain, android-debug, apk-verify)

## Rust results

| Crate | Tests | Result | Time |
| --- | --- | --- | --- |
| `tg-core-types` | 15 | ok | 0.00 s |
| `tg-crypto` | 16 | ok | 7.47 s |
| `tg-pool` | 8 | ok | 0.00 s |
| `tg-sync` | 13 | ok | 0.00 s |
| `tg-ffi` | 0 | ok | — |
| `uniffi-bindgen` | 0 | ok | — |
| **total** | **52** | | |

## Kotlin results

| Suite | Tests | Result |
| --- | --- | --- |
| `FormatTest` | 4 | ok |
| `:app:lintDebug` | — | BUILD SUCCESSFUL |

## APK verification (run `49020301867`)

| Check | Result |
| --- | --- |
| ABIs present | `arm64-v8a` only |
| `lib/arm64-v8a/libtg_ffi.so` | 544,864 B |
| APK size | 14,341,071 B |
| zipalign | Verification successful |
| apksigner | Verifies (v2 scheme) |
| secret scan | no obvious secrets |

## Failures found and fixed in this phase

| Run | Failure | Fix |
| --- | --- | --- |
| `49012365794` | `cargo deny`: `uniffi-bindgen` unlicensed | added `license.workspace = true` |
| `49012365794` | Kotlin `Unresolved reference 'uniffi'` | generate bindings before Kotlin in `verify`/`android-debug` |
| `49013224244` | Gradle dependency verification: 6 BOM/`.module` artifacts | regenerate metadata from a cold cache |
| `49014856862` | same, `aapt2` detached config | fetch published `aapt2` SHA-256 in bootstrap |
| `49018331174` | `FormatTest` expected `1024.0 TB` | units now reach PB; test asserts real output |
| `49029884585` | `--locked` refused: lockfile stale | bootstrap runs `cargo generate-lockfile && cargo update --workspace` |
| `49030608916` | `allow(unsafe_code)` vs workspace `forbid` | `deny` in `tg-ffi`, `forbid` in pure crates |
| `49032046343`/`49032771718` | `aead` 0.6 nonce type / `?` type mismatch | `XNonce::try_from(...)` behind `&` |
| `49035781545` | missing docs on `RangeSelection::Partial` fields | documented |

## Not tested

- Anything against the real Telegram API ([BELUM DIVERIFIKASI DI PERANGKAT]).
- No instrumented/AndroidTest tests.
- No fuzzing yet (`fuzz/` not created).
