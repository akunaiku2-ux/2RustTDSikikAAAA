# CI report run 49112279002

- commit: `c44ca50d8c9cbf6961e3cf93421bbd06943f8daa`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: success
- android-debug: success
- apk-verify: success

## Failing steps
```
## verify (rust + kotlin jvm)
  - Rust unit tests
```

## Test result lines
```
ci-logs/ci-logs-verify/test.log:test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.17s
ci-logs/ci-logs-verify/test.log:test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.07s
ci-logs/ci-logs-verify/test.log:test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
ci-logs/ci-logs-verify/test.log:test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
ci-logs/ci-logs-verify/test.log:test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: FAILED. 22 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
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
> Task :app:mergeExtDexDebug
> Task :app:compileDebugJavaWithJavac NO-SOURCE
> Task :app:compressDebugJavaRes
> Task :app:mergeLibDexDebug
> Task :app:mapDebugSourceSetPaths
> Task :app:mergeDebugJavaResource
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :app:processDebugMainManifest
> Task :app:processDebugManifest
> Task :app:mergeDebugJniLibFolders
> Task :app:processDebugManifestForPackage
> Task :app:mergeDebugResources
> Task :app:mergeDebugNativeLibs
> Task :app:stripDebugDebugSymbols
> Task :app:processDebugResources
> Task :app:validateSigningDebug
> Task :app:dexBuilderDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:mergeProjectDexDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797166722220.json

BUILD SUCCESSFUL in 2m 6s
36 actionable tasks: 36 executed
```

## ci-logs-android/cargo-ndk.log
```
[1m[92m  Downloaded[0m zeroize v1.9.2
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m vcpkg v0.2.15
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m zerocopy v0.8.66
[1m[92m  Downloaded[0m rand_chacha v0.9.0
[1m[92m  Downloaded[0m rand_core v0.10.1
[1m[92m  Downloaded[0m cpufeatures v0.3.2
[1m[92m  Downloaded[0m fallible-iterator v0.3.0
[1m[92m  Downloaded[0m foldhash v0.2.0
[1m[92m  Downloaded[0m inout v0.2.6
[1m[92m  Downloaded[0m phc v0.6.1
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m heck v0.5.0
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m password-hash v0.6.1
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m base64ct v1.8.3
[1m[92m  Downloaded[0m digest v0.11.3
[1m[92m  Downloaded[0m ppv-lite86 v0.2.21
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m crypto-common v0.2.2
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m find-msvc-tools v0.1.18
[1m[92m  Downloaded[0m chacha20poly1305 v0.11.0
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m smallvec v1.16.6
[1m[92m  Downloaded[0m termcolor v1.4.1
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m hybrid-array v0.4.16
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m sha2 v0.11.3
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m rand v0.9.5
[1m[92m  Downloaded[0m fallible-streaming-iterator v0.1.9
[1m[92m  Downloaded[0m rand_core v0.9.5
[1m[92m  Downloaded[0m cipher v0.5.2
[1m[92m  Downloaded[0m cmov v0.5.4
[1m[92m  Downloaded[0m pkg-config v0.3.34
[1m[92m  Downloaded[0m poly1305 v0.9.1
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m ctutils v0.4.9
[1m[92m  Downloaded[0m hashlink v0.12.3
[1m[92m  Downloaded[0m hmac v0.13.0
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m blake2 v0.11.0
[1m[92m  Downloaded[0m chacha20 v0.10.2
[1m[92m  Downloaded[0m const-oid v0.10.3
[1m[92m  Downloaded[0m getrandom v0.3.4
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m rusqlite v0.44.0
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m  Downloaded[0m libsqlite3-sys v0.41.0
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m cfg-if v1.0.5
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m rand_core v0.10.1
[1m[92m   Compiling[0m typenum v1.20.1
[1m[92m   Compiling[0m cmov v0.5.4
[1m[92m   Compiling[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m ctutils v0.4.9
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m crypto-common v0.2.2
[1m[92m   Compiling[0m block-buffer v0.12.2
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m const-oid v0.10.3
[1m[92m   Compiling[0m digest v0.11.3
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m foldhash v0.2.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m find-msvc-tools v0.1.18
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m shlex v2.0.1
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m cc v1.14.0
[1m[92m   Compiling[0m inout v0.2.6
[1m[92m   Compiling[0m pkg-config v0.3.34
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m vcpkg v0.2.15
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m libsqlite3-sys v0.41.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m rand_core v0.9.5
[1m[92m   Compiling[0m sha2 v0.11.3
[1m[92m   Compiling[0m cipher v0.5.2
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m universal-hash v0.6.1
[1m[92m   Compiling[0m ppv-lite86 v0.2.21
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m rand_chacha v0.9.0
[1m[92m   Compiling[0m poly1305 v0.9.1
[1m[92m   Compiling[0m chacha20 v0.10.2
[1m[92m   Compiling[0m aead v0.6.1
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m hashlink v0.12.3
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m blake2 v0.11.0
[1m[92m   Compiling[0m hmac v0.13.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m base64ct v1.8.3
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m fallible-iterator v0.3.0
[1m[92m   Compiling[0m smallvec v1.16.6
[1m[92m   Compiling[0m fallible-streaming-iterator v0.1.9
[1m[92m   Compiling[0m argon2 v0.6.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m hkdf v0.13.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m chacha20poly1305 v0.11.0
[1m[92m   Compiling[0m rand v0.9.5
[1m[92m   Compiling[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m zeroize v1.9.2
[1m[92m   Compiling[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m   Compiling[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m rusqlite v0.44.0
[1m[92m   Compiling[0m tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 24.96s
     Copying libraries to /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/jniLibs
```

## ci-logs-android/gradle-lint.log
```
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:generateDebugResources UP-TO-DATE
> Task :app:packageDebugResources UP-TO-DATE
> Task :app:processDebugNavigationResources UP-TO-DATE
> Task :app:parseDebugLocalResources UP-TO-DATE
> Task :app:generateDebugRFile UP-TO-DATE
> Task :app:compileDebugKotlin UP-TO-DATE
> Task :app:javaPreCompileDebug UP-TO-DATE
> Task :app:compileDebugJavaWithJavac NO-SOURCE
> Task :app:checkDebugAarMetadata UP-TO-DATE
> Task :app:mapDebugSourceSetPaths UP-TO-DATE
> Task :app:compileDebugNavigationResources UP-TO-DATE
> Task :app:mergeDebugResources UP-TO-DATE
> Task :app:createDebugCompatibleScreenManifests UP-TO-DATE
> Task :app:extractDeepLinksDebug UP-TO-DATE
> Task :app:processDebugMainManifest UP-TO-DATE
> Task :app:processDebugManifest UP-TO-DATE
> Task :app:processDebugManifestForPackage UP-TO-DATE
> Task :app:processDebugResources UP-TO-DATE
> Task :app:bundleDebugClassesToCompileJar UP-TO-DATE
> Task :app:preDebugAndroidTestBuild SKIPPED
> Task :app:generateDebugAndroidTestLintModel
> Task :app:extractProguardFiles
> Task :app:generateDebugLintReportModel
> Task :app:preDebugUnitTestBuild UP-TO-DATE
> Task :app:generateDebugUnitTestLintModel
> Task :app:lintAnalyzeDebugAndroidTest
> Task :app:lintAnalyzeDebugUnitTest
> Task :app:lintAnalyzeDebug

> Task :app:lintReportDebug
Wrote HTML report to file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/reports/lint-results-debug.html
Wrote SARIF report to file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/reports/lint-results-debug.sarif

> Task :app:lintDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_8-1797166846371.json

BUILD SUCCESSFUL in 31s
27 actionable tasks: 9 executed, 18 up-to-date
```

## ci-logs-android/gradle-test.log
```
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:generateDebugResources UP-TO-DATE
> Task :app:packageDebugResources UP-TO-DATE
> Task :app:processDebugNavigationResources UP-TO-DATE
> Task :app:parseDebugLocalResources UP-TO-DATE
> Task :app:generateDebugRFile UP-TO-DATE
> Task :app:compileDebugKotlin UP-TO-DATE
> Task :app:javaPreCompileDebug UP-TO-DATE
> Task :app:compileDebugJavaWithJavac NO-SOURCE
> Task :app:checkDebugAarMetadata UP-TO-DATE
> Task :app:mapDebugSourceSetPaths UP-TO-DATE
> Task :app:compileDebugNavigationResources UP-TO-DATE
> Task :app:mergeDebugResources UP-TO-DATE
> Task :app:createDebugCompatibleScreenManifests UP-TO-DATE
> Task :app:extractDeepLinksDebug UP-TO-DATE
> Task :app:processDebugMainManifest UP-TO-DATE
> Task :app:processDebugManifest UP-TO-DATE
> Task :app:processDebugManifestForPackage UP-TO-DATE
> Task :app:processDebugResources UP-TO-DATE
> Task :app:preDebugUnitTestBuild UP-TO-DATE
> Task :app:bundleDebugClassesToRuntimeJar
> Task :app:bundleDebugClassesToCompileJar
> Task :app:javaPreCompileDebugUnitTest FROM-CACHE
> Task :app:compressDebugJavaRes UP-TO-DATE
> Task :app:compileDebugUnitTestKotlin
> Task :app:compileDebugUnitTestJavaWithJavac NO-SOURCE
> Task :app:compressDebugUnitTestJavaRes
> Task :app:extractDebugUnitTestJavaRes
> Task :app:testDebugUnitTest
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_7-1797166840127.json

BUILD SUCCESSFUL in 6s
25 actionable tasks: 6 executed, 1 from cache, 18 up-to-date
```

## ci-logs-android/uniffi.log
```
[1m[33mwarning[0m[1m: unused workspace dependency `tg-crypto`[0m
  [1m[94m--> [0mCargo.toml:30:1
   [1m[94m|[0m
[1m[94m30[0m [1m[94m|[0m tg-crypto = { path = "crates/tg-crypto", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^^^[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mnote[0m: `cargo::unused_workspace_dependencies` is set to `warn` by default
[1m[96mhelp[0m: consider removing the workspace dependency `tg-crypto`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-pool`[0m
  [1m[94m--> [0mCargo.toml:31:1
   [1m[94m|[0m
[1m[94m31[0m [1m[94m|[0m tg-pool = { path = "crates/tg-pool", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-pool`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-sync`[0m
  [1m[94m--> [0mCargo.toml:32:1
   [1m[94m|[0m
[1m[94m32[0m [1m[94m|[0m tg-sync = { path = "crates/tg-sync", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-sync`
[1m[33mwarning[0m: workspace (manifest) generated 3 warnings
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m strsim v0.11.1
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m minimal-lexical v0.2.1
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m nom v7.1.3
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
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m goblin v0.8.2
[1m[92m   Compiling[0m askama v0.16.1
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 35.86s
[1m[92m     Running[0m `target/debug/uniffi-bindgen generate target/aarch64-linux-android/debug/libtg_ffi.so --language kotlin --out-dir android/app/build/generated/uniffi/kotlin`
Code generation complete, formatting with ktlint (use --no-format to disable)
Warning: Unable to auto-format tg_ffi.kt using ktlint: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

## ci-logs-apk/apk-verify.log
```
## APK verification
apk: apk/app-debug.apk

### ABI contents
     9952  1981-01-01 01:01   lib/arm64-v8a/libandroidx.graphics.path.so
  3254656  1981-01-01 01:01   lib/arm64-v8a/libtg_ffi.so

abis: arm64-v8a

### Size
-rw-r--r-- 1 runner runner 17138685 Dec 13 13:01 apk/app-debug.apk

### Size budget
bytes: 17138685 (budget 26214400)

### zipalign
17119463 kotlin/ranges/ranges.kotlin_builtins (OK - compressed)
17120911 kotlin/reflect/reflect.kotlin_builtins (OK - compressed)
Verification successful

### apksigner
WARNING: A restricted method in java.lang.System has been called
WARNING: java.lang.System::loadLibrary has been called by org.conscrypt.NativeLibraryUtil in an unnamed module (file:/usr/local/lib/android/sdk/build-tools/37.0.0/lib/apksigner.jar)
WARNING: Use --enable-native-access=ALL-UNNAMED to avoid a warning for callers in this module
WARNING: Restricted methods will be blocked in a future release unless native access is enabled

Verifies
Verified using v1 scheme (JAR signing): false
Verified using v2 scheme (APK Signature Scheme v2): true
Verified using v3 scheme (APK Signature Scheme v3): false
Verified using v3.1 scheme (APK Signature Scheme v3.1): false
Verified using v3.2 scheme (APK Signature Scheme v3.2): false
Verified using v4 scheme (APK Signature Scheme v4): false
Verified for SourceStamp: false
Number of signers: 1

### Secret scan
no obvious secrets
```

## ci-logs-supply-chain/audit.log
```
[0m[0m[1m[32m    Fetching[0m advisory database from `https://github.com/RustSec/advisory-db.git`
[0m[0m[1m[32m      Loaded[0m 1641 security advisories (from /home/runner/.cargo/advisory-db)
[0m[0m[1m[32m    Updating[0m crates.io index
[0m[0m[1m[32m    Scanning[0m Cargo.lock for vulnerabilities (185 crate dependencies)
[0m[0m[1m[33mCrate:    [0m basic-toml
[0m[0m[1m[33mVersion:  [0m 0.1.10
[0m[0m[1m[33mWarning:  [0m unmaintained
[0m[0m[1m[33mTitle:    [0m `basic-toml` is unmaintained
[0m[0m[1m[33mDate:     [0m 2026-09-26
[0m[0m[1m[33mID:       [0m RUSTSEC-2026-0374
[0m[0m[1m[33mURL:      [0m https://rustsec.org/advisories/RUSTSEC-2026-0374
[0m[0m[1m[31mSolution: [0m No fixed upgrade is available!

[0m[0m[1m[33mwarning:[0m 1 allowed warning found
```

## ci-logs-supply-chain/deny.log
```
         │   │       │   ├── tg-index v0.1.0
         │   │       │   ├── tg-server v0.1.0 (*)
         │   │       │   ├── tg-stream v0.1.0
         │   │       │   │   └── tg-server v0.1.0 (*)
         │   │       │   └── tg-transfer v0.1.0
         │   │       │       └── tg-ffi v0.1.0 (*)
         │   │       ├── tg-core-keys v0.1.0 (*)
         │   │       └── tg-crypto v0.1.0 (*)
         │   └── universal-hash v0.6.1
         │       └── poly1305 v0.9.1
         │           └── chacha20poly1305 v0.11.0 (*)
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

[0m[1m[38;5;11mwarning[duplicate][0m[1m: found 2 duplicate entries for crate 'rand_core'[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:95:1
   [0m[36m│[0m  
[0m[36m95[0m [0m[36m│[0m [0m[33m╭[0m [0m[33mrand_core 0.9.5 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m96[0m [0m[36m│[0m [0m[33m│[0m [0m[33mrand_core 0.10.1 registry+https://github.com/rust-lang/crates.io-index[0m
   [0m[36m│[0m [0m[33m╰[0m[0m[33m──────────────────────────────────────────────────────────────────────┘ lock entries[0m
   [0m[36m│[0m  
   [0m[36m├[0m rand_core v0.9.5
     ├── rand v0.9.5
     │   ├── tg-core-keys v0.1.0
     │   │   └── tg-ffi v0.1.0
     │   └── tg-crypto v0.1.0
     │       └── tg-server v0.1.0
     └── rand_chacha v0.9.0
         └── rand v0.9.5 (*)
   [0m[36m├[0m rand_core v0.10.1
     ├── crypto-common v0.2.2
     │   ├── aead v0.6.1
     │   │   └── chacha20poly1305 v0.11.0
     │   │       ├── tg-core-keys v0.1.0
     │   │       │   └── tg-ffi v0.1.0
     │   │       └── tg-crypto v0.1.0
     │   │           └── tg-server v0.1.0
     │   ├── cipher v0.5.2
     │   │   ├── chacha20 v0.10.2
     │   │   │   └── chacha20poly1305 v0.11.0 (*)
     │   │   └── chacha20poly1305 v0.11.0 (*)
     │   ├── digest v0.11.3
     │   │   ├── blake2 v0.11.0
     │   │   │   └── argon2 v0.6.0
     │   │   │       └── tg-core-keys v0.1.0 (*)
     │   │   ├── hmac v0.13.0
     │   │   │   └── hkdf v0.13.0
     │   │   │       └── tg-core-keys v0.1.0 (*)
     │   │   └── sha2 v0.11.3
     │   │       ├── tg-chunk v0.1.0
     │   │       │   ├── tg-ffi v0.1.0 (*)
     │   │       │   ├── tg-index v0.1.0
     │   │       │   ├── tg-server v0.1.0 (*)
     │   │       │   ├── tg-stream v0.1.0
     │   │       │   │   └── tg-server v0.1.0 (*)
     │   │       │   └── tg-transfer v0.1.0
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

[0m[1m[38;5;11mwarning[duplicate][0m[1m: found 2 duplicate entries for crate 'syn'[0m
    [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:122:1
    [0m[36m│[0m  
[0m[36m122[0m [0m[36m│[0m [0m[33m╭[0m [0m[33msyn 2.0.119 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m123[0m [0m[36m│[0m [0m[33m│[0m [0m[33msyn 3.0.10 registry+https://github.com/rust-lang/crates.io-index[0m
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
      │       ├── serde_urlencoded v0.7.1
      │       │   └── axum v0.8.9
      │       │       └── tg-server v0.1.0
      │       ├── tg-chunk v0.1.0
      │       │   ├── tg-ffi v0.1.0 (*)
      │       │   ├── tg-index v0.1.0
      │       │   ├── tg-server v0.1.0 (*)
      │       │   ├── tg-stream v0.1.0
      │       │   │   └── tg-server v0.1.0 (*)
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
      │       │                   └── tg-index v0.1.0 (*)
      │       ├── tg-ffi v0.1.0 (*)
      │       ├── tg-server v0.1.0 (*)
      │       ├── tg-store v0.1.0 (*)
      │       └── uniffi_parse_rs v0.33.0 (*)
      └── tokio-macros v2.7.2
          └── tokio v1.54.2
              ├── axum v0.8.9 (*)
              ├── hyper v1.13.1
              │   ├── axum v0.8.9 (*)
              │   └── hyper-util v0.1.22
              │       └── axum v0.8.9 (*)
              ├── hyper-util v0.1.22 (*)
              ├── tg-server v0.1.0 (*)
              ├── tokio-stream v0.1.19
              │   └── tg-server v0.1.0 (*)
              ├── tokio-util v0.7.20
              │   └── tokio-stream v0.1.19 (*)
              └── tower v0.5.3
                  ├── axum v0.8.9 (*)
                  └── (dev) tg-server v0.1.0 (*)

advisories [32mok[0m, bans [32mok[0m, licenses [32mok[0m, sources [32mok[0m
```

## ci-logs-verify/clippy.log
```
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m http v1.6.0
[1m[92m  Downloaded[0m hyper-util v0.1.22
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m futures-util v0.3.34
[1m[92m  Downloaded[0m tokio-util v0.7.20
[1m[92m  Downloaded[0m axum v0.8.9
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m hyper v1.13.1
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m rusqlite v0.44.0
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m vcpkg v0.2.15
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m zerocopy v0.8.66
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m tracing v0.1.44
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m tokio v1.54.2
[1m[92m  Downloaded[0m libsqlite3-sys v0.41.0
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m    Checking[0m rand_core v0.10.1
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m    Checking[0m typenum v1.20.1
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m    Checking[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m    Checking[0m crypto-common v0.2.2
[1m[92m    Checking[0m cmov v0.5.4
[1m[92m    Checking[0m ctutils v0.4.9
[1m[92m    Checking[0m block-buffer v0.12.2
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m    Checking[0m const-oid v0.10.3
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m    Checking[0m digest v0.11.3
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m    Checking[0m foldhash v0.2.0
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m    Checking[0m hashbrown v0.17.2
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m    Checking[0m sha2 v0.11.3
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m log v0.4.35
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m    Checking[0m pin-project-lite v0.2.19
[1m[92m    Checking[0m inout v0.2.6
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m smallvec v1.16.6
[1m[92m    Checking[0m futures-core v0.3.34
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m shlex v2.0.1
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m find-msvc-tools v0.1.18
[1m[92m   Compiling[0m cc v1.14.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m    Checking[0m rand_core v0.9.5
[1m[92m    Checking[0m cipher v0.5.2
[1m[92m    Checking[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m    Checking[0m universal-hash v0.6.1
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m pkg-config v0.3.34
[1m[92m    Checking[0m heck v0.5.0
[1m[92m   Compiling[0m vcpkg v0.2.15
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m libsqlite3-sys v0.41.0
[1m[92m    Checking[0m poly1305 v0.9.1
[1m[92m    Checking[0m ppv-lite86 v0.2.21
[1m[92m    Checking[0m chacha20 v0.10.2
[1m[92m    Checking[0m rand_chacha v0.9.0
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m    Checking[0m aead v0.6.1
[1m[92m   Compiling[0m tokio-macros v2.7.2
[1m[92m    Checking[0m mio v1.2.6
[1m[92m    Checking[0m socket2 v0.6.7
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m    Checking[0m nom v7.1.3
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m    Checking[0m tokio v1.54.2
[1m[92m    Checking[0m chacha20poly1305 v0.11.0
[1m[92m    Checking[0m rand v0.9.5
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m http v1.6.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m zeroize v1.9.2
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m http-body v1.1.0
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m hashlink v0.12.3
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m fallible-iterator v0.3.0
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m plain v0.2.3
[1m[92m   Compiling[0m httparse v1.10.1
[1m[92m    Checking[0m fallible-streaming-iterator v0.1.9
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m    Checking[0m askama v0.16.1
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m tracing-core v0.1.37
[1m[92m    Checking[0m tower-service v0.3.3
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m tracing v0.1.44
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m hmac v0.13.0
[1m[92m    Checking[0m blake2 v0.11.0
[1m[92m    Checking[0m httpdate v1.0.3
[1m[92m    Checking[0m futures-task v0.3.34
[1m[92m    Checking[0m atomic-waker v1.1.2
[1m[92m    Checking[0m sync_wrapper v1.0.3
[1m[92m    Checking[0m slab v0.4.12
[1m[92m    Checking[0m tower-layer v0.3.3
[1m[92m    Checking[0m percent-encoding v2.3.2
[1m[92m    Checking[0m base64ct v1.8.3
[1m[92m    Checking[0m argon2 v0.6.0
[1m[92m    Checking[0m form_urlencoded v1.2.3
[1m[92m    Checking[0m futures-util v0.3.34
[1m[92m    Checking[0m hyper v1.13.1
[1m[92m    Checking[0m hkdf v0.13.0
[1m[92m    Checking[0m http-body-util v0.1.5
[1m[92m    Checking[0m futures-sink v0.3.34
[1m[92m    Checking[0m ryu v1.0.23
[1m[92m    Checking[0m mime v0.3.18
[1m[92m    Checking[0m serde_urlencoded v0.7.1
[1m[92m    Checking[0m axum-core v0.5.6
[1m[92m    Checking[0m tokio-util v0.7.20
[1m[92m    Checking[0m hyper-util v0.1.22
[1m[92m    Checking[0m tower v0.5.3
[1m[92m    Checking[0m serde_path_to_error v0.1.20
[1m[92m    Checking[0m matchit v0.8.4
[1m[92m    Checking[0m tokio-stream v0.1.19
[1m[92m    Checking[0m axum v0.8.9
[1m[92m    Checking[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m    Checking[0m tg-crypto v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-crypto)
[1m[92m    Checking[0m tg-stream v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-stream)
[1m[92m    Checking[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m    Checking[0m tg-pool v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-pool)
[1m[92m    Checking[0m tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)
[1m[92m    Checking[0m tg-sync v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync)
[1m[92m    Checking[0m tg-server v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-server)
[1m[92m    Checking[0m rusqlite v0.44.0
[1m[92m    Checking[0m tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)
[1m[92m    Checking[0m tg-index v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-index)
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 44.59s
```

## ci-logs-verify/fmt.log
```
```

## ci-logs-verify/test.log
```
test tests::zero_byte_part_is_one_empty_chunk ... ok
test tests::zero_size_manifest_is_valid ... ok
test tests::incremental_hasher_matches_one_shot ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-core-keys/591452e30a3ca31c/out/tg_core_keys-591452e30a3ca31c)

running 23 tests
test tests::backup_rejects_truncated_input ... ok
test tests::metadata_binds_the_column ... ok
test tests::metadata_binds_the_row_id ... ok
test tests::metadata_blobs_hide_the_plaintext ... ok
test tests::metadata_handles_empty_plaintext ... ok
test tests::metadata_rejects_tampering ... ok
test tests::metadata_rejects_the_wrong_index_key ... ok
test tests::metadata_rejects_truncated_input ... ok
test tests::metadata_round_trips_name_and_path ... ok
test tests::metadata_uses_a_fresh_nonce ... ok
test tests::part_size_never_exceeds_the_limit ... ok
test tests::backup_rejects_a_wrong_passphrase ... ok
test tests::backup_rejects_tampering ... ok
test tests::purpose_keys_are_deterministic_and_distinct ... ok
test tests::purpose_keys_change_with_the_master ... ok
test tests::truncated_wrap_is_rejected ... ok
test tests::tampered_wrap_is_rejected ... ok
test tests::unknown_wrap_suite_is_rejected ... ok
test tests::unknown_wrap_version_is_rejected ... ok
test tests::wrap_and_unwrap_round_trips ... ok
test tests::wrong_content_key_is_rejected ... ok
test tests::passphrase_derivation_is_salt_sensitive ... ok
test tests::backup_round_trips_and_is_salted ... ok

test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.17s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-core-types/8f1cda04703cdeb5/out/tg_core_types-8f1cda04703cdeb5)

running 15 tests
test range_tests::bounded_range ... ok
test range_tests::empty_object_is_unsatisfiable ... ok
test range_tests::end_past_size_is_clamped ... ok
test range_tests::malformed_header_falls_back_to_full ... ok
test range_tests::multipart_range_falls_back_to_full ... ok
test range_tests::reversed_range_is_unsatisfiable ... ok
test range_tests::no_header_serves_everything ... ok
test range_tests::open_ended_range ... ok
test range_tests::start_at_or_past_size_is_unsatisfiable ... ok
test range_tests::suffix_range ... ok
test range_tests::zero_suffix_is_unsatisfiable ... ok
test range_tests::suffix_larger_than_size_starts_at_zero ... ok
test range_tests::unsatisfiable_content_range_names_the_size ... ok
test tests::zero_is_default ... ok
test tests::display_prints_plain_number ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-crypto/2c46cd6a57a47a61/out/tg_crypto-2c46cd6a57a47a61)

running 27 tests
test tests::a_file_shorter_than_the_header_is_rejected ... ok
test tests::a_chunk_reader_reads_one_chunk_at_a_time ... ok
test tests::a_truncated_record_is_rejected ... ok
test tests::a_single_chunk_file_round_trips ... ok
test tests::a_wrong_key_fails_the_chunk_mac ... ok
test tests::an_empty_file_has_no_chunks ... ok
test tests::chunk_one_is_out_of_range_for_small_input ... ok
test tests::an_out_of_range_chunk_is_rejected ... ok
test tests::generated_keys_are_32_bytes_and_differ ... ok
test tests::chunk_zero_matches_the_whole_file_for_small_input ... ok
test tests::header_carries_the_plain_length ... ok
test tests::chunk_index_at_maps_an_offset_to_its_chunk ... ok
test tests::round_trips_empty_input ... ok
test tests::an_altered_header_fails_authentication ... ok
test tests::round_trips_small_file ... ok
test tests::read_range_only_touches_the_chunks_it_spans ... ok
test tests::tampered_ciphertext_fails ... ok
test tests::seeking_into_a_large_file_matches_the_chunk ... ok
test tests::tampered_header_fails_before_chunks ... ok
test tests::the_header_is_exposed_after_open ... ok
test tests::sealed_output_is_not_the_plaintext ... ok
test tests::wrong_key_length_is_rejected ... ok
test tests::truncated_header_is_rejected ... ok
test tests::wrong_magic_is_rejected ... ok
test tests::zero_chunk_size_is_rejected ... ok
test tests::wrong_key_fails_authentication ... ok
test tests::round_trips_multiple_chunks ... ok

test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.07s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-ffi/78cbd5349b3a6fa9/out/tg_ffi-78cbd5349b3a6fa9)

running 9 tests
test tests::a_short_index_key_is_still_accepted ... ok
test tests::index_fsck_reports_missing_parts ... ok
test tests::index_rejects_a_missing_row ... ok
test tests::index_lists_newest_first ... ok
test tests::metadata_columns_match_the_core_tags ... ok
test tests::metadata_round_trips_through_the_bridge ... ok
test tests::metadata_rejects_a_wrong_row_or_column ... ok
test tests::index_round_trips_a_file ... ok
test tests::oplog_appends_and_reads_in_order ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-index/cd0b55f1f043f4b7/out/tg_index-cd0b55f1f043f4b7)

running 32 tests
test tests::a_caption_becomes_a_channel_part ... ok
test tests::a_caption_of_another_app_is_not_ours ... ok
test tests::a_caption_with_too_few_fields_is_rejected ... ok
test tests::a_caption_round_trips ... ok
test tests::a_digest_of_the_wrong_shape_is_rejected ... ok
test tests::a_path_may_contain_the_separator_and_spaces ... ok
test tests::a_malformed_caption_is_an_error_not_a_skip ... ok
test tests::actions_are_deterministic_across_input_order ... ok
test tests::a_non_numeric_count_is_rejected ... ok
test tests::an_empty_listing_is_an_empty_view ... ok
test tests::bad_digest_is_reported ... ok
test tests::an_empty_path_is_rejected ... ok
test tests::confirmed_part_is_not_a_problem ... ok
test tests::declared_count_disagreeing_with_rows_is_inconsistent ... ok
test tests::digest_mismatch_is_reported ... ok
test tests::missing_message_is_reported ... ok
test tests::empty_snapshot_is_clean ... ok
test tests::file_without_parts_is_empty ... ok
test tests::negative_counts_are_rejected ... ok
test tests::negative_size_is_reported ... ok
test tests::orphan_channel_part_is_reported ... ok
test tests::part_sizes_not_adding_up_is_reported ... ok
test tests::scan_issues_accepts_a_complete_run ... ok
test tests::scan_messages_splits_ours_from_the_rest ... ok
test tests::scan_issues_detect_gaps_and_duplicates ... ok
test tests::scan_issues_still_apply_to_a_parsed_view ... ok
test tests::unconfirmed_part_is_reported ... ok
test tests::size_and_digest_mismatch_is_reported_together ... ok
test tests::size_mismatch_is_reported ... ok
test tests::wrong_part_count_for_size_is_reported ... ok
test tests::store_source_reads_a_live_index ... ok
test tests::verify_flags_every_unconfirmed_row ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-pool/7e365075458416f7/out/tg_pool-7e365075458416f7)

running 8 tests
test tests::least_loaded_bot_wins ... ok
test tests::release_is_saturating ... ok
test tests::no_bot_for_empty_pool ... ok
test tests::release_returns_capacity ... ok
test tests::zero_connections_is_not_a_lease ... ok
test tests::rotation_spreads_equal_loads ... ok
test tests::skips_ineligible_bots ... ok
test tests::upload_and_download_are_independent ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-server/53005e372c03710c/out/tg_server-53005e372c03710c)

running 23 tests
test tests::bind_is_loopback_and_ephemeral ... ok
test tests::empty_file_with_a_range_is_416 ... ok
test tests::empty_file_is_a_zero_length_200 ... ok
test tests::file_content_rejects_a_bad_envelope ... ok
test tests::file_content_builds_a_single_part_manifest ... ok
test tests::file_content_reads_one_chunk_directly ... ok
test tests::file_content_reports_an_unknown_id ... ok
test tests::file_content_rejects_a_wrong_key ... ok
test tests::file_content_streams_a_range_over_a_socket ... FAILED
test tests::manifest_failure_is_500 ... ok
test tests::missing_token_is_unauthorized ... ok
test tests::head_reports_headers_without_a_body ... ok
test tests::health_requires_the_token ... ok
test tests::serves_over_a_real_socket ... ok
test tests::short_chunk_is_a_stream_error ... ok
test tests::full_request_streams_the_whole_file ... ok
test tests::range_request_returns_partial_content ... ok
test tests::suffix_range_starts_at_size_minus_n ... ok
test tests::range_spanning_chunks_is_reassembled_in_order ... ok
test tests::token_in_the_query_string_is_not_accepted ... ok
test tests::unknown_file_is_not_found ... ok
test tests::unsatisfiable_range_is_416 ... ok
test tests::wrong_token_is_unauthorized ... ok

failures:

---- tests::file_content_streams_a_range_over_a_socket stdout ----

thread 'tests::file_content_streams_a_range_over_a_socket' (7387) panicked at crates/tg-server/src/lib.rs:857:9:
assertion `left == right` failed
  left: []
 right: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::file_content_streams_a_range_over_a_socket

test result: FAILED. 22 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s

[1m[91merror[0m: test failed, to rerun pass `-p tg-server --lib`
```

