# CI architecture

All builds run in GitHub Actions (the sandbox has no Rust/JDK/Gradle). Every
third-party action is pinned to a full commit SHA.

## Workflows

| File | Trigger | Jobs |
| --- | --- | --- |
| `ci.yml` | push to `main`/`dev`, PR to `main`, manual | `changes`, `verify`, `rust-supply-chain`, `android-debug`, `android-release`, `apk-verify`, `report` |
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
  tests. Path-filtered through `dorny/paths-filter`. Runs on pull requests and
  on working branches; a push to `main` builds the release APK instead.
- **android-release** — the same Rust/bindings pipeline followed by
  `gradle :app:assembleRelease`. R8, resource shrinking and the release
  manifest are only exercised here, so it runs on pushes to `main` and on
  manual dispatch, never on pull requests.
- **apk-verify** — takes whichever APK the run produced (`apk-debug` or
  `apk-release`), asserts it contains only `arm64-v8a`, passes
  `zipalign -c -P 16 -v 4` and `apksigner verify`, reports size, scans for
  obvious secrets.
- **report** — concatenates job log tails into `reports/<run_id>.md`, uploads
  it, and commits it to the session branch (push and manual-dispatch events).

## Efficiency rules

- `concurrency` cancels superseded runs; every job has `timeout-minutes`.
- `ci.yml` runs on push to the main branches (`main`, `dev`) and on PRs to
  `main`, so a branch push and its PR run can never both start. Its group is
  `ci-${{ github.workflow }}-${{ github.ref }}`; for a PR `github.ref` is
  `refs/pull/<number>/merge`, stable across pushes, so a new commit cancels the
  run it supersedes. The other workflows key on `github.workflow` +
  `github.ref` too.
- `bootstrap-locks.yml` keeps its own push filter (`main`, `dev`, `agent/**`,
  `arena/**`) because it has no `pull_request` trigger and therefore cannot
  produce a duplicate run; it is what keeps `Cargo.lock` and the Gradle
  verification metadata current on the working branches.
- `Swatinem/rust-cache@v2` warms `~/.cargo` and `target/` in every job that
  builds Rust; `gradle/actions/setup-gradle` (inside `android-toolchain`) owns
  the Gradle cache. `bootstrap-locks` disables the Gradle cache on purpose so
  verification metadata is generated from a cold resolve.
- `android-debug`/`android-release`/`apk-verify` only run when Android/Rust
  paths change.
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
