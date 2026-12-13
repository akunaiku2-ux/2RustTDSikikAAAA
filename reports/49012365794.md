# CI report run 49012365794

- commit: `a0925115d06558d4e6cf82dd904b0ca52e94cc93`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: failure
- android-debug: failure
- apk-verify: skipped

## Failing steps
```
## rust-supply-chain
  - cargo deny check
## verify (rust + kotlin jvm)
  - Kotlin JVM unit tests
## android-debug (arm64-v8a)
  - Assemble debug APK
```

## ci-logs-android/assemble.log
```
Starting a Gradle Daemon (subsequent builds will be faster)
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :app:processDebugNavigationResources
> Task :app:generateDebugAssets UP-TO-DATE
> Task :app:javaPreCompileDebug
> Task :app:parseDebugLocalResources
> Task :app:mergeDebugAssets
> Task :app:compressDebugAssets
> Task :app:generateDebugRFile
> Task :app:generateDebugGlobalSynthetics
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :app:checkDebugAarMetadata

> Task :app:compileDebugKotlin
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:20:31 Unresolved reference 'bytes'.
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:55:44 Unresolved reference 'bytes'.

> Task :app:compileDebugKotlin FAILED
> Task :app:mergeExtDexDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797101585622.json

[Incubating] Problems report is available at: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:compileDebugKotlin' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing org.jetbrains.kotlin.compilerRunner.btapi.BuildToolsApiCompilationWork
   > Kotlin compiler: UNRESOLVED_IMPORT
       Kotlin compiler error
         Unresolved reference 'bytes'.
         Location: /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:20

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 2m 50s
14 actionable tasks: 14 executed
```

## ci-logs-android/cargo-ndk.log
```
    Building arm64-v8a (aarch64-linux-android)
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m askama_macros v0.16.1
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m uniffi_meta v0.33.0
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m uniffi_pipeline v0.33.0
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m cfg-if v1.0.5
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m uniffi v0.33.0
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m cfg-if v1.0.5
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 24.69s
     Copying libraries to /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/jniLibs
```

## ci-logs-android/uniffi.log
```
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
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
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m smawk v0.3.3
[1m[92m   Compiling[0m unicode-width v0.2.3
[1m[92m   Compiling[0m termcolor v1.4.1
[1m[92m   Compiling[0m scroll v0.12.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m codespan-reporting v0.13.1
[1m[92m   Compiling[0m textwrap v0.16.4
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m goblin v0.8.2
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m askama v0.16.1
[1m[92m   Compiling[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 45.83s
[1m[92m     Running[0m `target/debug/uniffi-bindgen generate target/aarch64-linux-android/debug/libtg_ffi.so --language kotlin --out-dir android/app/build/generated/uniffi/kotlin`
Code generation complete, formatting with ktlint (use --no-format to disable)
Warning: Unable to auto-format tg_ffi.kt using ktlint: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

## ci-logs-supply-chain/deny.log
```
[0m[1m[38;5;11mwarning[duplicate][0m[1m: found 2 duplicate entries for crate 'syn'[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:57:1
   [0m[36m│[0m  
[0m[36m57[0m [0m[36m│[0m [0m[33m╭[0m [0m[33msyn 2.0.119 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m58[0m [0m[36m│[0m [0m[33m│[0m [0m[33msyn 3.0.10 registry+https://github.com/rust-lang/crates.io-index[0m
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
     └── uniffi_parse_rs v0.33.0 (*)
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
     │       ├── uniffi_bindgen v0.33.0 (*)
     │       ├── uniffi_macros v0.33.0
     │       │   └── uniffi v0.33.0 (*)
     │       └── uniffi_parse_rs v0.33.0
     │           └── uniffi_bindgen v0.33.0 (*)
     └── thiserror-impl v2.0.21
         └── thiserror v2.0.21
             ├── cargo_metadata v0.23.1 (*)
             └── uniffi_parse_rs v0.33.0 (*)

[0m[1m[38;5;11mwarning[no-license-field][0m[1m: license expression was not specified in manifest for crate 'uniffi-bindgen = 0.1.0'[0m
 [0m[36m├[0m uniffi-bindgen v0.1.0

[0m[1m[38;5;11mwarning[unlicensed][0m[1m: a valid license expression could not be retrieved for the crate[0m
  [0m[36m┌─[0m path+file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen#0.1.0-synthesized.toml:2:9
  [0m[36m│[0m
[0m[36m2[0m [0m[36m│[0m name = "[0m[33muniffi-bindgen[0m"
  [0m[36m│[0m         [0m[33m━━━━━━━━━━━━━━[0m
  [0m[36m│[0m
  [0m[36m├[0m uniffi-bindgen v0.1.0 (*)

[0m[1m[38;5;9merror[unlicensed][0m[1m: uniffi-bindgen = 0.1.0 is unlicensed[0m
 [0m[36m├[0m uniffi-bindgen v0.1.0 (*)

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:14:6
   [0m[36m│[0m
[0m[36m14[0m [0m[36m│[0m     "[0m[33m0BSD[0m",
   [0m[36m│[0m      [0m[33m━━━━[0m [0m[33munmatched license allowance[0m

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
  [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:8:6
  [0m[36m│[0m
[0m[36m8[0m [0m[36m│[0m     "[0m[33mBSD-2-Clause[0m",
  [0m[36m│[0m      [0m[33m━━━━━━━━━━━━[0m [0m[33munmatched license allowance[0m

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
  [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:9:6
  [0m[36m│[0m
[0m[36m9[0m [0m[36m│[0m     "[0m[33mBSD-3-Clause[0m",
  [0m[36m│[0m      [0m[33m━━━━━━━━━━━━[0m [0m[33munmatched license allowance[0m

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:16:6
   [0m[36m│[0m
[0m[36m16[0m [0m[36m│[0m     "[0m[33mCC0-1.0[0m",
   [0m[36m│[0m      [0m[33m━━━━━━━[0m [0m[33munmatched license allowance[0m

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:10:6
   [0m[36m│[0m
[0m[36m10[0m [0m[36m│[0m     "[0m[33mISC[0m",
   [0m[36m│[0m      [0m[33m━━━[0m [0m[33munmatched license allowance[0m

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:13:6
   [0m[36m│[0m
[0m[36m13[0m [0m[36m│[0m     "[0m[33mZlib[0m",
   [0m[36m│[0m      [0m[33m━━━━[0m [0m[33munmatched license allowance[0m

advisories [32mok[0m, bans [32mok[0m, licenses [31mFAILED[0m, sources [32mok[0m
```

## ci-logs-verify/check-android.log
```
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m    Checking[0m hashbrown v0.17.2
[1m[92m    Checking[0m equivalent v1.0.3
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m    Checking[0m heck v0.5.0
[1m[92m    Checking[0m unicode-ident v1.0.27
[1m[92m    Checking[0m errno v0.3.15
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m    Checking[0m winnow v1.0.5
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m    Checking[0m nom v7.1.3
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m indexmap v2.15.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m syn v2.0.119
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m semver v1.0.28
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m askama v0.16.1
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m glob v0.3.4
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 21.50s
```

## ci-logs-verify/check-linux.log
```
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m equivalent v1.0.3
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m    Checking[0m hashbrown v0.17.2
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m    Checking[0m unicode-ident v1.0.27
[1m[92m    Checking[0m heck v0.5.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m    Checking[0m nom v7.1.3
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m glob v0.3.4
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m askama v0.16.1
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 50.87s
```

## ci-logs-verify/clippy.log
```
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m askama_macros v0.16.1
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m cfg-if v1.0.5
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m uniffi_pipeline v0.33.0
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m uniffi v0.33.0
[1m[92m  Downloaded[0m uniffi_meta v0.33.0
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m    Checking[0m heck v0.5.0
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m    Checking[0m nom v7.1.3
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m askama v0.16.1
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 41.94s
```

## ci-logs-verify/fmt.log
```
```

## ci-logs-verify/gradle-test.log
```
Starting a Gradle Daemon (subsequent builds will be faster)
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :app:processDebugNavigationResources
> Task :app:javaPreCompileDebug
> Task :app:parseDebugLocalResources
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:generateDebugRFile
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :app:processDebugMainManifest
> Task :app:processDebugManifest
> Task :app:preDebugUnitTestBuild UP-TO-DATE
> Task :app:javaPreCompileDebugUnitTest FROM-CACHE
> Task :app:processDebugManifestForPackage
> Task :app:mergeDebugResources
> Task :app:processDebugResources

> Task :app:compileDebugKotlin
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:20:31 Unresolved reference 'bytes'.
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:21:8 Unresolved reference 'uniffi'.
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:22:8 Unresolved reference 'uniffi'.
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:40:16 Unresolved reference 'appInfo'.
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:55:44 Unresolved reference 'bytes'.
e: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:59:54 Unresolved reference 'add'.

> Task :app:compileDebugKotlin FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_8-1797101676175.json

[Incubating] Problems report is available at: file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:compileDebugKotlin' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing org.jetbrains.kotlin.compilerRunner.btapi.BuildToolsApiCompilationWork
   > Kotlin compiler: UNRESOLVED_IMPORT
       Kotlin compiler error
         Unresolved reference 'bytes'.
         Location: /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/MainActivity.kt:20

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 1m 40s
18 actionable tasks: 17 executed, 1 from cache
```

## ci-logs-verify/test.log
```
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m cfg-if v1.0.5
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m minimal-lexical v0.2.1
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m nom v7.1.3
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m unicode-width v0.2.3
[1m[92m   Compiling[0m termcolor v1.4.1
[1m[92m   Compiling[0m smawk v0.3.3
[1m[92m   Compiling[0m textwrap v0.16.4
[1m[92m   Compiling[0m codespan-reporting v0.13.1
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m scroll v0.12.0
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m goblin v0.8.2
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m askama v0.16.1
[1m[92m   Compiling[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `test` profile [unoptimized + debuginfo] target(s) in 1m 00s
[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-core-types/8f1cda04703cdeb5/out/tg_core_types-8f1cda04703cdeb5)

running 2 tests
test tests::display_prints_plain_number ... ok
test tests::zero_is_default ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-ffi/b27ad8d25387eb47/out/tg_ffi-b27ad8d25387eb47)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/main.rs (target/debug/build/uniffi-bindgen/3baf8bada886b6c9/out/uniffi_bindgen-3baf8bada886b6c9)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_core_types

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

