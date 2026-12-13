# Decision log

One line per decision: context → choice → reason → evidence.

| Date | Context | Decision | Reason | Evidence |
| --- | --- | --- | --- | --- |
| 2026-12-12 | Project license | Keep MIT (repo already MIT) | Permissive, no churn; `cargo-deny` allow-list covers deps | `LICENSE` |
| 2026-12-12 | `unsafe_code` lint | `#![forbid(unsafe_code)]` in pure crates; `tg-ffi` exempt | UniFFI scaffolding requires unsafe FFI glue | `crates/tg-ffi/src/lib.rs` |
| 2026-12-12 | Panic strategy | Keep unwind (no `panic=abort`) | UniFFI catches panics across FFI; abort would kill the process | `Cargo.toml` release profile |
| 2026-12-12 | compileSdk / targetSdk | compileSdk 37.1, targetSdk 37, minSdk 26 | Compose BOM 2026.12.00 (Compose 1.13.1) requires 37.1 | `android/app/build.gradle.kts` |
| 2026-12-12 | Gradle invocation | CI uses `gradle` from `gradle/actions/setup-gradle`; wrapper committed by `bootstrap-locks` | Sandbox cannot download the wrapper jar; `services.gradle.org` blocked | `bootstrap-locks.yml` |
| 2026-12-12 | CI log access | `report` job commits `reports/<run_id>.md` to the session branch | `results-receiver`/`objects.githubusercontent.com` blocked in sandbox | run `49009882864` report job |
| 2026-12-12 | NDK | `ndk;27.2.12479018` | Stable r27b, works with `cargo-ndk` 4.1.2 | `.github/actions/android-toolchain/action.yml` |
| 2026-12-12 | NDK (corrected) | `ndk;28.2.13676358` | AGP 9.0.1 lists NDK 28.2.13676358 as its tested NDK | AGP 9 release notes |
| 2026-12-12 | Kotlin plugin | AGP 9 built-in Kotlin; only `org.jetbrains.kotlin.plugin.compose` applied; `org.jetbrains.kotlin.android` removed | Applying KGP on top of AGP 9 conflicts; built-in Kotlin is the supported path | `android/gradle/libs.versions.toml` |
| 2026-12-12 | `crates/uniffi-bindgen` licence | Added `license.workspace = true` (MIT) | `cargo deny check` failed: crate was unlicensed | run `49012365794` |
| 2026-12-12 | UniFFI bindings in CI | `cargo build -p tg-ffi` then `cargo run -p uniffi-bindgen generate … --language kotlin` before any Gradle task, in `verify`, `android-debug` and `bootstrap-locks` | Kotlin compiled before the bindings existed → `Unresolved reference 'uniffi'` | runs `49012365794`, `49013224244` |
| 2026-12-12 | Gradle dependency verification | Regenerate metadata from a **cold** cache and build the real tasks; fetch `aapt2` checksums directly from `dl.google.com` | `--write-verification-metadata` cannot see AGP's *detached* configurations, and a warm cache hides BOM/`.module` metadata | run `49020301867` (green) |
| 2026-12-12 | F1 reference licences | `teldrive` unlicensed, `telegrive`/`CloudGallery`/`Telegram-Drive` GPL-3.0, only `TeleDrive` Apache-2.0 → clean-room for four of five | Avoid copying GPL/unlicensed code | `docs/LICENSE-NOTES.md` |
| 2026-12-12 | Encryption format | Own chunked XChaCha20-Poly1305 envelope; **no TDENC2** read/write | Adopting TDENC2 is a plan §23 approval item | `docs/ENCRYPTION_SPEC.md` |
| 2026-12-12 | Part size | Keep 1.9 GB per part (INTI 13.1) even though `teldrive` uses 512 MiB | Fewer messages per file, fewer Telegram round trips; still under the 2 GB object limit | `docs/rea/REA-SYNTHESIS.md` |
| 2026-12-12 | `Format.bytes` unit range | Units go to PB; `Long.MAX_VALUE` → `8192.0 PB` | A capped TB display was wrong for exabyte-scale values | `FormatTest.kt` |
| 2026-12-12 | Workspace lint level | `missing_docs = "warn"` workspace-wide, `unsafe_code` per crate (`deny` in `tg-ffi`, `forbid` in pure crates) | `forbid` cannot be relaxed by an inner `allow`, which broke `tg-ffi` | run `49030608916` |
| 2026-12-12 | `aead` nonce construction | `XNonce::try_from(&[u8])` + `&`, not the deprecated `from_slice` | `aead` 0.6 replaced `from_slice` with `TryFrom` | run `49032046343` |
| 2026-12-12 | Crypto deps | `chacha20poly1305` 0.11 + `sha2` 0.11 + `rand` 0.9 + `zeroize`; `hkdf` dropped from SP-4 (only needed for the Keystore wrap, F3) | CI warns on unused workspace/dep entries | run `49029884585` |
| 2026-12-12 | Wrap cipher suite | XChaCha20-Poly1305 with a 24-byte random nonce for file-key wrap and the master-key backup | AES-256-GCM would have been fine but the app already ships XChaCha20-Poly1305, so one cipher keeps the APK and the audit surface smaller | `crates/tg-core-keys/src/lib.rs`; run `49068922421` |
| 2026-12-12 | Argon2id parameters | 64 MiB / t=3 / p=1, salt 16 B | Spec [HIPOTESIS] values; measured ≈1 s per derivation on a CI vCPU, revisited in F5 | `docs/PERFORMANCE.md` |
| 2026-12-12 | Key hierarchy API | `tg-core-keys` is pure: the caller supplies the unwrapped master key; no Keystore, no storage, no network | Keeps the hierarchy unit-testable and puts the platform boundary in one Kotlin class | `crates/tg-core-keys/src/lib.rs` |
| 2026-12-12 | Flood backoff | A `FLOOD_WAIT_X` value replaces the exponential backoff; other failures double from 1 s, capped at 300 s, with up to 20 % jitter | Telegram states the required wait, so honouring it exactly is both correct and fastest; the cap prevents an unbounded retry loop | `crates/tg-telegram/src/lib.rs`; run `49079141163` |
| 2026-12-12 | `tg-telegram` scope | Policy only (flood, login); the `grammers` transport waits for F7 | No network, account or secret is needed to prove the policy, and F7 is gated on real credentials anyway | `crates/tg-telegram/src/lib.rs` |
| 2026-12-12 | Stream read granularity | Read whole chunks, send only the intersection with the request | Chunks are the storage unit, so a seek never forces a partial-chunk read; the send slice keeps `Content-Length` exact | `crates/tg-stream/src/lib.rs`; run `49076817679` |
| 2026-12-12 | Range planner scope | `tg-stream` is the pure Range→read decision; the HTTP server lands in F4 | Keeps RFC 9110 behaviour unit-testable without binding a port | `crates/tg-stream/src/lib.rs` |
| 2026-12-12 | Transfer progress model | Per-part chunk counters, not per-part byte offsets | A chunk is the only unit Telegram acknowledges, so counting them makes resume exact and avoids re-reading a partial part; `done_bytes` derives the byte count for the UI | `crates/tg-transfer/src/lib.rs`; run `49075172406` |
| 2026-12-12 | Concurrency limits | 3 simultaneous uploads and 3 simultaneous downloads by default | Matches the reference apps' small worker counts; the pool/spike SP-1 already assumes a handful of connections | `crates/tg-transfer/src/lib.rs` |
| 2026-12-12 | Queue removal | `remove` refuses a running transfer instead of silently dropping its slot | A failed remove must not free a slot the caller still thinks is busy | run `49074613328` |
| 2026-12-12 | Part/chunk layout | Parts of at most `ByteSize::MAX_PART` (1.9 GB) planned by `tg-chunk`; MTProto chunks of 512 KiB inside a part; a zero-byte file is one empty part/chunk | Matches the F1 decision (part 1.9 GB, MTProto 512 KiB) and keeps a zero-byte file representable | run `49072796394` |
| 2026-12-12 | Manifest format | JSON, versioned (`MANIFEST_VERSION = 1`), with the whole-file SHA-256 plus per-part size/SHA-256; parsed manifests are always validated | JSON is debuggable and needs no extra dependency; validation refuses gaps, short part lists and oversized parts | `crates/tg-chunk/src/lib.rs` |
| 2026-12-12 | CI Gradle retries | Each Gradle invocation retries up to 3× with a 20 s backoff | A fresh runner downloads the plugin marker every run; one transient fetch failure failed `android-debug` | runs `49072027983` (fail) → `49072796394` (green) |
| 2026-12-12 | CI lockfile | Every job refreshes `Cargo.lock` before its `--locked` steps | A new crate/dependency otherwise fails `--locked` until `bootstrap-locks` happens to run | run `49039582751` |
| 2026-12-12 | F2 spike scope | All four spikes are **pure, dependency-light** modules with unit tests; no Telegram I/O until F3 | Keeps CI fast and the policy provable without a network | `docs/COVERAGE.md` |
