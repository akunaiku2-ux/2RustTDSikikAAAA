# CI report run 49029476115

- commit: `47527bbdbb5e26408562533c341ed96f108a80b7`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: success
- android-debug: failure
- apk-verify: skipped

## Failing steps
```
## verify (rust + kotlin jvm)
  - Clippy
## android-debug (arm64-v8a)
  - Assemble debug APK
```

## ci-logs-android/assemble.log
```
Starting a Gradle Daemon (subsequent builds will be faster)
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797111607029.json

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

BUILD FAILED in 26s
```

## ci-logs-android/cargo-ndk.log
```
info: syncing channel updates for stable-x86_64-unknown-linux-gnu
info: latest update on 2026-11-27 for version 1.100.1 (20ddd0171 2026-11-25)
info: component clippy is up to date
info: component rust-std for target aarch64-linux-android is up to date
info: component rustfmt is up to date
info: downloading component rust-std
    Building arm64-v8a (aarch64-linux-android)
[1m[33mwarning[0m[1m: unused workspace dependency `tg-crypto`[0m
  [1m[94m--> [0mCargo.toml:20:1
   [1m[94m|[0m
[1m[94m20[0m [1m[94m|[0m tg-crypto = { path = "crates/tg-crypto", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^^^[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mnote[0m: `cargo::unused_workspace_dependencies` is set to `warn` by default
[1m[96mhelp[0m: consider removing the workspace dependency `tg-crypto`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-pool`[0m
  [1m[94m--> [0mCargo.toml:21:1
   [1m[94m|[0m
[1m[94m21[0m [1m[94m|[0m tg-pool = { path = "crates/tg-pool", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-pool`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-sync`[0m
  [1m[94m--> [0mCargo.toml:22:1
   [1m[94m|[0m
[1m[94m22[0m [1m[94m|[0m tg-sync = { path = "crates/tg-sync", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-sync`
[1m[33mwarning[0m: workspace (manifest) generated 3 warnings
[1m[33mwarning[0m[1m: missing `[lints]` to inherit `[workspace.lints]`[0m
  [1m[94m--> [0mcrates/tg-ffi/Cargo.toml
   [1m[94m= [0m[1mnote[0m: `cargo::missing_lints_inheritance` is set to `warn` by default
[1m[96mhelp[0m: to inherit `workspace.lints, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi.workspace = true
[1m[94m16[0m [92m+ [lints][0m
[1m[94m17[0m [92m+ workspace = true[0m
   [1m[94m|[0m
[1m[96mhelp[0m: to clarify your intent to not inherit, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi.workspace = true
[1m[94m16[0m [92m+ [lints][0m
   [1m[94m|[0m
[1m[33mwarning[0m: `tg-ffi` (manifest) generated 1 warning
[1m[33mwarning[0m[1m: missing `[lints]` to inherit `[workspace.lints]`[0m
  [1m[94m--> [0mcrates/uniffi-bindgen/Cargo.toml
   [1m[94m= [0m[1mnote[0m: `cargo::missing_lints_inheritance` is set to `warn` by default
[1m[96mhelp[0m: to inherit `workspace.lints, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi = { workspace = true, features = ["cli"] }
[1m[94m16[0m [92m+ [lints][0m
[1m[94m17[0m [92m+ workspace = true[0m
   [1m[94m|[0m
[1m[96mhelp[0m: to clarify your intent to not inherit, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi = { workspace = true, features = ["cli"] }
[1m[94m16[0m [92m+ [lints][0m
   [1m[94m|[0m
[1m[33mwarning[0m: `uniffi-bindgen` (manifest) generated 1 warning
[1m[92m    Updating[0m crates.io index
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m askama_macros v0.16.1
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m cfg-if v1.0.5
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m termcolor v1.4.1
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m heck v0.5.0
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m uniffi_pipeline v0.33.0
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m uniffi_meta v0.33.0
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m  Downloaded[0m uniffi v0.33.0
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m cfg-if v1.0.5
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m siphasher v1.0.5
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 20.82s
     Copying libraries to /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/android/app/src/main/jniLibs
```

## ci-logs-android/uniffi.log
```
[1m[33mwarning[0m[1m: unused workspace dependency `tg-crypto`[0m
  [1m[94m--> [0mCargo.toml:20:1
   [1m[94m|[0m
[1m[94m20[0m [1m[94m|[0m tg-crypto = { path = "crates/tg-crypto", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^^^[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mnote[0m: `cargo::unused_workspace_dependencies` is set to `warn` by default
[1m[96mhelp[0m: consider removing the workspace dependency `tg-crypto`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-pool`[0m
  [1m[94m--> [0mCargo.toml:21:1
   [1m[94m|[0m
[1m[94m21[0m [1m[94m|[0m tg-pool = { path = "crates/tg-pool", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-pool`
[1m[33mwarning[0m[1m: unused workspace dependency `tg-sync`[0m
  [1m[94m--> [0mCargo.toml:22:1
   [1m[94m|[0m
[1m[94m22[0m [1m[94m|[0m tg-sync = { path = "crates/tg-sync", version = "0.1.0" }
   [1m[94m|[0m [1m[33m^^^^^^^[0m
   [1m[94m|[0m
[1m[96mhelp[0m: consider removing the workspace dependency `tg-sync`
[1m[33mwarning[0m: workspace (manifest) generated 3 warnings
[1m[33mwarning[0m[1m: missing `[lints]` to inherit `[workspace.lints]`[0m
  [1m[94m--> [0mcrates/tg-ffi/Cargo.toml
   [1m[94m= [0m[1mnote[0m: `cargo::missing_lints_inheritance` is set to `warn` by default
[1m[96mhelp[0m: to inherit `workspace.lints, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi.workspace = true
[1m[94m16[0m [92m+ [lints][0m
[1m[94m17[0m [92m+ workspace = true[0m
   [1m[94m|[0m
[1m[96mhelp[0m: to clarify your intent to not inherit, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi.workspace = true
[1m[94m16[0m [92m+ [lints][0m
   [1m[94m|[0m
[1m[33mwarning[0m: `tg-ffi` (manifest) generated 1 warning
[1m[33mwarning[0m[1m: missing `[lints]` to inherit `[workspace.lints]`[0m
  [1m[94m--> [0mcrates/uniffi-bindgen/Cargo.toml
   [1m[94m= [0m[1mnote[0m: `cargo::missing_lints_inheritance` is set to `warn` by default
[1m[96mhelp[0m: to inherit `workspace.lints, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi = { workspace = true, features = ["cli"] }
[1m[94m16[0m [92m+ [lints][0m
[1m[94m17[0m [92m+ workspace = true[0m
   [1m[94m|[0m
[1m[96mhelp[0m: to clarify your intent to not inherit, add:
   [1m[94m|[0m
[1m[94m15[0m [92m~ [0muniffi = { workspace = true, features = ["cli"] }
[1m[94m16[0m [92m+ [lints][0m
   [1m[94m|[0m
[1m[33mwarning[0m: `uniffi-bindgen` (manifest) generated 1 warning
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m strsim v0.11.1
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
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
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m minimal-lexical v0.2.1
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m nom v7.1.3
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
[1m[92m   Compiling[0m smawk v0.3.3
[1m[92m   Compiling[0m unicode-width v0.2.3
[1m[92m   Compiling[0m termcolor v1.4.1
[1m[92m   Compiling[0m textwrap v0.16.4
[1m[92m   Compiling[0m codespan-reporting v0.13.1
[1m[92m   Compiling[0m toml v1.2.3+spec-1.1.0
[1m[92m   Compiling[0m scroll v0.12.0
[1m[92m   Compiling[0m weedle2 v5.0.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m cargo-platform v0.3.3
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m plain v0.2.3
[1m[92m   Compiling[0m log v0.4.35
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m clap_lex v1.1.2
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
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m uniffi v0.33.0
[1m[92m   Compiling[0m uniffi-bindgen v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/uniffi-bindgen)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 32.99s
[1m[92m     Running[0m `target/debug/uniffi-bindgen generate target/aarch64-linux-android/debug/libtg_ffi.so --language kotlin --out-dir android/app/build/generated/uniffi/kotlin`
Code generation complete, formatting with ktlint (use --no-format to disable)
Warning: Unable to auto-format tg_ffi.kt using ktlint: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

## ci-logs-supply-chain/audit.log
```
[0m[0m[1m[32m    Fetching[0m advisory database from `https://github.com/RustSec/advisory-db.git`
[0m[0m[1m[32m      Loaded[0m 1641 security advisories (from /home/runner/.cargo/advisory-db)
[0m[0m[1m[32m    Updating[0m crates.io index
[0m[0m[1m[32m    Scanning[0m Cargo.lock for vulnerabilities (123 crate dependencies)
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
                 └── uniffi_udl v0.33.0
                     └── uniffi_bindgen v0.33.0 (*)

[0m[1m[38;5;11mwarning[duplicate][0m[1m: found 2 duplicate entries for crate 'r-efi'[0m
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:60:1
   [0m[36m│[0m  
[0m[36m60[0m [0m[36m│[0m [0m[33m╭[0m [0m[33mr-efi 5.3.0 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m61[0m [0m[36m│[0m [0m[33m│[0m [0m[33mr-efi 7.2.0 registry+https://github.com/rust-lang/crates.io-index[0m
   [0m[36m│[0m [0m[33m╰[0m[0m[33m─────────────────────────────────────────────────────────────────┘ lock entries[0m
   [0m[36m│[0m  
   [0m[36m├[0m r-efi v5.3.0
     └── getrandom v0.3.4
         └── rand_core v0.9.5
             ├── rand v0.9.5
             │   └── tg-crypto v0.1.0
             └── rand_chacha v0.9.0
                 └── rand v0.9.5 (*)
   [0m[36m├[0m r-efi v7.2.0
     └── getrandom v0.4.4
         ├── crypto-common v0.2.2
         │   ├── aead v0.6.1
         │   │   └── chacha20poly1305 v0.11.0
         │   │       └── tg-crypto v0.1.0
         │   ├── cipher v0.5.2
         │   │   ├── chacha20 v0.10.2
         │   │   │   └── chacha20poly1305 v0.11.0 (*)
         │   │   └── chacha20poly1305 v0.11.0 (*)
         │   ├── digest v0.11.3
         │   │   ├── hmac v0.13.0
         │   │   │   └── hkdf v0.13.0
         │   │   │       └── tg-crypto v0.1.0 (*)
         │   │   └── sha2 v0.11.3
         │   │       └── tg-crypto v0.1.0 (*)
         │   └── universal-hash v0.6.1
         │       └── poly1305 v0.9.1
         │           └── chacha20poly1305 v0.11.0 (*)
         └── tempfile v3.27.0
             ├── uniffi_bindgen v0.33.0
             │   └── uniffi v0.33.0
             │       ├── tg-ffi v0.1.0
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
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:64:1
   [0m[36m│[0m  
[0m[36m64[0m [0m[36m│[0m [0m[33m╭[0m [0m[33mrand_core 0.9.5 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m65[0m [0m[36m│[0m [0m[33m│[0m [0m[33mrand_core 0.10.1 registry+https://github.com/rust-lang/crates.io-index[0m
   [0m[36m│[0m [0m[33m╰[0m[0m[33m──────────────────────────────────────────────────────────────────────┘ lock entries[0m
   [0m[36m│[0m  
   [0m[36m├[0m rand_core v0.9.5
     ├── rand v0.9.5
     │   └── tg-crypto v0.1.0
     └── rand_chacha v0.9.0
         └── rand v0.9.5 (*)
   [0m[36m├[0m rand_core v0.10.1
     ├── crypto-common v0.2.2
     │   ├── aead v0.6.1
     │   │   └── chacha20poly1305 v0.11.0
     │   │       └── tg-crypto v0.1.0
     │   ├── cipher v0.5.2
     │   │   ├── chacha20 v0.10.2
     │   │   │   └── chacha20poly1305 v0.11.0 (*)
     │   │   └── chacha20poly1305 v0.11.0 (*)
     │   ├── digest v0.11.3
     │   │   ├── hmac v0.13.0
     │   │   │   └── hkdf v0.13.0
     │   │   │       └── tg-crypto v0.1.0 (*)
     │   │   └── sha2 v0.11.3
     │   │       └── tg-crypto v0.1.0 (*)
     │   └── universal-hash v0.6.1
     │       └── poly1305 v0.9.1
     │           └── chacha20poly1305 v0.11.0 (*)
     └── getrandom v0.4.4
         ├── crypto-common v0.2.2 (*)
         └── tempfile v3.27.0
             ├── uniffi_bindgen v0.33.0
             │   └── uniffi v0.33.0
             │       ├── tg-ffi v0.1.0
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
   [0m[36m┌─[0m /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/Cargo.lock:81:1
   [0m[36m│[0m  
[0m[36m81[0m [0m[36m│[0m [0m[33m╭[0m [0m[33msyn 2.0.119 registry+https://github.com/rust-lang/crates.io-index[0m
[0m[36m82[0m [0m[36m│[0m [0m[33m│[0m [0m[33msyn 3.0.10 registry+https://github.com/rust-lang/crates.io-index[0m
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
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m winnow v1.0.5
[1m[92m  Downloaded[0m zerocopy v0.8.66
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m unicode-width v0.2.3
[1m[92m  Downloaded[0m uniffi_bindgen v0.33.0
[1m[92m  Downloaded[0m syn v2.0.119
[1m[92m  Downloaded[0m syn v3.0.10
[1m[92m  Downloaded[0m rustix v1.1.6
[1m[92m  Downloaded[0m libc v0.2.191
[1m[92m  Downloaded[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m quote v1.0.47
[1m[92m   Compiling[0m proc-macro2 v1.0.107
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m    Checking[0m rand_core v0.10.1
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m    Checking[0m typenum v1.20.1
[1m[92m    Checking[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m crypto-common v0.2.2
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m    Checking[0m cmov v0.5.4
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m    Checking[0m ctutils v0.4.9
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m    Checking[0m block-buffer v0.12.2
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m   Compiling[0m glob v0.3.4
[1m[92m   Compiling[0m target-lexicon v0.13.6
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m nom v7.1.3
[1m[92m    Checking[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m    Checking[0m uniffi_meta v0.33.0
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m   Compiling[0m scroll_derive v0.12.1
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m smawk v0.3.3
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m unicode-width v0.2.3
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m    Checking[0m termcolor v1.4.1
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m log v0.4.35
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m    Checking[0m plain v0.2.3
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m askama v0.16.1
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m inout v0.2.6
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m const-oid v0.10.3
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m digest v0.11.3
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m    Checking[0m clap v4.6.10
[1m[92m    Checking[0m rand_core v0.9.5
[1m[92m    Checking[0m cipher v0.5.2
[1m[92m    Checking[0m universal-hash v0.6.1
[1m[92m    Checking[0m poly1305 v0.9.1
[1m[92m    Checking[0m chacha20 v0.10.2
[1m[92m    Checking[0m hmac v0.13.0
[1m[92m    Checking[0m aead v0.6.1
[1m[92m    Checking[0m chacha20poly1305 v0.11.0
[1m[92m    Checking[0m hkdf v0.13.0
[1m[92m    Checking[0m sha2 v0.11.3
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[92m    Checking[0m zeroize v1.9.2
[1m[92m    Checking[0m tg-sync v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-sync)
[1m[92m    Checking[0m ppv-lite86 v0.2.21
[1m[92m    Checking[0m tg-pool v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-pool)
[1m[92m    Checking[0m rand_chacha v0.9.0
[1m[92m    Checking[0m rand v0.9.5
[1m[92m    Checking[0m tg-crypto v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-crypto)
[1m[91merror[0m[1m: use of deprecated associated function `chacha20poly1305::aead::hybrid_array::Array::<T, U>::from_slice`: use `TryFrom` instead[0m
   [1m[94m--> [0mcrates/tg-crypto/src/lib.rs:164:25
    [1m[94m|[0m
[1m[94m164[0m [1m[94m|[0m                 XNonce::from_slice(&nonce),
    [1m[94m|[0m                         [1m[91m^^^^^^^^^^[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mnote[0m: `-D deprecated` implied by `-D warnings`
    [1m[94m= [0m[1mhelp[0m: to override `-D warnings` add `#[allow(deprecated)]`

[1m[91merror[0m[1m: use of deprecated associated function `chacha20poly1305::aead::hybrid_array::Array::<T, U>::from_slice`: use `TryFrom` instead[0m
   [1m[94m--> [0mcrates/tg-crypto/src/lib.rs:200:25
    [1m[94m|[0m
[1m[94m200[0m [1m[94m|[0m                 XNonce::from_slice(&nonce),
    [1m[94m|[0m                         [1m[91m^^^^^^^^^^[0m

[1m[91merror[0m[1m: use of deprecated associated function `chacha20poly1305::aead::hybrid_array::Array::<T, U>::from_slice`: use `TryFrom` instead[0m
   [1m[94m--> [0mcrates/tg-crypto/src/lib.rs:246:29
    [1m[94m|[0m
[1m[94m246[0m [1m[94m|[0m                     XNonce::from_slice(&nonce),
    [1m[94m|[0m                             [1m[91m^^^^^^^^^^[0m

[1m[91merror[0m: could not compile `tg-crypto` (lib) due to 3 previous errors
[1m[33mwarning[0m: build failed, waiting for other jobs to finish...
[1m[91merror[E0369][0m[1m: binary operation `==` cannot be applied to type `std::result::Result<Key, CryptoError>`[0m
   [1m[94m--> [0mcrates/tg-crypto/src/lib.rs:466:9
    [1m[94m|[0m
[1m[94m466[0m [1m[94m|[0m         assert_eq!(Key::from_bytes(&[0u8; 16]), Err(CryptoError::KeyLength));
    [1m[94m|[0m         [1m[91m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m
    [1m[94m|[0m         [1m[91m|[0m
    [1m[94m|[0m         [1m[91mstd::result::Result<Key, CryptoError>[0m
    [1m[94m|[0m         [1m[91mstd::result::Result<Key, CryptoError>[0m
    [1m[94m|[0m
[1m[92mnote[0m: an implementation of `std::cmp::PartialEq` might be missing for `Key`
   [1m[94m--> [0mcrates/tg-crypto/src/lib.rs:52:1
    [1m[94m|[0m
[1m[94m 52[0m [1m[94m|[0m pub struct Key(Zeroizing<[u8; KEY_LEN]>);
    [1m[94m|[0m [1m[92m^^^^^^^^^^^^^^[0m [1m[92mmust implement `std::cmp::PartialEq`[0m
[1m[96mhelp[0m: consider annotating `Key` with `#[derive(PartialEq)]`
    [1m[94m|[0m
[1m[94m 52[0m [92m+ #[derive(PartialEq)][0m
[1m[94m 53[0m [1m[94m|[0m pub struct Key(Zeroizing<[u8; KEY_LEN]>);
    [1m[94m|[0m

[1m[91merror[E0277][0m[1m: `Key` doesn't implement `std::fmt::Debug`[0m
   [1m[94m--> [0mcrates/tg-crypto/src/lib.rs:466:9
    [1m[94m|[0m
[1m[94m466[0m [1m[94m|[0m         assert_eq!(Key::from_bytes(&[0u8; 16]), Err(CryptoError::KeyLength));
    [1m[94m|[0m         [1m[91m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[91mthe trait `std::fmt::Debug` is not implemented for `Key`[0m
    [1m[94m|[0m
[1m[96mhelp[0m: the trait `std::fmt::Debug` [1m[35mis[0m conditionally implemented for `[1m[35mstd::result::Result<T, E>[0m`
   [1m[94m--> [0m/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
   [1m[94m::: [0m/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:16
    [1m[94m|[0m
    [1m[94m= [0m[1mnote[0m: unsatisfied requirement introduced here: `Key: std::fmt::Debug`
[1m[96mhelp[0m: consider annotating `Key` with `#[derive(Debug)]`
    [1m[94m|[0m
[1m[94m 52[0m [92m+ #[derive(Debug)][0m
[1m[94m 53[0m [1m[94m|[0m pub struct Key(Zeroizing<[u8; KEY_LEN]>);
    [1m[94m|[0m

[1mSome errors have detailed explanations: E0277, E0369.[0m
[1mFor more information about an error, try `rustc --explain E0277`.[0m
[1m[91merror[0m: could not compile `tg-crypto` (lib test) due to 6 previous errors
[1m[33mwarning[0m[1m: unused dependency `hkdf`[0m
  [1m[94m--> [0mcrates/tg-crypto/Cargo.toml:14:1
   [1m[94m|[0m
[1m[94m14[0m [1m[94m|[0m hkdf = "0.13.0"
   [1m[94m|[0m [1m[33m^^^^^^^^^^^^^^^[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mnote[0m: `cargo::unused_dependencies` is set to `warn` by default
[1m[96mhelp[0m: consider removing the dependency on `hkdf`
[1m[33mwarning[0m: `tg-crypto` (manifest) generated 1 warning
```

## ci-logs-verify/fmt.log
```
info: syncing channel updates for stable-x86_64-unknown-linux-gnu
info: latest update on 2026-11-27 for version 1.100.1 (20ddd0171 2026-11-25)
info: component clippy is up to date
info: component rust-std for target aarch64-linux-android is up to date
info: component rustfmt is up to date
info: downloading component rust-std
```

