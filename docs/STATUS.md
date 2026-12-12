# STATUS

Last updated: 2026-12-12 (F0).

## Phase: F0 — Lingkungan & rangka awal

| Item | Status | Evidence |
| --- | --- | --- |
| Repo skeleton (Rust workspace + Android app + docs) | done | commit `c5efa92` |
| UniFFI bridge `tg-ffi` → Kotlin | written, pending CI | `crates/tg-ffi`, `android/app` |
| CI `ci.yml` (verify, supply-chain, android-debug, apk-verify, report) | iterating to green | latest run `49011314454` |
| `bootstrap-locks.yml` | iterating to green | run `49009882780` failed at Gradle wrapper (log capture added) |
| Empty arm64-v8a debug APK from CI | pending | — |
| docs (capabilities, setup, signing, toolchain, build, architecture) | in progress | this file |

## Blocked / open

- Raw CI logs and artifacts cannot be downloaded from the sandbox (network
  allowlist). Workaround: `reports/<run_id>.md` committed by the `report` job.
- Release signing secrets are not configured; release builds are debug-keyed
  and labelled "TIDAK UNTUK PEMBARUAN".

## Next

1. Get `ci.yml` green for the skeleton and download the debug APK.
2. Run `bootstrap-locks.yml` to commit `Cargo.lock` + Gradle wrapper.
3. F1: reverse-engineer the five reference repos → `docs/rea/*` + `SYNTHESIS.md`.
