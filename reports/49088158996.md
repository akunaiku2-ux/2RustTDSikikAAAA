# CI report run 49088158996

- commit: `633be5130e3b74e236826aa952742e6dc771fbf8`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: success
- android-debug: failure
- apk-verify: skipped

## Failing steps
```
## verify (rust + kotlin jvm)
  - Android lint
## android-debug (arm64-v8a)
  - Android lint
```

## Test result lines
```
ci-logs/ci-logs-verify/test.log:test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.23s
ci-logs/ci-logs-verify/test.log:test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.63s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s
ci-logs/ci-logs-verify/test.log:test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
ci-logs/ci-logs-verify/test.log:test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ci-logs/ci-logs-verify/test.log:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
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
> Task :app:mapDebugSourceSetPaths
> Task :app:mergeLibDexDebug
> Task :app:mergeDebugJavaResource
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :app:processDebugMainManifest
> Task :app:processDebugManifest
> Task :app:mergeDebugJniLibFolders
> Task :app:mergeDebugResources
> Task :app:mergeDebugNativeLibs
> Task :app:validateSigningDebug
> Task :app:processDebugManifestForPackage
> Task :app:stripDebugDebugSymbols
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:processDebugResources
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797151245279.json

BUILD SUCCESSFUL in 2m 30s
36 actionable tasks: 36 executed
```

## ci-logs-android/cargo-ndk.log
```
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-sync`
[1m[33mwarning[0m: workspace (manifest) generated 3 warnings
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m aead v0.6.1
[1m[92m  Downloaded[0m argon2 v0.6.0
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m cfg-if v1.0.5
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m askama_macros v0.16.1
[1m[92m  Downloaded[0m cipher v0.5.2
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m block-buffer v0.12.2
[1m[92m  Downloaded[0m chacha20 v0.10.2
[1m[92m  Downloaded[0m chacha20poly1305 v0.11.0
[1m[92m  Downloaded[0m cmov v0.5.4
[1m[92m  Downloaded[0m digest v0.11.3
[1m[92m  Downloaded[0m base64ct v1.8.3
[1m[92m  Downloaded[0m blake2 v0.11.0
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m const-oid v0.10.3
[1m[92m  Downloaded[0m cpufeatures v0.3.2
[1m[92m  Downloaded[0m crypto-common v0.2.2
[1m[92m  Downloaded[0m ctutils v0.4.9
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m rand_chacha v0.9.0
[1m[92m  Downloaded[0m universal-hash v0.6.1
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m hybrid-array v0.4.16
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m inout v0.2.6
[1m[92m  Downloaded[0m ppv-lite86 v0.2.21
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m zeroize v1.9.2
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m uniffi_pipeline v0.33.0
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m rand_core v0.10.1
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m zerocopy v0.8.66
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m heck v0.5.0
[1m[92m  Downloaded[0m password-hash v0.6.1
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m poly1305 v0.9.1
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m sha2 v0.11.3
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m termcolor v1.4.1
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m uniffi v0.33.0
[1m[92m  Downloaded[0m uniffi_meta v0.33.0
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m phc v0.6.1
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m rand_core v0.9.5
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m getrandom v0.3.4
[1m[92m  Downloaded[0m hmac v0.13.0
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m rand v0.9.5
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m hkdf v0.13.0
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
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m rand_core v0.10.1
[1m[92m   Compiling[0m typenum v1.20.1
[1m[92m   Compiling[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m cmov v0.5.4
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m ctutils v0.4.9
[1m[92m   Compiling[0m crypto-common v0.2.2
[1m[92m   Compiling[0m block-buffer v0.12.2
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m const-oid v0.10.3
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m digest v0.11.3
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m inout v0.2.6
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m rand_core v0.9.5
[1m[92m   Compiling[0m sha2 v0.11.3
[1m[92m   Compiling[0m cipher v0.5.2
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m ppv-lite86 v0.2.21
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m universal-hash v0.6.1
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m poly1305 v0.9.1
[1m[92m   Compiling[0m rand_chacha v0.9.0
[1m[92m   Compiling[0m chacha20 v0.10.2
[1m[92m   Compiling[0m aead v0.6.1
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m blake2 v0.11.0
[1m[92m   Compiling[0m hmac v0.13.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m base64ct v1.8.3
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m argon2 v0.6.0
[1m[92m   Compiling[0m hkdf v0.13.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m chacha20poly1305 v0.11.0
[1m[92m   Compiling[0m rand v0.9.5
[1m[92m   Compiling[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m zeroize v1.9.2
[1m[92m   Compiling[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m   Compiling[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 30.04s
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
> Task :app:generateDebugAndroidTestLintModel UP-TO-DATE
> Task :app:extractProguardFiles UP-TO-DATE
> Task :app:generateDebugLintReportModel UP-TO-DATE
> Task :app:preDebugUnitTestBuild UP-TO-DATE
> Task :app:generateDebugUnitTestLintModel UP-TO-DATE
> Task :app:lintAnalyzeDebug UP-TO-DATE
> Task :app:lintAnalyzeDebugAndroidTest UP-TO-DATE
> Task :app:lintAnalyzeDebugUnitTest UP-TO-DATE
> Task :app:lintReportDebug UP-TO-DATE

> Task :app:lintDebug FAILED
Lint found 1 error, 10 warnings. First failure:

/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/ui/drive/DriveScreen.kt:156: Error: Reading locale in a non-observable way in a composable function [NonObservableLocale from androidx.compose.ui]
                    Format.bytes(file.sizeBytes, Locale.getDefault()),
                                                 ~~~~~~~~~~~~~~~~~~~

   Explanation for issues of type "NonObservableLocale":
   Calling java.util.Locale.getDefault(),
   android.os.LocaleList.getAdjustedDefault() or
   androidx.core.os.LocaleListCompat.getAdjustedDefault() within a composable
   function is not recommended. Calling these functions does not read
   observable state and will not be updated if the user changes the locale.
   This can lead to subtle bugs in your UI where the wrong locale is used for
   formatting dates, times, numbers, and other locale-sensitive information.
   To fix this, you should use
   androidx.compose.ui.platform.LocalLocale.current.platformLocale instead.
   This will ensure that your UI is always up-to-date with the current
   locale.

   Vendor: Jetpack Compose
   Identifier: androidx.compose.ui
   Feedback: https://issuetracker.google.com/issues/new?component=612128


The full lint text report is located at:
  /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/intermediates/lint_intermediate_text_report/debug/lintReportDebug/lint-results-debug.txt
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_8-1797151467579.json

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:lintDebug' (registered by plugin 'com.android.internal.application').
> Lint found errors in the project; aborting build.
  
  Fix the issues identified by lint, or create a baseline to see only new errors.
  To create a baseline, run `gradlew updateLintBaseline` after adding the following to the module's build.gradle file:
  ```
  android {
      lint {
          baseline = file("lint-baseline.xml")
      }
  }
  ```
  For more details, see https://developer.android.com/studio/write/lint#snapshot
  
  Lint found 1 error, 10 warnings. First failure:
  
  /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/ui/drive/DriveScreen.kt:156: Error: Reading locale in a non-observable way in a composable function [NonObservableLocale from androidx.compose.ui]
                      Format.bytes(file.sizeBytes, Locale.getDefault()),
                                                   ~~~~~~~~~~~~~~~~~~~
  
     Explanation for issues of type "NonObservableLocale":
     Calling java.util.Locale.getDefault(),
     android.os.LocaleList.getAdjustedDefault() or
     androidx.core.os.LocaleListCompat.getAdjustedDefault() within a composable
     function is not recommended. Calling these functions does not read
     observable state and will not be updated if the user changes the locale.
     This can lead to subtle bugs in your UI where the wrong locale is used for
     formatting dates, times, numbers, and other locale-sensitive information.
     To fix this, you should use
     androidx.compose.ui.platform.LocalLocale.current.platformLocale instead.
     This will ensure that your UI is always up-to-date with the current
     locale.
  
     Vendor: Jetpack Compose
     Identifier: androidx.compose.ui
     Feedback: https://issuetracker.google.com/issues/new?component=612128
  
  
  The full lint text report is located at:
    /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/intermediates/lint_intermediate_text_report/debug/lintReportDebug/lint-results-debug.txt

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 1s
27 actionable tasks: 1 executed, 26 up-to-date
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
> Task :app:bundleDebugClassesToCompileJar
> Task :app:bundleDebugClassesToRuntimeJar
> Task :app:javaPreCompileDebugUnitTest FROM-CACHE
> Task :app:compressDebugJavaRes UP-TO-DATE
> Task :app:compileDebugUnitTestKotlin
> Task :app:compileDebugUnitTestJavaWithJavac NO-SOURCE
> Task :app:compressDebugUnitTestJavaRes
> Task :app:extractDebugUnitTestJavaRes
> Task :app:testDebugUnitTest
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_7-1797151386557.json

BUILD SUCCESSFUL in 7s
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
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m strsim v0.11.1
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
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
[1m[92m   Compiling[0m textwrap v0.16.4
[1m[92m   Compiling[0m scroll v0.12.0
[1m[92m   Compiling[0m codespan-reporting v0.13.1
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m askama v0.16.1
[1m[92m   Compiling[0m goblin v0.8.2
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 44.56s
[1m[92m     Running[0m `target/debug/uniffi-bindgen generate target/aarch64-linux-android/debug/libtg_ffi.so --language kotlin --out-dir android/app/build/generated/uniffi/kotlin`
Code generation complete, formatting with ktlint (use --no-format to disable)
Warning: Unable to auto-format tg_ffi.kt using ktlint: Os { code: 2, kind: NotFound, message: "No such file or directory" }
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
     │   │       │   ├── tg-index v0.1.0
     │   │       │   ├── tg-server v0.1.0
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
      │       │                   └── tg-index v0.1.0 (*)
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

[0m[1m[38;5;11mwarning[license-not-encountered][0m[1m: license was not encountered[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/deny.toml:14:6
   [0m[36m│[0m
[0m[36m14[0m [0m[36m│[0m     "[0m[33m0BSD[0m",
   [0m[36m│[0m      [0m[33m━━━━[0m [0m[33munmatched license allowance[0m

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

advisories [32mok[0m, bans [32mok[0m, licenses [32mok[0m, sources [32mok[0m
```

## ci-logs-verify/check-android.log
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
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m    Checking[0m rand_core v0.10.1
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m    Checking[0m typenum v1.20.1
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m    Checking[0m cmov v0.5.4
[1m[92m    Checking[0m ctutils v0.4.9
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m    Checking[0m const-oid v0.10.3
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m foldhash v0.2.0
[1m[92m    Checking[0m hashbrown v0.17.2
[1m[92m    Checking[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m    Checking[0m pin-project-lite v0.2.19
[1m[92m    Checking[0m crypto-common v0.2.2
[1m[92m    Checking[0m block-buffer v0.12.2
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m    Checking[0m errno v0.3.15
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m    Checking[0m futures-core v0.3.34
[1m[92m    Checking[0m digest v0.11.3
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m    Checking[0m equivalent v1.0.3
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m    Checking[0m indexmap v2.15.0
[1m[92m    Checking[0m sha2 v0.11.3
[1m[92m    Checking[0m mio v1.2.6
[1m[92m    Checking[0m socket2 v0.6.7
[1m[92m    Checking[0m heck v0.5.0
[1m[92m    Checking[0m unicode-ident v1.0.27
[1m[92m    Checking[0m tokio v1.54.2
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m    Checking[0m inout v0.2.6
[1m[92m    Checking[0m http v1.6.0
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m    Checking[0m winnow v1.0.5
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m    Checking[0m smallvec v1.16.6
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m http-body v1.1.0
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m nom v7.1.3
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m   Compiling[0m httparse v1.10.1
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m rand_core v0.9.5
[1m[92m    Checking[0m syn v2.0.119
[1m[92m    Checking[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m    Checking[0m cipher v0.5.2
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m universal-hash v0.6.1
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m tower-service v0.3.3
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m tracing-core v0.1.37
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m tracing v0.1.44
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m ppv-lite86 v0.2.21
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m rand_chacha v0.9.0
[1m[92m    Checking[0m poly1305 v0.9.1
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m chacha20 v0.10.2
[1m[92m    Checking[0m askama v0.16.1
[1m[92m   Compiling[0m libsqlite3-sys v0.41.0
[1m[92m    Checking[0m aead v0.6.1
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m futures-task v0.3.34
[1m[92m    Checking[0m atomic-waker v1.1.2
[1m[92m    Checking[0m slab v0.4.12
[1m[92m    Checking[0m percent-encoding v2.3.2
[1m[92m    Checking[0m httpdate v1.0.3
[1m[92m    Checking[0m sync_wrapper v1.0.3
[1m[92m    Checking[0m tower-layer v0.3.3
[1m[92m    Checking[0m glob v0.3.4
[1m[92m    Checking[0m hyper v1.13.1
[1m[92m    Checking[0m form_urlencoded v1.2.3
[1m[92m    Checking[0m futures-util v0.3.34
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m chacha20poly1305 v0.11.0
[1m[92m    Checking[0m rand v0.9.5
[1m[92m    Checking[0m http-body-util v0.1.5
[1m[92m    Checking[0m blake2 v0.11.0
[1m[92m    Checking[0m hmac v0.13.0
[1m[92m    Checking[0m hashlink v0.12.3
[1m[92m    Checking[0m fallible-streaming-iterator v0.1.9
[1m[92m    Checking[0m base64ct v1.8.3
[1m[92m    Checking[0m futures-sink v0.3.34
[1m[92m    Checking[0m zeroize v1.9.2
[1m[92m    Checking[0m ryu v1.0.23
[1m[92m    Checking[0m mime v0.3.18
[1m[92m    Checking[0m fallible-iterator v0.3.0
[1m[92m    Checking[0m axum-core v0.5.6
[1m[92m    Checking[0m serde_urlencoded v0.7.1
[1m[92m    Checking[0m argon2 v0.6.0
[1m[92m    Checking[0m tokio-util v0.7.20
[1m[92m    Checking[0m hkdf v0.13.0
[1m[92m    Checking[0m tower v0.5.3
[1m[92m    Checking[0m hyper-util v0.1.22
[1m[92m    Checking[0m serde_path_to_error v0.1.20
[1m[92m    Checking[0m matchit v0.8.4
[1m[92m    Checking[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m    Checking[0m axum v0.8.9
[1m[92m    Checking[0m tokio-stream v0.1.19
[1m[92m    Checking[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m    Checking[0m tg-stream v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-stream)
[1m[92m    Checking[0m tg-crypto v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-crypto)
[1m[92m    Checking[0m tg-pool v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-pool)
[1m[92m    Checking[0m tg-sync v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync)
[1m[92m    Checking[0m tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)
[1m[92m    Checking[0m rusqlite v0.44.0
[1m[92m    Checking[0m tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)
[1m[92m    Checking[0m tg-index v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-index)
[1m[92m    Checking[0m tg-server v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-server)
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 23.81s
```

## ci-logs-verify/check-linux.log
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
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m    Checking[0m rand_core v0.10.1
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m    Checking[0m typenum v1.20.1
[1m[92m    Checking[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m    Checking[0m crypto-common v0.2.2
[1m[92m    Checking[0m cmov v0.5.4
[1m[92m    Checking[0m ctutils v0.4.9
[1m[92m    Checking[0m block-buffer v0.12.2
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m    Checking[0m foldhash v0.2.0
[1m[92m    Checking[0m const-oid v0.10.3
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m digest v0.11.3
[1m[92m    Checking[0m hashbrown v0.17.2
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m    Checking[0m pin-project-lite v0.2.19
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m    Checking[0m log v0.4.35
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m futures-core v0.3.34
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m equivalent v1.0.3
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m    Checking[0m sha2 v0.11.3
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m   Compiling[0m tokio-macros v2.7.2
[1m[92m    Checking[0m mio v1.2.6
[1m[92m    Checking[0m socket2 v0.6.7
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m    Checking[0m unicode-ident v1.0.27
[1m[92m    Checking[0m heck v0.5.0
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m    Checking[0m tokio v1.54.2
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m    Checking[0m http v1.6.0
[1m[92m    Checking[0m inout v0.2.6
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m find-msvc-tools v0.1.18
[1m[92m   Compiling[0m shlex v2.0.1
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m smallvec v1.16.6
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m nom v7.1.3
[1m[92m   Compiling[0m cc v1.14.0
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m    Checking[0m http-body v1.1.0
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m   Compiling[0m vcpkg v0.2.15
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m   Compiling[0m httparse v1.10.1
[1m[92m   Compiling[0m pkg-config v0.3.34
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m libsqlite3-sys v0.41.0
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m rand_core v0.9.5
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m ppv-lite86 v0.2.21
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m    Checking[0m cipher v0.5.2
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m universal-hash v0.6.1
[1m[92m    Checking[0m tower-service v0.3.3
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m tracing-core v0.1.37
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m tracing v0.1.44
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m    Checking[0m poly1305 v0.9.1
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m chacha20 v0.10.2
[1m[92m    Checking[0m askama v0.16.1
[1m[92m    Checking[0m rand_chacha v0.9.0
[1m[92m    Checking[0m aead v0.6.1
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m glob v0.3.4
[1m[92m    Checking[0m futures-task v0.3.34
[1m[92m    Checking[0m atomic-waker v1.1.2
[1m[92m    Checking[0m slab v0.4.12
[1m[92m    Checking[0m percent-encoding v2.3.2
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m httpdate v1.0.3
[1m[92m    Checking[0m sync_wrapper v1.0.3
[1m[92m    Checking[0m tower-layer v0.3.3
[1m[92m    Checking[0m hyper v1.13.1
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m form_urlencoded v1.2.3
[1m[92m    Checking[0m futures-util v0.3.34
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m chacha20poly1305 v0.11.0
[1m[92m    Checking[0m rand v0.9.5
[1m[92m    Checking[0m http-body-util v0.1.5
[1m[92m    Checking[0m hashlink v0.12.3
[1m[92m    Checking[0m blake2 v0.11.0
[1m[92m    Checking[0m hmac v0.13.0
[1m[92m    Checking[0m zeroize v1.9.2
[1m[92m    Checking[0m base64ct v1.8.3
[1m[92m    Checking[0m futures-sink v0.3.34
[1m[92m    Checking[0m ryu v1.0.23
[1m[92m    Checking[0m fallible-iterator v0.3.0
[1m[92m    Checking[0m fallible-streaming-iterator v0.1.9
[1m[92m    Checking[0m mime v0.3.18
[1m[92m    Checking[0m axum-core v0.5.6
[1m[92m    Checking[0m serde_urlencoded v0.7.1
[1m[92m    Checking[0m tokio-util v0.7.20
[1m[92m    Checking[0m argon2 v0.6.0
[1m[92m    Checking[0m hkdf v0.13.0
[1m[92m    Checking[0m tower v0.5.3
[1m[92m    Checking[0m hyper-util v0.1.22
[1m[92m    Checking[0m serde_path_to_error v0.1.20
[1m[92m    Checking[0m matchit v0.8.4
[1m[92m    Checking[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m    Checking[0m axum v0.8.9
[1m[92m    Checking[0m tokio-stream v0.1.19
[1m[92m    Checking[0m tg-stream v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-stream)
[1m[92m    Checking[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m    Checking[0m tg-crypto v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-crypto)
[1m[92m    Checking[0m tg-sync v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync)
[1m[92m    Checking[0m tg-pool v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-pool)
[1m[92m    Checking[0m tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)
[1m[92m    Checking[0m tg-server v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-server)
[1m[92m    Checking[0m rusqlite v0.44.0
[1m[92m    Checking[0m tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)
[1m[92m    Checking[0m tg-index v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-index)
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 37.90s
```

## ci-logs-verify/clippy.log
```
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m sha2 v0.11.3
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m tokio-stream v0.1.19
[1m[92m  Downloaded[0m tracing-core v0.1.37
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m socket2 v0.6.7
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m tower v0.5.3
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m tokio-util v0.7.20
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m vcpkg v0.2.15
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m tracing v0.1.44
[1m[92m  Downloaded[0m zerocopy v0.8.66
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
[1m[92m    Checking[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m    Checking[0m crypto-common v0.2.2
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m    Checking[0m cmov v0.5.4
[1m[92m    Checking[0m ctutils v0.4.9
[1m[92m    Checking[0m block-buffer v0.12.2
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m    Checking[0m const-oid v0.10.3
[1m[92m    Checking[0m digest v0.11.3
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m foldhash v0.2.0
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m    Checking[0m hashbrown v0.17.2
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m    Checking[0m sha2 v0.11.3
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m pin-project-lite v0.2.19
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m    Checking[0m futures-core v0.3.34
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m    Checking[0m inout v0.2.6
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m    Checking[0m smallvec v1.16.6
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m tokio-macros v2.7.2
[1m[92m    Checking[0m mio v1.2.6
[1m[92m    Checking[0m socket2 v0.6.7
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m shlex v2.0.1
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m   Compiling[0m find-msvc-tools v0.1.18
[1m[92m   Compiling[0m cc v1.14.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m    Checking[0m ppv-lite86 v0.2.21
[1m[92m    Checking[0m nom v7.1.3
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m tokio v1.54.2
[1m[92m    Checking[0m rand_core v0.9.5
[1m[92m    Checking[0m cipher v0.5.2
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m http v1.6.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m universal-hash v0.6.1
[1m[92m   Compiling[0m vcpkg v0.2.15
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m   Compiling[0m pkg-config v0.3.34
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m libsqlite3-sys v0.41.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m http-body v1.1.0
[1m[92m    Checking[0m poly1305 v0.9.1
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m chacha20 v0.10.2
[1m[92m    Checking[0m rand_chacha v0.9.0
[1m[92m    Checking[0m aead v0.6.1
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m   Compiling[0m httparse v1.10.1
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m chacha20poly1305 v0.11.0
[1m[92m    Checking[0m rand v0.9.5
[1m[92m    Checking[0m askama v0.16.1
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m tower-service v0.3.3
[1m[92m    Checking[0m tracing-core v0.1.37
[1m[92m    Checking[0m zeroize v1.9.2
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m tracing v0.1.44
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m hashlink v0.12.3
[1m[92m    Checking[0m hmac v0.13.0
[1m[92m    Checking[0m blake2 v0.11.0
[1m[92m    Checking[0m fallible-iterator v0.3.0
[1m[92m    Checking[0m fallible-streaming-iterator v0.1.9
[1m[92m    Checking[0m httpdate v1.0.3
[1m[92m    Checking[0m futures-task v0.3.34
[1m[92m    Checking[0m atomic-waker v1.1.2
[1m[92m    Checking[0m sync_wrapper v1.0.3
[1m[92m    Checking[0m slab v0.4.12
[1m[92m    Checking[0m tower-layer v0.3.3
[1m[92m    Checking[0m base64ct v1.8.3
[1m[92m    Checking[0m percent-encoding v2.3.2
[1m[92m    Checking[0m form_urlencoded v1.2.3
[1m[92m    Checking[0m argon2 v0.6.0
[1m[92m    Checking[0m futures-util v0.3.34
[1m[92m    Checking[0m hyper v1.13.1
[1m[92m    Checking[0m hkdf v0.13.0
[1m[92m    Checking[0m http-body-util v0.1.5
[1m[92m    Checking[0m mime v0.3.18
[1m[92m    Checking[0m ryu v1.0.23
[1m[92m    Checking[0m futures-sink v0.3.34
[1m[92m    Checking[0m serde_urlencoded v0.7.1
[1m[92m    Checking[0m tokio-util v0.7.20
[1m[92m    Checking[0m axum-core v0.5.6
[1m[92m    Checking[0m hyper-util v0.1.22
[1m[92m    Checking[0m tower v0.5.3
[1m[92m    Checking[0m serde_path_to_error v0.1.20
[1m[92m    Checking[0m matchit v0.8.4
[1m[92m    Checking[0m tokio-stream v0.1.19
[1m[92m    Checking[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m    Checking[0m axum v0.8.9
[1m[92m    Checking[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m    Checking[0m tg-stream v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-stream)
[1m[92m    Checking[0m tg-crypto v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-crypto)
[1m[92m    Checking[0m tg-sync v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync)
[1m[92m    Checking[0m tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)
[1m[92m    Checking[0m tg-pool v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-pool)
[1m[92m    Checking[0m tg-server v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-server)
[1m[92m    Checking[0m rusqlite v0.44.0
[1m[92m    Checking[0m tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)
[1m[92m    Checking[0m tg-index v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-index)
[1m[92m    Checking[0m uniffi v0.33.0
[1m[92m    Checking[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Checking[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 35.74s
```

## ci-logs-verify/fmt.log
```
```

## ci-logs-verify/gradle-lint.log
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
> Task :app:generateDebugAndroidTestLintModel UP-TO-DATE
> Task :app:extractProguardFiles UP-TO-DATE
> Task :app:generateDebugLintReportModel UP-TO-DATE
> Task :app:preDebugUnitTestBuild UP-TO-DATE
> Task :app:generateDebugUnitTestLintModel UP-TO-DATE
> Task :app:lintAnalyzeDebug UP-TO-DATE
> Task :app:lintAnalyzeDebugAndroidTest UP-TO-DATE
> Task :app:lintAnalyzeDebugUnitTest UP-TO-DATE
> Task :app:lintReportDebug UP-TO-DATE

> Task :app:lintDebug FAILED
Lint found 1 error, 10 warnings. First failure:

/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/ui/drive/DriveScreen.kt:156: Error: Reading locale in a non-observable way in a composable function [NonObservableLocale from androidx.compose.ui]
                    Format.bytes(file.sizeBytes, Locale.getDefault()),
                                                 ~~~~~~~~~~~~~~~~~~~

   Explanation for issues of type "NonObservableLocale":
   Calling java.util.Locale.getDefault(),
   android.os.LocaleList.getAdjustedDefault() or
   androidx.core.os.LocaleListCompat.getAdjustedDefault() within a composable
   function is not recommended. Calling these functions does not read
   observable state and will not be updated if the user changes the locale.
   This can lead to subtle bugs in your UI where the wrong locale is used for
   formatting dates, times, numbers, and other locale-sensitive information.
   To fix this, you should use
   androidx.compose.ui.platform.LocalLocale.current.platformLocale instead.
   This will ensure that your UI is always up-to-date with the current
   locale.

   Vendor: Jetpack Compose
   Identifier: androidx.compose.ui
   Feedback: https://issuetracker.google.com/issues/new?component=612128


The full lint text report is located at:
  /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/intermediates/lint_intermediate_text_report/debug/lintReportDebug/lint-results-debug.txt
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_13-1797151517366.json

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:lintDebug' (registered by plugin 'com.android.internal.application').
> Lint found errors in the project; aborting build.
  
  Fix the issues identified by lint, or create a baseline to see only new errors.
  To create a baseline, run `gradlew updateLintBaseline` after adding the following to the module's build.gradle file:
  ```
  android {
      lint {
          baseline = file("lint-baseline.xml")
      }
  }
  ```
  For more details, see https://developer.android.com/studio/write/lint#snapshot
  
  Lint found 1 error, 10 warnings. First failure:
  
  /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/java/app/tgcloud/drive/ui/drive/DriveScreen.kt:156: Error: Reading locale in a non-observable way in a composable function [NonObservableLocale from androidx.compose.ui]
                      Format.bytes(file.sizeBytes, Locale.getDefault()),
                                                   ~~~~~~~~~~~~~~~~~~~
  
     Explanation for issues of type "NonObservableLocale":
     Calling java.util.Locale.getDefault(),
     android.os.LocaleList.getAdjustedDefault() or
     androidx.core.os.LocaleListCompat.getAdjustedDefault() within a composable
     function is not recommended. Calling these functions does not read
     observable state and will not be updated if the user changes the locale.
     This can lead to subtle bugs in your UI where the wrong locale is used for
     formatting dates, times, numbers, and other locale-sensitive information.
     To fix this, you should use
     androidx.compose.ui.platform.LocalLocale.current.platformLocale instead.
     This will ensure that your UI is always up-to-date with the current
     locale.
  
     Vendor: Jetpack Compose
     Identifier: androidx.compose.ui
     Feedback: https://issuetracker.google.com/issues/new?component=612128
  
  
  The full lint text report is located at:
    /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/build/intermediates/lint_intermediate_text_report/debug/lintReportDebug/lint-results-debug.txt

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 1s
27 actionable tasks: 1 executed, 26 up-to-date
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
> Task :app:compileDebugJavaWithJavac NO-SOURCE
> Task :app:compressDebugJavaRes
> Task :app:bundleDebugClassesToCompileJar
> Task :app:bundleDebugClassesToRuntimeJar
> Task :app:compileDebugUnitTestKotlin
> Task :app:compileDebugUnitTestJavaWithJavac NO-SOURCE
> Task :app:compressDebugUnitTestJavaRes
> Task :app:extractDebugUnitTestJavaRes
> Task :app:testDebugUnitTest
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_12-1797151381559.json

BUILD SUCCESSFUL in 1m 13s
25 actionable tasks: 24 executed, 1 from cache
```

## ci-logs-verify/host-build.log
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
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m crypto-common v0.2.2
[1m[92m   Compiling[0m digest v0.11.3
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m rand_core v0.9.5
[1m[92m   Compiling[0m sha2 v0.11.3
[1m[92m   Compiling[0m universal-hash v0.6.1
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m cipher v0.5.2
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m chacha20 v0.10.2
[1m[92m   Compiling[0m poly1305 v0.9.1
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m rand_chacha v0.9.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m hmac v0.13.0
[1m[92m   Compiling[0m blake2 v0.11.0
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m aead v0.6.1
[1m[92m   Compiling[0m argon2 v0.6.0
[1m[92m   Compiling[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m chacha20poly1305 v0.11.0
[1m[92m   Compiling[0m hkdf v0.13.0
[1m[92m   Compiling[0m rand v0.9.5
[1m[92m   Compiling[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[92m   Compiling[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 8.47s
```

## ci-logs-verify/test.log
```

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-store/75d4b3afde26f66f/out/tg_store-75d4b3afde26f66f)

running 20 tests
test tests::fsck_is_clean_on_a_consistent_store ... ok
test tests::duplicate_paths_are_rejected ... ok
test tests::delete_removes_parts_too ... ok
test tests::fsck_reports_a_bad_sync_state ... ok
test tests::fsck_reports_a_missing_part ... ok
test tests::insert_and_fetch_round_trips ... ok
test tests::get_missing_file_is_none ... ok
test tests::list_is_newest_first_and_paginates ... ok
test tests::negative_values_are_rejected ... ok
test tests::oplog_is_ordered_and_incremental ... ok
test tests::parts_are_replaced_and_ordered ... ok
test tests::replace_parts_overwrites ... ok
test tests::schema_is_created_and_versioned ... ok
test tests::replace_parts_rejects_negative_values ... ok
test tests::sync_state_has_exactly_three_values ... ok
test tests::set_part_message_updates_one_part ... ok
test tests::sync_state_round_trips ... ok
test tests::wal_is_not_applicable_in_memory ... ok
test tests::set_sync_state_missing_file_is_an_error ... ok
test tests::a_file_on_disk_opens_with_the_same_schema ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-stream/6d8d913f8221eae9/out/tg_stream-6d8d913f8221eae9)

running 18 tests
test tests::a_malformed_header_falls_back_to_200 ... ok
test tests::a_range_spanning_chunks_sends_only_the_intersection ... ok
test tests::a_range_inside_one_chunk_reads_the_whole_chunk ... ok
test tests::a_multipart_header_falls_back_to_200 ... ok
test tests::a_reversed_range_is_416 ... ok
test tests::a_suffix_longer_than_the_file_serves_everything ... ok
test tests::a_zero_suffix_is_416 ... ok
test tests::an_empty_file_is_200_without_a_header ... ok
test tests::an_empty_file_is_416_with_a_header ... ok
test tests::a_suffix_range_starts_at_size_minus_n ... ok
test tests::an_empty_range_request_yields_no_reads ... ok
test tests::an_open_ended_range_runs_to_the_end ... ok
test tests::an_unsatisfiable_range_is_416 ... ok
test tests::reads_are_ordered_and_non_overlapping ... ok
test tests::reads_cover_exactly_the_requested_range ... ok
test tests::no_header_serves_the_whole_file ... ok
test tests::the_last_part_is_addressable ... ok
test tests::reads_stay_inside_one_part ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-sync/100ff1fb5b5858e7/out/tg_sync-100ff1fb5b5858e7)

running 13 tests
test tests::both_changed_is_a_conflict_and_asks ... ok
test tests::an_allowed_number_of_deletions_passes ... ok
test tests::folders_are_created_before_their_files ... ok
test tests::identical_sides_are_synced ... ok
test tests::a_mass_delete_is_refused ... ok
test tests::new_local_file_is_uploaded ... ok
test tests::local_change_is_uploaded ... ok
test tests::new_remote_file_is_downloaded ... ok
test tests::local_delete_removes_the_remote_file ... ok
test tests::remote_change_is_downloaded ... ok
test tests::remote_delete_removes_the_local_file ... ok
test tests::unknown_paths_are_ignored ... ok
test tests::uploads_run_before_downloads ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-telegram/841d83e8b2d8dc81/out/tg_telegram-841d83e8b2d8dc81)

running 13 tests
test tests::a_failed_flow_can_restart_but_authorized_cannot_advance ... ok
test tests::a_flood_wait_overrides_the_backoff ... ok
test tests::failed_is_reachable_from_any_active_state ... ok
test tests::a_bad_phone_is_rejected ... ok
test tests::giving_up_only_on_a_flood_wait_past_the_cap ... ok
test tests::non_flood_failures_back_off_exponentially ... ok
test tests::illegal_transitions_are_rejected ... ok
test tests::parses_flood_wait_names ... ok
test tests::login_can_skip_the_password ... ok
test tests::jitter_is_clamped_and_scales_with_randomness ... ok
test tests::phone_validation ... ok
test tests::the_delay_is_capped ... ok
test tests::the_happy_login_path ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/lib.rs (target/debug/build/tg-transfer/71a8dd1ac5e432ad/out/tg_transfer-71a8dd1ac5e432ad)

running 21 tests
test tests::a_complete_transfer_has_no_steps ... ok
test tests::done_bytes_counts_a_partial_part_exactly ... ok
test tests::a_new_transfer_starts_queued_with_one_counter_per_part ... ok
test tests::chunk_counts_include_an_empty_part ... ok
test tests::done_bytes_never_exceeds_the_total ... ok
test tests::push_rejects_duplicates_and_empty_names ... ok
test tests::of_kind_filters ... ok
test tests::queue_enforces_the_upload_limit ... ok
test tests::record_chunk_counts_progress ... ok
test tests::record_chunk_saturates_instead_of_overflowing ... ok
test tests::releasing_a_slot_lets_the_next_transfer_start ... ok
test tests::remaining_steps_are_in_order ... ok
test tests::remaining_steps_match_the_chunk_crate_geometry ... ok
test tests::remaining_steps_skip_confirmed_chunks ... ok
test tests::remove_only_takes_terminal_transfers ... ok
test tests::set_state_rejects_unknown_ids_and_illegal_moves ... ok
test tests::state_machine_rejects_illegal_moves ... ok
test tests::state_machine_allows_the_happy_path ... ok
test tests::upload_and_download_limits_are_independent ... ok
test tests::steps_span_parts_in_order ... ok
test tests::terminal_and_slot_predicates ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m     Running[0m unittests src/main.rs (target/debug/build/uniffi-bindgen/5de09a8eef923b2d/out/uniffi_bindgen-5de09a8eef923b2d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_chunk

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_core_keys

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_core_types

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_crypto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_index

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_pool

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_server

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_store

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_stream

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_sync

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_telegram

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[1m[92m   Doc-tests[0m tg_transfer

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## ci-logs-verify/uniffi.log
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
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m nom v7.1.3
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m   Compiling[0m askama v0.16.1
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 24.28s
[1m[92m     Running[0m `target/debug/uniffi-bindgen generate target/debug/libtg_ffi.so --language kotlin --out-dir android/app/build/generated/uniffi/kotlin`
Code generation complete, formatting with ktlint (use --no-format to disable)
Warning: Unable to auto-format tg_ffi.kt using ktlint: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

