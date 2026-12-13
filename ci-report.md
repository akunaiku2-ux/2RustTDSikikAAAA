# CI report run 49078303149

- commit: `26225cd78299dc42847b39466ec6295a4066deb3`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: success
- android-debug: success
- apk-verify: success

## Failing steps
```
## verify (rust + kotlin jvm)
  - Clippy
```

## ci-logs-android/assemble.log
```
Starting a Gradle Daemon (subsequent builds will be faster)
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources FROM-CACHE
> Task :app:packageDebugResources FROM-CACHE
> Task :app:processDebugNavigationResources FROM-CACHE
> Task :app:parseDebugLocalResources FROM-CACHE
> Task :app:generateDebugRFile FROM-CACHE
> Task :app:compileDebugKotlin FROM-CACHE
> Task :app:javaPreCompileDebug FROM-CACHE
> Task :app:compileDebugJavaWithJavac NO-SOURCE
> Task :app:generateDebugAssets UP-TO-DATE
> Task :app:mergeDebugAssets
> Task :app:compressDebugAssets FROM-CACHE
> Task :app:generateDebugGlobalSynthetics FROM-CACHE
> Task :app:compressDebugJavaRes FROM-CACHE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies FROM-CACHE
> Task :app:checkDebugDuplicateClasses
> Task :app:checkDebugAarMetadata
> Task :app:mergeExtDexDebug FROM-CACHE
> Task :app:mergeLibDexDebug FROM-CACHE
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources FROM-CACHE
> Task :app:mergeDebugResources FROM-CACHE
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug FROM-CACHE
> Task :app:processDebugMainManifest FROM-CACHE
> Task :app:processDebugManifest FROM-CACHE
> Task :app:processDebugManifestForPackage FROM-CACHE
> Task :app:processDebugResources FROM-CACHE
> Task :app:dexBuilderDebug FROM-CACHE
> Task :app:mergeProjectDexDebug FROM-CACHE
> Task :app:mergeDebugJniLibFolders
> Task :app:mergeDebugNativeLibs
> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:stripDebugDebugSymbols
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797144496251.json

BUILD SUCCESSFUL in 19s
36 actionable tasks: 14 executed, 22 from cache
```

## ci-logs-android/cargo-ndk.log
```
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-sync`
[1m[33mwarning[0m: workspace (manifest) generated 3 warnings
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m aead v0.6.1
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m askama_macros v0.16.1
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m crypto-common v0.2.2
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m universal-hash v0.6.1
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m argon2 v0.6.0
[1m[92m  Downloaded[0m uniffi_pipeline v0.33.0
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m cpufeatures v0.3.2
[1m[92m  Downloaded[0m digest v0.11.3
[1m[92m  Downloaded[0m zeroize v1.9.2
[1m[92m  Downloaded[0m base64ct v1.8.3
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m uniffi_meta v0.33.0
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m heck v0.5.0
[1m[92m  Downloaded[0m inout v0.2.6
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m password-hash v0.6.1
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m cfg-if v1.0.5
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m rand_chacha v0.9.0
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m cipher v0.5.2
[1m[92m  Downloaded[0m ppv-lite86 v0.2.21
[1m[92m  Downloaded[0m ctutils v0.4.9
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m block-buffer v0.12.2
[1m[92m  Downloaded[0m rand_core v0.10.1
[1m[92m  Downloaded[0m uniffi v0.33.0
[1m[92m  Downloaded[0m phc v0.6.1
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m termcolor v1.4.1
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m rand_core v0.9.5
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m const-oid v0.10.3
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m poly1305 v0.9.1
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m hybrid-array v0.4.16
[1m[92m  Downloaded[0m sha2 v0.11.3
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m blake2 v0.11.0
[1m[92m  Downloaded[0m cmov v0.5.4
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m chacha20 v0.10.2
[1m[92m  Downloaded[0m getrandom v0.3.4
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m hmac v0.13.0
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m chacha20poly1305 v0.11.0
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m zerocopy v0.8.66
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m rand v0.9.5
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m cfg-if v1.0.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m rand_core v0.10.1
[1m[92m   Compiling[0m typenum v1.20.1
[1m[92m   Compiling[0m cmov v0.5.4
[1m[92m   Compiling[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m ctutils v0.4.9
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m crypto-common v0.2.2
[1m[92m   Compiling[0m block-buffer v0.12.2
[1m[92m   Compiling[0m const-oid v0.10.3
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m digest v0.11.3
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m inout v0.2.6
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m rand_core v0.9.5
[1m[92m   Compiling[0m sha2 v0.11.3
[1m[92m   Compiling[0m cipher v0.5.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m ppv-lite86 v0.2.21
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m universal-hash v0.6.1
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m poly1305 v0.9.1
[1m[92m   Compiling[0m rand_chacha v0.9.0
[1m[92m   Compiling[0m chacha20 v0.10.2
[1m[92m   Compiling[0m aead v0.6.1
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m hmac v0.13.0
[1m[92m   Compiling[0m blake2 v0.11.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m base64ct v1.8.3
[1m[92m   Compiling[0m argon2 v0.6.0
[1m[92m   Compiling[0m hkdf v0.13.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m chacha20poly1305 v0.11.0
[1m[92m   Compiling[0m rand v0.9.5
[1m[92m   Compiling[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m zeroize v1.9.2
[1m[92m   Compiling[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m   Compiling[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 21.45s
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
> Task :app:lintAnalyzeDebug FROM-CACHE
> Task :app:lintAnalyzeDebugAndroidTest FROM-CACHE
> Task :app:lintAnalyzeDebugUnitTest FROM-CACHE

> Task :app:lintReportDebug
Wrote HTML report to file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/reports/lint-results-debug.html
Wrote SARIF report to file:///home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/reports/lint-results-debug.sarif

> Task :app:lintDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_8-1797144511303.json

BUILD SUCCESSFUL in 3s
27 actionable tasks: 6 executed, 3 from cache, 18 up-to-date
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
> Task :app:javaPreCompileDebugUnitTest FROM-CACHE
> Task :app:compressDebugJavaRes UP-TO-DATE
> Task :app:bundleDebugClassesToRuntimeJar
> Task :app:bundleDebugClassesToCompileJar
> Task :app:compileDebugUnitTestKotlin FROM-CACHE
> Task :app:compileDebugUnitTestJavaWithJavac NO-SOURCE
> Task :app:compressDebugUnitTestJavaRes FROM-CACHE
> Task :app:extractDebugUnitTestJavaRes
> Task :app:testDebugUnitTest FROM-CACHE
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_7-1797144509710.json

BUILD SUCCESSFUL in 1s
25 actionable tasks: 3 executed, 4 from cache, 18 up-to-date
```

## ci-logs-android/uniffi.log
```
[1m[33mwarning[0m[1m: unused workspace dependency `tg-crypto`[0m
  [1m[94m--> [0mCargo.toml:27:1
   [1m[94m|[0m
[1m[94m27[0m [1m[94m|[0m tg-crypto = { path = "crates/tg-crypto", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^^^[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mnote[0m: `cargo::unused_workspace_dependencies` is set to `warn` by default
[1m[96mhelp[0m: consider removing the workspace dependency `tg-crypto`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-pool`[0m
  [1m[94m--> [0mCargo.toml:28:1
   [1m[94m|[0m
[1m[94m28[0m [1m[94m|[0m tg-pool = { path = "crates/tg-pool", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-pool`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-sync`[0m
  [1m[94m--> [0mCargo.toml:29:1
   [1m[94m|[0m
[1m[94m29[0m [1m[94m|[0m tg-sync = { path = "crates/tg-sync", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-sync`
[1m[33mwarning[0m: workspace (manifest) generated 3 warnings
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m strsim v0.11.1
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m clap v4.6.10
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
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m minimal-lexical v0.2.1
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m nom v7.1.3
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m unicode-width v0.2.3
[1m[92m   Compiling[0m termcolor v1.4.1
[1m[92m   Compiling[0m smawk v0.3.3
[1m[92m   Compiling[0m scroll v0.12.0
[1m[92m   Compiling[0m textwrap v0.16.4
[1m[92m   Compiling[0m codespan-reporting v0.13.1
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m goblin v0.8.2
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m askama v0.16.1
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
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 37.88s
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
   785704  1981-01-01 01:01   lib/arm64-v8a/libtg_ffi.so

abis: arm64-v8a

### Size
-rw-r--r-- 1 runner runner 14598295 Dec 13 06:48 apk/app-debug.apk

### zipalign
14579131 kotlin/ranges/ranges.kotlin_builtins (OK - compressed)
14580579 kotlin/reflect/reflect.kotlin_builtins (OK - compressed)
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
[0m[0m[1m[32m    Scanning[0m Cargo.lock for vulnerabilities (133 crate dependencies)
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
         │   │       │   ├── tg-stream v0.1.0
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
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:67:1
   [0m[36m│[0m  
[0m[36m67[0m [0m[36m│[0m [0m[33m╭[0m [0m[33mrand_core 0.9.5 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m68[0m [0m[36m│[0m [0m[33m│[0m [0m[33mrand_core 0.10.1 registry+https://github.com/rust-lang/crates.io-index[0m
   [0m[36m│[0m [0m[33m╰[0m[0m[33m──────────────────────────────────────────────────────────────────────┘ lock entries[0m
   [0m[36m│[0m  
   [0m[36m├[0m rand_core v0.9.5
     ├── rand v0.9.5
     │   ├── tg-core-keys v0.1.0
     │   │   └── tg-ffi v0.1.0
     │   └── tg-crypto v0.1.0
     └── rand_chacha v0.9.0
         └── rand v0.9.5 (*)
   [0m[36m├[0m rand_core v0.10.1
     ├── crypto-common v0.2.2
     │   ├── aead v0.6.1
     │   │   └── chacha20poly1305 v0.11.0
     │   │       ├── tg-core-keys v0.1.0
     │   │       │   └── tg-ffi v0.1.0
     │   │       └── tg-crypto v0.1.0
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
     │   │       │   ├── tg-stream v0.1.0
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
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:84:1
   [0m[36m│[0m  
[0m[36m84[0m [0m[36m│[0m [0m[33m╭[0m [0m[33msyn 2.0.119 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m85[0m [0m[36m│[0m [0m[33m│[0m [0m[33msyn 3.0.10 registry+https://github.com/rust-lang/crates.io-index[0m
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
     │       ├── tg-chunk v0.1.0
     │       │   ├── tg-ffi v0.1.0 (*)
     │       │   ├── tg-stream v0.1.0
     │       │   └── tg-transfer v0.1.0
     │       │       └── tg-ffi v0.1.0 (*)
     │       ├── uniffi_bindgen v0.33.0 (*)
     │       ├── uniffi_macros v0.33.0
     │       │   └── uniffi v0.33.0 (*)
     │       └── uniffi_parse_rs v0.33.0
     │           └── uniffi_bindgen v0.33.0 (*)
     └── thiserror-impl v2.0.21
         └── thiserror v2.0.21
             ├── cargo_metadata v0.23.1 (*)
             └── uniffi_parse_rs v0.33.0 (*)

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:14:6
   [0m[36m│[0m
[0m[36m14[0m [0m[36m│[0m     "[0m[33m0BSD[0m",
   [0m[36m│[0m      [0m[33m━━━━[0m [0m[33munmatched license allowance[0m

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

advisories [32mok[0m, bans [32mok[0m, licenses [32mok[0m, sources [32mok[0m
```

## ci-logs-verify/clippy.log
```
[1m[92m  Downloaded[0m chacha20poly1305 v0.11.0
[1m[92m  Downloaded[0m hmac v0.13.0
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m const-oid v0.10.3
[1m[92m  Downloaded[0m rand v0.9.5
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m    Checking[0m rand_core v0.10.1
[1m[92m    Checking[0m typenum v1.20.1
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m    Checking[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m    Checking[0m cmov v0.5.4
[1m[92m    Checking[0m crypto-common v0.2.2
[1m[92m    Checking[0m ctutils v0.4.9
[1m[92m    Checking[0m block-buffer v0.12.2
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m    Checking[0m const-oid v0.10.3
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m    Checking[0m digest v0.11.3
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m sha2 v0.11.3
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m    Checking[0m inout v0.2.6
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m    Checking[0m heck v0.5.0
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m    Checking[0m nom v7.1.3
[1m[92m    Checking[0m ppv-lite86 v0.2.21
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m    Checking[0m rand_core v0.9.5
[1m[92m    Checking[0m cipher v0.5.2
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m universal-hash v0.6.1
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m poly1305 v0.9.1
[1m[92m    Checking[0m chacha20 v0.10.2
[1m[92m    Checking[0m rand_chacha v0.9.0
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m aead v0.6.1
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m askama v0.16.1
[1m[92m    Checking[0m chacha20poly1305 v0.11.0
[1m[92m    Checking[0m rand v0.9.5
[1m[92m    Checking[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m zeroize v1.9.2
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m hmac v0.13.0
[1m[92m    Checking[0m blake2 v0.11.0
[1m[92m    Checking[0m base64ct v1.8.3
[1m[92m    Checking[0m argon2 v0.6.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m hkdf v0.13.0
[1m[92m    Checking[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m    Checking[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m    Checking[0m tg-crypto v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-crypto)
[1m[92m    Checking[0m tg-stream v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-stream)
[1m[92m    Checking[0m tg-sync v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync)
[1m[92m    Checking[0m tg-pool v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-pool)
[1m[92m    Checking[0m tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)
[1m[91merror[0m[1m: this `impl` can be derived[0m
   [1m[94m--> [0mcrates/tg-telegram/src/lib.rs:129:1
    [1m[94m|[0m
[1m[94m129[0m [1m[94m|[0m [1m[91m/[0m impl Default for AuthState {
[1m[94m130[0m [1m[94m|[0m [1m[91m|[0m     fn default() -> Self {
[1m[94m131[0m [1m[94m|[0m [1m[91m|[0m         Self::Fresh
[1m[94m132[0m [1m[94m|[0m [1m[91m|[0m     }
[1m[94m133[0m [1m[94m|[0m [1m[91m|[0m }
    [1m[94m|[0m [1m[91m|_^[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mhelp[0m: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#derivable_impls
    [1m[94m= [0m[1mnote[0m: `-D clippy::derivable-impls` implied by `-D warnings`
    [1m[94m= [0m[1mhelp[0m: to override `-D warnings` add `#[allow(clippy::derivable_impls)]`
[1m[96mhelp[0m: replace the manual implementation with a derive attribute and mark the default variant
    [1m[94m|[0m
[1m[94m104[0m [92m+ #[derive(Default)][0m
[1m[94m105[0m [1m[94m|[0m pub enum AuthState {
[1m[94m106[0m [1m[94m|[0m     /// Nothing sent yet.
[1m[94m107[0m [92m~ [0m    [92m#[default][0m
[1m[94m108[0m [92m~     [0mFresh,
    [1m[94m|[0m

[1m[91merror[0m[1m: match expression looks like `matches!` macro[0m
   [1m[94m--> [0mcrates/tg-telegram/src/lib.rs:207:17
    [1m[94m|[0m
[1m[94m207[0m [1m[94m|[0m       let legal = match (&from, &to) {
    [1m[94m|[0m [1m[91m _________________^[0m
[1m[94m208[0m [1m[94m|[0m [1m[91m|[0m         (AuthState::Fresh, AuthState::CodeRequested { .. }) => true,
[1m[94m209[0m [1m[94m|[0m [1m[91m|[0m         (AuthState::CodeRequested { .. }, AuthState::PasswordRequired { .. }) => true,
[1m[94m210[0m [1m[94m|[0m [1m[91m|[0m         (AuthState::CodeRequested { .. }, AuthState::Authorized { .. }) => true,
[1m[94m...[0m   [1m[91m|[0m
[1m[94m213[0m [1m[94m|[0m [1m[91m|[0m         _ => false,
[1m[94m214[0m [1m[94m|[0m [1m[91m|[0m     };
    [1m[94m|[0m [1m[91m|_____^[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mhelp[0m: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#match_like_matches_macro
    [1m[94m= [0m[1mnote[0m: `-D clippy::match-like-matches-macro` implied by `-D warnings`
    [1m[94m= [0m[1mhelp[0m: to override `-D warnings` add `#[allow(clippy::match_like_matches_macro)]`
[1m[96mhelp[0m: use `matches!` directly
    [1m[94m|[0m
[1m[94m207[0m [91m- [0m    let legal = [91mmatch (&from, &to) {[0m
[1m[94m208[0m [91m-         (AuthState::Fresh, AuthState::CodeRequested { .. }) => true,[0m
[1m[94m209[0m [91m-         (AuthState::CodeRequested { .. }, AuthState::PasswordRequired { .. }) => true,[0m
[1m[94m210[0m [91m-         (AuthState::CodeRequested { .. }, AuthState::Authorized { .. }) => true,[0m
[1m[94m211[0m [91m-         (AuthState::PasswordRequired { .. }, AuthState::Authorized { .. }) => true,[0m
[1m[94m212[0m [91m-         (_, AuthState::Failed { .. }) => true,[0m
[1m[94m213[0m [91m-         _ => false,[0m
[1m[94m214[0m [91m-     }[0m;
[1m[94m207[0m [92m+ [0m    let legal = [92mmatches!((&from, &to), (AuthState::Fresh, AuthState::CodeRequested { .. }) | (AuthState::CodeRequested { .. }, AuthState::PasswordRequired { .. }) | (AuthState::CodeRequested { .. }, AuthState::Authorized { .. }) | (AuthState::PasswordRequired { .. }, AuthState::Authorized { .. }) | (_, AuthState::Failed { .. }))[0m;
    [1m[94m|[0m

[1m[91merror[0m: could not compile `tg-telegram` (lib test) due to 2 previous errors
[1m[33mwarning[0m: build failed, waiting for other jobs to finish...
[1m[91merror[0m: could not compile `tg-telegram` (lib) due to 2 previous errors
```

## ci-logs-verify/fmt.log
```
```

