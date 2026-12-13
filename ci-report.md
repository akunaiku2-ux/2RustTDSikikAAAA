# CI report run 49157104707

- commit: `2934278e8eb0cc9bad221f79b279ca9d98884e19`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: success
- android-debug: failure
- apk-verify: skipped

## Failing steps
```
## verify (rust + kotlin jvm)
  - Format
## android-debug (arm64-v8a)
  - Assemble debug APK
```

## Test result lines
```
```

## ci-logs-android/assemble.log
```
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797192441002.json

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/build.gradle.kts' line: 1

* What went wrong:
Plugin [id: 'org.jetbrains.kotlin.plugin.compose', version: '2.4.21', apply: false] was not found in any of the following sources:

- Gradle Core Plugins (plugin is not in 'org.gradle' namespace)
- Included Builds (No included builds contain this plugin)
- Plugin Repositories (could not resolve plugin artifact 'org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.4.21')
  Searched in the following repositories:
    Google
    MavenRepo
    Gradle Central Plugin Repository

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 3s
```

## ci-logs-android/cargo-ndk.log
```
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m inout v0.2.6
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m crypto-common v0.2.2
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m fallible-streaming-iterator v0.1.9
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m phc v0.6.1
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m cipher v0.5.2
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m heck v0.5.0
[1m[92m  Downloaded[0m pkg-config v0.3.34
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m cpufeatures v0.3.2
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m rand_core v0.9.5
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m vcpkg v0.2.15
[1m[92m  Downloaded[0m zerocopy v0.8.66
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m rand_core v0.10.1
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m ppv-lite86 v0.2.21
[1m[92m  Downloaded[0m find-msvc-tools v0.1.18
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m blake2 v0.11.0
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m termcolor v1.4.1
[1m[92m  Downloaded[0m chacha20poly1305 v0.11.0
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m foldhash v0.2.0
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m poly1305 v0.9.1
[1m[92m  Downloaded[0m shlex v2.0.1
[1m[92m  Downloaded[0m aead v0.6.1
[1m[92m  Downloaded[0m digest v0.11.3
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m const-oid v0.10.3
[1m[92m  Downloaded[0m fallible-iterator v0.3.0
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m hybrid-array v0.4.16
[1m[92m  Downloaded[0m hashlink v0.12.3
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m smallvec v1.16.6
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m hmac v0.13.0
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m rand_chacha v0.9.0
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m sha2 v0.11.3
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m ctutils v0.4.9
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m getrandom v0.3.4
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m rand v0.9.5
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m cc v1.14.0
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m rusqlite v0.44.0
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m libsqlite3-sys v0.41.0
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m cfg-if v1.0.5
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m rand_core v0.10.1
[1m[92m   Compiling[0m typenum v1.20.1
[1m[92m   Compiling[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m cmov v0.5.4
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m ctutils v0.4.9
[1m[92m   Compiling[0m crypto-common v0.2.2
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m block-buffer v0.12.2
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m const-oid v0.10.3
[1m[92m   Compiling[0m digest v0.11.3
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m foldhash v0.2.0
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m shlex v2.0.1
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m find-msvc-tools v0.1.18
[1m[92m   Compiling[0m cc v1.14.0
[1m[92m   Compiling[0m inout v0.2.6
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m pkg-config v0.3.34
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m vcpkg v0.2.15
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m libsqlite3-sys v0.41.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m rand_core v0.9.5
[1m[92m   Compiling[0m sha2 v0.11.3
[1m[92m   Compiling[0m cipher v0.5.2
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m universal-hash v0.6.1
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m ppv-lite86 v0.2.21
[1m[92m   Compiling[0m rand_chacha v0.9.0
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m poly1305 v0.9.1
[1m[92m   Compiling[0m chacha20 v0.10.2
[1m[92m   Compiling[0m aead v0.6.1
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m hashlink v0.12.3
[1m[92m   Compiling[0m blake2 v0.11.0
[1m[92m   Compiling[0m hmac v0.13.0
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m fallible-iterator v0.3.0
[1m[92m   Compiling[0m base64ct v1.8.3
[1m[92m   Compiling[0m smallvec v1.16.6
[1m[92m   Compiling[0m fallible-streaming-iterator v0.1.9
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m argon2 v0.6.0
[1m[92m   Compiling[0m hkdf v0.13.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m chacha20poly1305 v0.11.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m rand v0.9.5
[1m[92m   Compiling[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m zeroize v1.9.2
[1m[92m   Compiling[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m   Compiling[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m rusqlite v0.44.0
[1m[92m   Compiling[0m tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 27.19s
     Copying libraries to /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/jniLibs
```

## ci-logs-android/uniffi.log
```
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m strsim v0.11.1
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m minimal-lexical v0.2.1
[1m[92m   Compiling[0m nom v7.1.3
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m termcolor v1.4.1
[1m[92m   Compiling[0m smawk v0.3.3
[1m[92m   Compiling[0m unicode-width v0.2.3
[1m[92m   Compiling[0m scroll v0.12.0
[1m[92m   Compiling[0m codespan-reporting v0.13.1
[1m[92m   Compiling[0m textwrap v0.16.4
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m askama v0.16.1
[1m[92m   Compiling[0m goblin v0.8.2
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 30.13s
[1m[92m     Running[0m `target/debug/uniffi-bindgen generate target/aarch64-linux-android/debug/libtg_ffi.so --language kotlin --out-dir android/app/build/generated/uniffi/kotlin`
Code generation complete, formatting with ktlint (use --no-format to disable)
Warning: Unable to auto-format tg_ffi.kt using ktlint: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

## ci-logs-supply-chain/audit.log
```
[0m[0m[1m[32m    Fetching[0m advisory database from `https://github.com/RustSec/advisory-db.git`
[0m[0m[1m[32m      Loaded[0m 1641 security advisories (from /home/runner/.cargo/advisory-db)
[0m[0m[1m[32m    Updating[0m crates.io index
[0m[0m[1m[32m    Scanning[0m Cargo.lock for vulnerabilities (265 crate dependencies)
[0m[0m[1m[33mCrate:    [0m basic-toml
[0m[0m[1m[33mVersion:  [0m 0.1.10
[0m[0m[1m[33mWarning:  [0m unmaintained
[0m[0m[1m[33mTitle:    [0m `basic-toml` is unmaintained
[0m[0m[1m[33mDate:     [0m 2026-09-26
[0m[0m[1m[33mID:       [0m RUSTSEC-2026-0374
[0m[0m[1m[33mURL:      [0m https://rustsec.org/advisories/RUSTSEC-2026-0374
[0m[0m[1m[31mSolution: [0m No fixed upgrade is available!

[0m[0m[1m[33mCrate:    [0m chrono
[0m[0m[1m[33mVersion:  [0m 0.4.46
[0m[0m[1m[33mWarning:  [0m unmaintained
[0m[0m[1m[33mTitle:    [0m chrono is unmaintained
[0m[0m[1m[33mDate:     [0m 2026-09-14
[0m[0m[1m[33mID:       [0m RUSTSEC-2026-0543
[0m[0m[1m[33mURL:      [0m https://rustsec.org/advisories/RUSTSEC-2026-0543
[0m[0m[1m[31mSolution: [0m No fixed upgrade is available!

[0m[0m[1m[33mwarning:[0m 2 allowed warnings found
```

## ci-logs-supply-chain/deny.log
```
      │   │       │       └── tg-ffi v0.1.0 (*)
      │   │       ├── tg-core-keys v0.1.0 (*)
      │   │       └── tg-crypto v0.1.0 (*)
      │   └── universal-hash v0.6.1
      │       └── poly1305 v0.9.1
      │           └── chacha20poly1305 v0.11.0 (*)
      └── getrandom v0.4.4
          ├── crypto-common v0.2.2 (*)
          └── tempfile v3.27.0
              ├── uniffi_bindgen v0.33.0
              │   └── uniffi v0.33.0
              │       ├── tg-ffi v0.1.0 (*)
              │       └── uniffi-bindgen v0.1.0
              └── uniffi_pipeline v0.33.0
                  ├── uniffi v0.33.0 (*)
                  ├── uniffi_bindgen v0.33.0 (*)
                  └── uniffi_meta v0.33.0
                      ├── uniffi_bindgen v0.33.0 (*)
                      ├── uniffi_macros v0.33.0
                      │   └── uniffi v0.33.0 (*)
                      ├── uniffi_parse_rs v0.33.0
                      │   └── uniffi_bindgen v0.33.0 (*)
                      └── uniffi_udl v0.33.0
                          └── uniffi_bindgen v0.33.0 (*)

[0m[1m[38;5;11mwarning[duplicate][0m[1m: found 2 duplicate entries for crate 'sha2'[0m
    [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:171:1
    [0m[36m│[0m  
[0m[36m171[0m [0m[36m│[0m [0m[33m╭[0m [0m[33msha2 0.10.9 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m172[0m [0m[36m│[0m [0m[33m│[0m [0m[33msha2 0.11.3 registry+https://github.com/rust-lang/crates.io-index[0m
    [0m[36m│[0m [0m[33m╰[0m[0m[33m─────────────────────────────────────────────────────────────────┘ lock entries[0m
    [0m[36m│[0m  
    [0m[36m├[0m sha2 v0.10.9
      └── grammers-crypto v0.8.0
          ├── grammers-client v0.8.0
          │   └── tg-telegram v0.1.0
          ├── grammers-mtproto v0.8.0
          │   └── grammers-mtsender v0.8.0
          │       ├── grammers-client v0.8.0 (*)
          │       └── tg-telegram v0.1.0 (*)
          └── grammers-mtsender v0.8.0 (*)
    [0m[36m├[0m sha2 v0.11.3
      ├── tg-chunk v0.1.0
      │   ├── tg-ffi v0.1.0
      │   ├── tg-index v0.1.0
      │   │   └── tg-sync v0.1.0
      │   ├── tg-server v0.1.0
      │   ├── tg-stream v0.1.0
      │   │   └── tg-server v0.1.0 (*)
      │   ├── tg-sync v0.1.0 (*)
      │   └── tg-transfer v0.1.0
      │       └── tg-ffi v0.1.0 (*)
      ├── tg-core-keys v0.1.0
      │   └── tg-ffi v0.1.0 (*)
      └── tg-crypto v0.1.0
          ├── tg-server v0.1.0 (*)
          └── tg-sync v0.1.0 (*)

[0m[1m[38;5;11mwarning[duplicate][0m[1m: found 2 duplicate entries for crate 'syn'[0m
    [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:185:1
    [0m[36m│[0m  
[0m[36m185[0m [0m[36m│[0m [0m[33m╭[0m [0m[33msyn 2.0.119 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m186[0m [0m[36m│[0m [0m[33m│[0m [0m[33msyn 3.0.10 registry+https://github.com/rust-lang/crates.io-index[0m
    [0m[36m│[0m [0m[33m╰[0m[0m[33m────────────────────────────────────────────────────────────────┘ lock entries[0m
    [0m[36m│[0m  
    [0m[36m├[0m syn v2.0.119
      ├── scroll_derive v0.12.1
      │   └── scroll v0.12.0
      │       └── goblin v0.8.2
      │           └── uniffi_bindgen v0.33.0
      │               └── uniffi v0.33.0
      │                   ├── tg-ffi v0.1.0
      │                   └── uniffi-bindgen v0.1.0
      ├── uniffi_internal_macros v0.33.0
      │   ├── uniffi_bindgen v0.33.0 (*)
      │   ├── uniffi_meta v0.33.0
      │   │   ├── uniffi_bindgen v0.33.0 (*)
      │   │   ├── uniffi_macros v0.33.0
      │   │   │   └── uniffi v0.33.0 (*)
      │   │   ├── uniffi_parse_rs v0.33.0
      │   │   │   └── uniffi_bindgen v0.33.0 (*)
      │   │   └── uniffi_udl v0.33.0
      │   │       └── uniffi_bindgen v0.33.0 (*)
      │   └── uniffi_pipeline v0.33.0
      │       ├── uniffi v0.33.0 (*)
      │       ├── uniffi_bindgen v0.33.0 (*)
      │       └── uniffi_meta v0.33.0 (*)
      ├── uniffi_macros v0.33.0 (*)
      ├── uniffi_parse_rs v0.33.0 (*)
      ├── windows-implement v0.60.2
      │   └── windows-core v0.62.2
      │       └── iana-time-zone v0.1.65
      │           └── chrono v0.4.46
      │               └── grammers-client v0.8.0
      │                   └── tg-telegram v0.1.0
      └── windows-interface v0.59.3
          └── windows-core v0.62.2 (*)
    [0m[36m├[0m syn v3.0.10
      ├── askama_derive v0.16.1
      │   └── askama_macros v0.16.1
      │       └── askama v0.16.1
      │           └── uniffi_bindgen v0.33.0
      │               └── uniffi v0.33.0
      │                   ├── tg-ffi v0.1.0
      │                   └── uniffi-bindgen v0.1.0
      ├── async-trait v0.1.92
      │   └── uniffi_core v0.33.0
      │       └── uniffi v0.33.0 (*)
      ├── clap_derive v4.6.9
      │   └── clap v4.6.10
      │       └── uniffi v0.33.0 (*)
      ├── serde_derive v1.0.230
      │   ├── askama_derive v0.16.1 (*)
      │   ├── askama_parser v0.16.1
      │   │   └── askama_derive v0.16.1 (*)
      │   └── serde v1.0.230
      │       ├── askama_derive v0.16.1 (*)
      │       ├── askama_parser v0.16.1 (*)
      │       ├── basic-toml v0.1.10
      │       │   └── askama_derive v0.16.1 (*)
      │       ├── cargo_metadata v0.23.1
      │       │   ├── uniffi v0.33.0 (*)
      │       │   └── uniffi_bindgen v0.33.0 (*)
      │       ├── serde_urlencoded v0.7.1
      │       │   └── axum v0.8.9
      │       │       └── tg-server v0.1.0
      │       ├── tg-chunk v0.1.0
      │       │   ├── tg-ffi v0.1.0 (*)
      │       │   ├── tg-index v0.1.0
      │       │   │   └── tg-sync v0.1.0
      │       │   ├── tg-server v0.1.0 (*)
      │       │   ├── tg-stream v0.1.0
      │       │   │   └── tg-server v0.1.0 (*)
      │       │   ├── tg-sync v0.1.0 (*)
      │       │   └── tg-transfer v0.1.0
      │       │       └── tg-ffi v0.1.0 (*)
      │       ├── uniffi_bindgen v0.33.0 (*)
      │       ├── uniffi_macros v0.33.0
      │       │   └── uniffi v0.33.0 (*)
      │       └── uniffi_parse_rs v0.33.0
      │           └── uniffi_bindgen v0.33.0 (*)
      ├── thiserror-impl v2.0.21
      │   └── thiserror v2.0.21
      │       ├── cargo_metadata v0.23.1 (*)
      │       ├── rsqlite-vfs v0.2.0
      │       │   └── sqlite-wasm-rs v0.7.0
      │       │       └── libsqlite3-sys v0.41.0
      │       │           └── rusqlite v0.44.0
      │       │               └── tg-store v0.1.0
      │       │                   ├── tg-ffi v0.1.0 (*)
      │       │                   ├── tg-index v0.1.0 (*)
      │       │                   └── tg-sync v0.1.0 (*)
      │       ├── tg-ffi v0.1.0 (*)
      │       ├── tg-server v0.1.0 (*)
      │       ├── tg-store v0.1.0 (*)
      │       ├── tg-sync v0.1.0 (*)
      │       ├── tg-telegram v0.1.0
      │       └── uniffi_parse_rs v0.33.0 (*)
      ├── tokio-macros v2.7.2
      │   └── tokio v1.54.2
      │       ├── axum v0.8.9 (*)
      │       ├── grammers-client v0.8.0
      │       │   └── tg-telegram v0.1.0 (*)
      │       ├── grammers-mtsender v0.8.0
      │       │   ├── grammers-client v0.8.0 (*)
      │       │   └── tg-telegram v0.1.0 (*)
      │       ├── hyper v1.13.1
      │       │   ├── axum v0.8.9 (*)
      │       │   └── hyper-util v0.1.22
      │       │       └── axum v0.8.9 (*)
      │       ├── hyper-util v0.1.22 (*)
      │       ├── tg-server v0.1.0 (*)
      │       ├── tg-telegram v0.1.0 (*)
      │       ├── tokio-stream v0.1.19
      │       │   └── tg-server v0.1.0 (*)
      │       ├── tokio-util v0.7.20
      │       │   └── tokio-stream v0.1.19 (*)
      │       └── tower v0.5.3
      │           ├── axum v0.8.9 (*)
      │           └── (dev) tg-server v0.1.0 (*)
      └── wasm-bindgen-macro-support v0.2.130
          └── wasm-bindgen-macro v0.2.130
              └── wasm-bindgen v0.2.130
                  ├── chrono v0.4.46
                  │   └── grammers-client v0.8.0 (*)
                  ├── iana-time-zone v0.1.65
                  │   └── chrono v0.4.46 (*)
                  └── js-sys v0.3.107
                      ├── chrono v0.4.46 (*)
                      └── iana-time-zone v0.1.65 (*)

[0m[1m[38;5;11mwarning[wildcard][0m[1m: found 1 wildcard dependency for crate 'tg-sync'[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync/Cargo.toml:16:12
   [0m[36m│[0m
[0m[36m16[0m [0m[36m│[0m tg-store = [0m[33m{ path = "../tg-store" }[0m
   [0m[36m│[0m            [0m[33m━━━━━━━━━━━━━━━━━━━━━━━━[0m [0m[33mwildcard dependency[0m
   [0m[36m│[0m
   [0m[36m├[0m tg-sync v0.1.0

advisories [32mok[0m, bans [32mok[0m, licenses [32mok[0m, sources [32mok[0m
```

## ci-logs-verify/fmt.log
```
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync/src/upload.rs:15:
 
 use tg_chunk::{Hasher, MTPROTO_CHUNK_SIZE};
 use tg_crypto::{CryptoError, Key, Sealer};
-use tg_index::{CaptionError, format_caption};
+use tg_index::{format_caption, CaptionError};
 
 /// A part that has been sealed and is ready to send.
 #[derive(Debug, Clone, PartialEq, Eq)]
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync/src/upload.rs:141:
 mod tests {
     use super::*;
     use std::io::Cursor;
-    use tg_crypto::{ChunkReader, open};
+    use tg_crypto::{open, ChunkReader};
     use tg_index::parse_caption;
 
     fn sample(len: usize) -> Vec<u8> {
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync/src/upload.rs:222:
         let key = Key::generate();
         let path = temp_path("empty");
 
-        let part = prepare_part(&mut Cursor::new(Vec::new()), &key, "empty.bin", 0, 0, &path).unwrap();
+        let part =
+            prepare_part(&mut Cursor::new(Vec::new()), &key, "empty.bin", 0, 0, &path).unwrap();
 
         assert_eq!(part.size, 0);
         assert_eq!(tg_crypto::HEADER_LEN as u64, part.envelope_size);
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync/src/upload.rs:238:
         let data = sample(1024);
         let path = temp_path("short");
 
-        let error = prepare_part(
-            &mut Cursor::new(&data),
-            &key,
-            "short.bin",
-            0,
-            4096,
-            &path,
-        )
-        .unwrap_err();
+        let error =
+            prepare_part(&mut Cursor::new(&data), &key, "short.bin", 0, 4096, &path).unwrap_err();
 
         assert_eq!(
             error,
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync/src/upload.rs:264:
         let data = sample(64);
         let path = temp_path("no-path");
 
-        let error = prepare_part(&mut Cursor::new(&data), &key, "", 0, data.len() as u64, &path)
-            .unwrap_err();
+        let error = prepare_part(
+            &mut Cursor::new(&data),
+            &key,
+            "",
+            0,
+            data.len() as u64,
+            &path,
+        )
+        .unwrap_err();
 
-        assert!(matches!(error, UploadError::Caption(CaptionError::EmptyPath)));
+        assert!(matches!(
+            error,
+            UploadError::Caption(CaptionError::EmptyPath)
+        ));
         let _ = std::fs::remove_file(&path);
     }
 }
```

## ci-logs-verify/lock.log
```
info: syncing channel updates for stable-x86_64-unknown-linux-gnu
info: latest update on 2026-11-27 for version 1.100.1 (20ddd0171 2026-11-25)
info: component clippy is up to date
info: component rust-std for target aarch64-linux-android is up to date
info: component rustfmt is up to date
info: downloading component rust-std
[1m[92m    Updating[0m crates.io index
[1m[92m     Locking[0m 0 packages to highest compatible versions
[1m[92mnote[0m: pass `--verbose` to see 6 unchanged dependencies behind latest
[1m[91merror[0m: cannot update the lock file /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock because --locked was passed to prevent this
help: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.
[1m[92m     Locking[0m 0 packages to highest compatible versions
[1m[92mnote[0m: pass `--verbose` to see 6 unchanged dependencies behind latest
```

