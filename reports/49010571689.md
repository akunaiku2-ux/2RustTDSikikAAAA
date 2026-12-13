# CI report run 49010571689

- commit: `6b3482ee5e8eecab87ea9c240382fbbf664d312a`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: failure
- android-debug: failure
- apk-verify: skipped

## Failing steps
```
## verify (rust + kotlin jvm)
  - Clippy
## rust-supply-chain
  - cargo deny check
## android-debug (arm64-v8a)
  - Build rust cdylib
```

## ci-logs-verify/clippy.log
```
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m askama_macros v0.16.1
[1m[92m  Downloaded[0m cargo-platform v0.3.3
[1m[92m  Downloaded[0m anstyle v1.0.15
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m async-trait v0.1.92
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m uniffi_udl v0.33.0
[1m[92m  Downloaded[0m zmij v1.0.23
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m glob v0.3.4
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m plain v0.2.3
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m weedle2 v5.0.0
[1m[92m  Downloaded[0m thiserror v2.0.21
[1m[92m  Downloaded[0m clap v4.6.10
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m percent-encoding v2.3.2
[1m[92m  Downloaded[0m once_cell v1.21.4
[1m[92m  Downloaded[0m clap_derive v4.6.9
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m bitflags v2.13.2
[1m[92m  Downloaded[0m errno v0.3.15
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m rustc-hash v2.1.4
[1m[92m  Downloaded[0m siphasher v1.0.5
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m cfg-if v1.0.5
[1m[92m  Downloaded[0m uniffi_pipeline v0.33.0
[1m[92m  Downloaded[0m clap_lex v1.1.2
[1m[92m  Downloaded[0m itoa v1.0.19
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m autocfg v1.5.1
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m uniffi v0.33.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m uniffi_meta v0.33.0
[1m[92m  Downloaded[0m camino v1.2.6
[1m[92m  Downloaded[0m cargo_metadata v0.23.1
[1m[92m  Downloaded[0m semver v1.0.28
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m clap_builder v4.6.10
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m hashbrown v0.17.2
[1m[92m  Downloaded[0m serde_json v1.0.157
[1m[92m  Downloaded[0m winnow v1.0.5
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
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m libc v0.2.191
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m cfg-if v1.0.5
[1m[92m    Checking[0m bitflags v2.13.2
[1m[92m    Checking[0m once_cell v1.21.4
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m    Checking[0m fastrand v2.5.0
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m    Checking[0m tempfile v3.27.0
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m rustc-hash v2.1.4
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m    Checking[0m heck v0.5.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m    Checking[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m    Checking[0m minimal-lexical v0.2.1
[1m[92m    Checking[0m siphasher v1.0.5
[1m[92m   Compiling[0m basic-toml v0.1.10
[1m[92m   Compiling[0m askama_parser v0.16.1
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m   Compiling[0m glob v0.3.4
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
[1m[92m   Compiling[0m askama_derive v0.16.1
[1m[92m    Checking[0m weedle2 v5.0.0
[1m[92m    Checking[0m codespan-reporting v0.13.1
[1m[92m    Checking[0m scroll v0.12.0
[1m[92m    Checking[0m toml v1.2.3+spec-1.1.0
[1m[92m    Checking[0m textwrap v0.16.4
[1m[92m    Checking[0m semver v1.0.28
[1m[92m    Checking[0m cargo-platform v0.3.3
[1m[92m    Checking[0m clap_lex v1.1.2
[1m[92m    Checking[0m strsim v0.11.1
[1m[92m    Checking[0m plain v0.2.3
[1m[92m    Checking[0m log v0.4.35
[1m[92m    Checking[0m anstyle v1.0.15
[1m[92m    Checking[0m goblin v0.8.2
[1m[92m    Checking[0m clap_builder v4.6.10
[1m[92m    Checking[0m uniffi_parse_rs v0.33.0
[1m[92m   Compiling[0m askama_macros v0.16.1
[1m[92m    Checking[0m askama v0.16.1
[1m[92m    Checking[0m cargo_metadata v0.23.1
[1m[92m    Checking[0m uniffi_udl v0.33.0
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m async-trait v0.1.92
[1m[92m    Checking[0m bytes v1.12.2
[1m[92m    Checking[0m static_assertions v1.1.0
[1m[92m    Checking[0m uniffi_bindgen v0.33.0
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m    Checking[0m uniffi_core v0.33.0
[1m[92m    Checking[0m tg-core-types v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-types)
[1m[91merror[0m[1m: this assertion has a constant value[0m
  [1m[94m--> [0mcrates/tg-core-types/src/lib.rs:47:9
   [1m[94m|[0m
[1m[94m47[0m [1m[94m|[0m         assert!(ByteSize::MAX_PART < 2_000_000_000);
   [1m[94m|[0m         [1m[91m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mhelp[0m: consider moving this into a const block: `const { assert!(..) }`
   [1m[94m= [0m[1mhelp[0m: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#assertions_on_constants
   [1m[94m= [0m[1mnote[0m: `-D clippy::assertions-on-constants` implied by `-D warnings`
   [1m[94m= [0m[1mhelp[0m: to override `-D warnings` add `#[allow(clippy::assertions_on_constants)]`

[1m[91merror[0m: could not compile `tg-core-types` (lib test) due to 1 previous error
[1m[33mwarning[0m: build failed, waiting for other jobs to finish...
```

## ci-logs-verify/fmt.log
```
```

