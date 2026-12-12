# STATUS

Last updated: 2026-12-12.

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

## Phase checklist

- [x] F0 skeleton, CI, APK
- [x] F1 REA of the five reference repositories (clean-room; licences recorded)
- [ ] F2 spikes (bot pool / flood, sync_state, streaming, encryption envelope)
- [ ] F3 core crates
- [ ] F4 UI
- [ ] F5 device measurements
- [ ] F6 performance
- [ ] F7 integration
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
