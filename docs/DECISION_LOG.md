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
