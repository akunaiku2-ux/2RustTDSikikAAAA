# CI architecture

All builds run in GitHub Actions (the sandbox has no Rust/JDK/Gradle). Every
third-party action is pinned to a full commit SHA.

## Workflows

| File | Trigger | Jobs |
| --- | --- | --- |
| `ci.yml` | push to `main`/`dev`/`agent/**`/`arena/**`, PR to `main`, manual | `changes`, `verify`, `rust-supply-chain`, `android-debug`, `apk-verify`, `report` |
| `bootstrap-locks.yml` | push touching manifests, manual | `locks` (commits `Cargo.lock`, Gradle wrapper, verification metadata) |
| `ref-inventory.yml` | manual | shallow-clones reference repos on the runner, uploads metadata only |
| `code-audit.yml` | manual | runs the audit tool package, uploads summary |
| `integration-telegram.yml` | manual, environment `tg-integration` | real-Telegram tests with secrets; never on PRs |
| `nightly.yml` | schedule, manual | `cargo audit`, short fuzz run, size report |
| `release.yml` | tag `v*.*.*` | release build, verify, checksums, GitHub release |

## `ci.yml` jobs

- **verify** — `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -D warnings`, `cargo test --workspace --locked`, `cargo check` for
  `aarch64-unknown-linux-gnu` and `aarch64-linux-android`, plus
  `gradle :app:testDebugUnitTest :app:lintDebug`.
- **rust-supply-chain** — `cargo deny check` (licenses/bans/advisories) and
  `cargo audit`.
- **android-debug** — `cargo ndk -t arm64-v8a` builds `libtg_ffi.so`, UniFFI
  generates Kotlin bindings, Gradle assembles the debug APK, then lint + JVM
  tests. Path-filtered through `dorny/paths-filter`.
- **apk-verify** — asserts the APK contains only `arm64-v8a`, passes
  `zipalign -c -P 16 -v 4` and `apksigner verify`, reports size, scans for
  obvious secrets.
- **report** — concatenates job log tails into `reports/<run_id>.md`, uploads
  it, and commits it to the session branch (push events only).

## Efficiency rules

- `concurrency` cancels superseded runs; every job has `timeout-minutes`.
- Rust and Gradle caches keyed on the lockfiles.
- `android-debug`/`apk-verify` only run when Android/Rust paths change.
- Job logs are uploaded as artifacts and folded into `reports/` because the
  sandbox cannot download raw logs.

## Security

- Top-level `permissions: contents: read`; only the report/bootstrap jobs
  elevate to `contents: write`.
- Checkout uses `persist-credentials: false` everywhere except the two jobs
  that push.
- `pull_request` (not `pull_request_target`, not `workflow_run`) is used, so
  fork PRs get no secrets.
- No `curl | sh`; no downloaded binary without a pinned tool version.
