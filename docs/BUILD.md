# Build

## CI (the normal path)

```bash
git push origin arena/4b26ca9c-2rusttdsikikaaaa
gh run list --repo akunaiku2-ux/2RustTDSikikAAAA --limit 5
gh run view <run-id>
```

The debug APK is the `apk-debug` artifact of the `android-debug` job.

## Local (requires Rust + JDK 21 + Android SDK)

```bash
# Rust core checks
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# Android arm64-v8a cdylib
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build -p tg-ffi

# Kotlin bindings (needs the .so from the previous step)
cargo run -p uniffi-bindgen -- generate \
  target/aarch64-linux-android/debug/libtg_ffi.so \
  --language kotlin \
  --out-dir android/app/build/generated/uniffi/kotlin

# Build the APK
cd android && gradle :app:assembleDebug
```

`android/gradlew` is committed by `bootstrap-locks.yml`; until then use a
locally installed Gradle 9.9.3.

## Release

```bash
git tag v0.1.0 && git push origin v0.1.0
```

`release.yml` builds, verifies, signs (user keystore if configured, otherwise
debug key with a "TIDAK UNTUK PEMBARUAN" label), and publishes a GitHub release
with the APK and `SHA256SUMS`.
