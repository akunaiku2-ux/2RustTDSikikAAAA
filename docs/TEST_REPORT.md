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

- Run: https://github.com/akunaiku2-ux/2RustTDSikikAAAA/actions/runs/49088911309
- Run ID: `49088911309`
- Commit: `32c72ffefe041374484c0f9218fe7f7540fb4677`
- Conclusion: `success` (verify, rust-supply-chain, android-debug, apk-verify, report)

## Rust results

| Crate | Tests | Result | Time |
| --- | --- | --- | --- |
| `tg-chunk` | 22 | ok | 0.00 s |
| `tg-core-keys` | 23 | ok | 8.37 s |
| `tg-core-types` | 15 | ok | 0.00 s |
| `tg-crypto` | 27 | ok | 8.46 s |
| `tg-index` | 41 | ok | 0.01 s |
| `tg-pool` | 8 | ok | 0.00 s |
| `tg-server` | 23 | ok | 0.54 s |
| `tg-store` | 30 | ok | 0.02 s |
| `tg-stream` | 18 | ok | 0.00 s |
| `tg-sync` | 13 | ok | 0.00 s |
| `tg-telegram` | 13 | ok | 0.00 s |
| `tg-transfer` | 21 | ok | 0.00 s |
| `tg-ffi` | 11 | ok | 0.00 s |
| `uniffi-bindgen` | 0 | ok | — |
| **total** | **265** | | |

Run `49117634656`, commit `ad67b8d28113d77ac3c004aca3a8e750d20fdd92`;
`verify`/`android-debug`/`apk-verify`/`rust-supply-chain` all `success`
(the `report` job failed, so no per-run log for this run).

Previous full run `49115594480` (commit
`3fadb92b3f98a10038f65e7b7f6758c002bd82ca`), log `reports/49115594480.md`:
`tg-chunk` 22, `tg-core-keys` 23 (8.10 s), `tg-core-types` 15, `tg-crypto` 27
(8.41 s), `tg-ffi` 8, `tg-index` 41 (0.01 s), `tg-pool` 8, `tg-server` 23
(0.60 s), `tg-store` 30 (0.02 s), `tg-stream` 18, `tg-sync` 13, `tg-telegram`
13, `tg-transfer` 21 → **262**; since then `tg-ffi` +3 (outbox bridge) and
Kotlin `DriveUiStateTest` +1 → **265** Rust + 22 Kotlin.

## Kotlin results

| Suite | Tests | Result |
| --- | --- | --- |
| `FormatTest` | 5 | ok |
| `DriveUiStateTest` | 5 | ok |
| `StoredFileMapperTest` | 5 | ok |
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
| `49038939870`/`49039582751` | `--locked` rejected a stale `Cargo.lock`; unused-dep warnings | CI now refreshes the lockfile before the `--locked` steps |
| `49066590853` | `Zeroizing` deref in `as_slice`; `[u8]::as_slice` unstable | `self.0.as_slice()`; pass `&[u8]` to `Payload::msg` |
| `49066859078` | `Result<DerivedKey,_>` not `Debug`/`PartialEq` in tests | redacted `Debug`; assert on `.err()` |
| `49067560043` | wrap cipher used a 12-byte nonce with XChaCha20-Poly1305 | `NONCE_LEN = 24`, `WRAP_HEADER_LEN = 2 + NONCE_LEN` |
| `49069869124`/`49070204082` | `plan_parts`/`plan_chunks` built `u32` indices from `u64` counters | checked `u32::try_from`, `ChunkError::TooManyParts`/`TooManyChunks` |
| `49070776515` | clippy `assert_eq!` on a bool | `assert!(!...)` |
| `49071379757` | test expectations hard-coded tiny chunk counts | compute `MAX_PART.div_ceil(MTPROTO_CHUNK_SIZE)` |
| `49072027983` | `android-debug` failed to resolve the Kotlin compose plugin marker (transient) | Gradle steps retry up to 3× |
| `49073805547` | `(same, same)` bound twice in a match pattern (E0416) | `if from == to { return true }` + `matches!` |
| `49074039037` | clippy `assert_eq!` on a bool | `assert!(...)` |
| `49074613328` | `remove` deleted a running transfer and then reported an error | state checked before removal |
| `49075913748` | `tg_chunk::chunks_in_part` does not exist (it lives in `tg-transfer`) | inline expectation |
| `49076352724` | two stream tests asserted chunk starts as if they were request bounds | assert the intersection instead |
| `49077902245` | `FloodPolicy` derived `Eq` with an `f64` field | `PartialEq` only |
| `49078303149` | clippy: derivable `Default`, match-as-`matches!` | `#[derive(Default)]`, `matches!` |
| `49080284806` | rustfmt: 9 diffs in `tg-store` | reformatted (match arm, collect chain, long signature, tuple closure) |
| `49080666085` | bundled SQLite needs a C compiler for `aarch64-unknown-linux-gnu` | `verify` installs `gcc-aarch64-linux-gnu` |
| `49082684372` | rustfmt: 6 diffs in `tg-index` | reformatted (`const fn new`, iterator chain, two `matches!`, two `replace_parts` calls) |
| `49083242540` | `i64` vs `usize` part-count comparison | `rows.len() as i64` |
| `49083638544` | clippy: `Report::new` without `Default` | `#[derive(Default)]` |
| `49085253205` | rustfmt: 16 diffs in `tg-server` | reformatted (import order, long `apply_headers` calls, `matches!` in tests, `io::Error` send) |
| `49085688165` | clippy: `io::Error::new(ErrorKind::Other, ..)` | `io::Error::other` |
| `49086072423` | rustfmt: the `io::Error::other` line | joined to one line |
| `49086511241` | 3 `tg-server` auth tests got 200 instead of 401 | the bearer check was only on `/health`; added to both file routes |
| `49088158996` | lint `NonObservableLocale`: `Locale.getDefault()` in a composable | read `LocalLocale.current.platformLocale` instead |

## Not tested

- Anything against the real Telegram API ([BELUM DIVERIFIKASI DI PERANGKAT]).
- No instrumented/AndroidTest tests.
- No fuzzing yet (`fuzz/` not created).
