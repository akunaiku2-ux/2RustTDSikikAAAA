# Test report

Verification levels: `[HOST]`, `[LINTAS-TARGET]`, `[EMULATOR]`,
`[PERANGKAT NYATA]`, `[BELUM DIVERIFIKASI]`.

## F0 (skeleton)

| Area | Level | Evidence |
| --- | --- | --- |
| Rust unit tests (`cargo test --workspace`) | `[HOST]` | CI `verify` job |
| `cargo clippy -D warnings` | `[HOST]` | CI `verify` job |
| `cargo fmt --check` | `[HOST]` | CI `verify` job |
| `cargo check --target aarch64-unknown-linux-gnu` | `[LINTAS-TARGET]` | CI `verify` job |
| `cargo check --target aarch64-linux-android` | `[LINTAS-TARGET]` | CI `verify` job |
| Kotlin JVM unit tests | `[HOST]` | CI `verify` / `android-debug` |
| Android lint | `[HOST]` | CI `verify` / `android-debug` |
| arm64-v8a debug APK assembles | `[HOST]` | CI `android-debug` |
| APK ABI / zipalign / apksigner / secret scan | `[HOST]` | CI `apk-verify` |
| FFI round-trip on a device | `[BELUM DIVERIFIKASI]` | — |
| Real Telegram login/upload/download | `[BELUM DIVERIFIKASI]` | needs owner credentials |

## User journey coverage (planned, INTI 21.4)

`login → choose channel → upload → download → stream → force-stop → restore queue`
is exercised by the integration suite once `tg-telegram` exists.

## Device tests (planned)

See `docs/DEVICE_TEST_PLAN.md`. Until then every device-level claim is
`[BELUM DIVERIFIKASI DI PERANGKAT]`.
