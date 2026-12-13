# CI report run 49073805547

- commit: `19323a2389d349df09162dea14d163d68c8b33e5`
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
  - Build rust cdylib
```

## ci-logs-android/cargo-ndk.log
```
[1m[92m  Downloaded[0m anyhow v1.0.105
[1m[92m  Downloaded[0m base64ct v1.8.3
[1m[92m  Downloaded[0m equivalent v1.0.3
[1m[92m  Downloaded[0m scroll_derive v0.12.1
[1m[92m  Downloaded[0m askama v0.16.1
[1m[92m  Downloaded[0m uniffi_internal_macros v0.33.0
[1m[92m  Downloaded[0m inout v0.2.6
[1m[92m  Downloaded[0m target-lexicon v0.13.6
[1m[92m  Downloaded[0m getrandom v0.4.4
[1m[92m  Downloaded[0m tempfile v3.27.0
[1m[92m  Downloaded[0m basic-toml v0.1.10
[1m[92m  Downloaded[0m crypto-common v0.2.2
[1m[92m  Downloaded[0m bytes v1.12.2
[1m[92m  Downloaded[0m termcolor v1.4.1
[1m[92m  Downloaded[0m thiserror-impl v2.0.21
[1m[92m  Downloaded[0m uniffi_core v0.33.0
[1m[92m  Downloaded[0m askama_parser v0.16.1
[1m[92m  Downloaded[0m ppv-lite86 v0.2.21
[1m[92m  Downloaded[0m rand_chacha v0.9.0
[1m[92m  Downloaded[0m serde_spanned v1.1.3
[1m[92m  Downloaded[0m quote v1.0.47
[1m[92m  Downloaded[0m hybrid-array v0.4.16
[1m[92m  Downloaded[0m cmov v0.5.4
[1m[92m  Downloaded[0m fastrand v2.5.0
[1m[92m  Downloaded[0m log v0.4.35
[1m[92m  Downloaded[0m serde_derive v1.0.230
[1m[92m  Downloaded[0m proc-macro2 v1.0.107
[1m[92m  Downloaded[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m  Downloaded[0m scroll v0.12.0
[1m[92m  Downloaded[0m smawk v0.3.3
[1m[92m  Downloaded[0m hmac v0.13.0
[1m[92m  Downloaded[0m chacha20poly1305 v0.11.0
[1m[92m  Downloaded[0m codespan-reporting v0.13.1
[1m[92m  Downloaded[0m ctutils v0.4.9
[1m[92m  Downloaded[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m  Downloaded[0m unicode-ident v1.0.27
[1m[92m  Downloaded[0m static_assertions v1.1.0
[1m[92m  Downloaded[0m rand_core v0.10.1
[1m[92m  Downloaded[0m const-oid v0.10.3
[1m[92m  Downloaded[0m toml v1.2.3+spec-1.1.0
[1m[92m  Downloaded[0m fs-err v3.3.2
[1m[92m  Downloaded[0m askama_derive v0.16.1
[1m[92m  Downloaded[0m textwrap v0.16.4
[1m[92m  Downloaded[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m  Downloaded[0m poly1305 v0.9.1
[1m[92m  Downloaded[0m minimal-lexical v0.2.1
[1m[92m  Downloaded[0m uniffi_parse_rs v0.33.0
[1m[92m  Downloaded[0m uniffi_macros v0.33.0
[1m[92m  Downloaded[0m getrandom v0.3.4
[1m[92m  Downloaded[0m serde_core v1.0.230
[1m[92m  Downloaded[0m serde v1.0.230
[1m[92m  Downloaded[0m indexmap v2.15.0
[1m[92m  Downloaded[0m rand v0.9.5
[1m[92m  Downloaded[0m typenum v1.20.1
[1m[92m  Downloaded[0m memchr v2.8.4
[1m[92m  Downloaded[0m nom v7.1.3
[1m[92m  Downloaded[0m goblin v0.8.2
[1m[92m  Downloaded[0m hkdf v0.13.0
[1m[92m  Downloaded[0m hashbrown v0.17.2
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
[1m[92m   Compiling[0m rand_core v0.10.1
[1m[92m   Compiling[0m unicode-ident v1.0.27
[1m[92m   Compiling[0m typenum v1.20.1
[1m[92m   Compiling[0m hybrid-array v0.4.16
[1m[92m   Compiling[0m cmov v0.5.4
[1m[92m   Compiling[0m ctutils v0.4.9
[1m[92m   Compiling[0m rustix v1.1.6
[1m[92m   Compiling[0m crypto-common v0.2.2
[1m[92m   Compiling[0m block-buffer v0.12.2
[1m[92m   Compiling[0m syn v3.0.10
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m const-oid v0.10.3
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m digest v0.11.3
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m syn v2.0.119
[1m[92m   Compiling[0m linux-raw-sys v0.12.1
[1m[92m   Compiling[0m getrandom v0.3.4
[1m[92m   Compiling[0m bitflags v2.13.2
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m zerocopy v0.8.66
[1m[92m   Compiling[0m cpufeatures v0.3.2
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m inout v0.2.6
[1m[92m   Compiling[0m autocfg v1.5.1
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m fastrand v2.5.0
[1m[92m   Compiling[0m memchr v2.8.4
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m tempfile v3.27.0
[1m[92m   Compiling[0m fs-err v3.3.2
[1m[92m   Compiling[0m errno v0.3.15
[1m[92m   Compiling[0m uniffi_internal_macros v0.33.0
[1m[92m   Compiling[0m camino v1.2.6
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m thiserror v2.0.21
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m uniffi_pipeline v0.33.0
[1m[92m   Compiling[0m sha2 v0.11.3
[1m[92m   Compiling[0m rand_core v0.9.5
[1m[92m   Compiling[0m cipher v0.5.2
[1m[92m   Compiling[0m ppv-lite86 v0.2.21
[1m[92m   Compiling[0m thiserror-impl v2.0.21
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m serde_spanned v1.1.3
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
[1m[92m   Compiling[0m hmac v0.13.0
[1m[92m   Compiling[0m blake2 v0.11.0
[1m[92m   Compiling[0m static_assertions v1.1.0
[1m[92m   Compiling[0m base64ct v1.8.3
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m uniffi_macros v0.33.0
[1m[92m   Compiling[0m uniffi_core v0.33.0
[1m[92m   Compiling[0m argon2 v0.6.0
[1m[92m   Compiling[0m hkdf v0.13.0
[1m[92m   Compiling[0m cargo_metadata v0.23.1
[1m[92m   Compiling[0m chacha20poly1305 v0.11.0
[1m[92m   Compiling[0m rand v0.9.5
[1m[92m   Compiling[0m tg-chunk v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-chunk)
[1m[92m   Compiling[0m zeroize v1.9.2
[1m[92m   Compiling[0m tg-core-keys v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-core-keys)
[1m[92m   Compiling[0m tg-transfer v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer)
[1m[91merror[E0416][0m[1m: identifier `same` is bound more than once in the same pattern[0m
   [1m[94m--> [0mcrates/tg-transfer/src/lib.rs:262:16
    [1m[94m|[0m
[1m[94m262[0m [1m[94m|[0m         (same, same) => true,
    [1m[94m|[0m                [1m[91m^^^^[0m [1m[91mused in a pattern more than once[0m

[1m[33mwarning[0m[1m: unreachable pattern[0m
   [1m[94m--> [0mcrates/tg-transfer/src/lib.rs:263:9
    [1m[94m|[0m
[1m[94m263[0m [1m[94m|[0m         _ => false,
    [1m[94m|[0m         [1m[33m^[0m [1m[33mno value can reach this[0m
    [1m[94m|[0m
[1m[92mnote[0m: multiple earlier patterns match some of the same values
   [1m[94m--> [0mcrates/tg-transfer/src/lib.rs:263:9
    [1m[94m|[0m
[1m[94m258[0m [1m[94m|[0m         (Queued, Running | Cancelled) => true,
    [1m[94m|[0m         [1m[94m-----------------------------[0m [1m[94mmatches some of the same values[0m
[1m[94m259[0m [1m[94m|[0m         (Running, Paused | Completed | Failed | Cancelled) => true,
    [1m[94m|[0m         [1m[94m--------------------------------------------------[0m [1m[94mmatches some of the same values[0m
[1m[94m260[0m [1m[94m|[0m         (Paused, Queued | Cancelled) => true,
    [1m[94m|[0m         [1m[94m----------------------------[0m [1m[94mmatches some of the same values[0m
[1m[94m261[0m [1m[94m|[0m         (Failed, Queued | Cancelled) => true,
    [1m[94m|[0m         [1m[94m----------------------------[0m [1m[94mmatches some of the same values[0m
[1m[94m262[0m [1m[94m|[0m         (same, same) => true,
[1m[94m263[0m [1m[94m|[0m         _ => false,
    [1m[94m|[0m         [1m[92m^[0m [1m[92m...and 1 other patterns collectively make this unreachable[0m
    [1m[94m= [0m[1mnote[0m: `#[warn(unreachable_patterns)]` (part of `#[warn(unused)]`) on by default

[1m[33mwarning[0m[1m: unused variable: `same`[0m
   [1m[94m--> [0mcrates/tg-transfer/src/lib.rs:262:10
    [1m[94m|[0m
[1m[94m262[0m [1m[94m|[0m         (same, same) => true,
    [1m[94m|[0m          [1m[33m^^^^[0m [1m[33mhelp: if this is intentional, prefix it with an underscore: `_same`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mnote[0m: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

[1m[33mwarning[0m[1m: unused variable: `same`[0m
   [1m[94m--> [0mcrates/tg-transfer/src/lib.rs:262:16
    [1m[94m|[0m
[1m[94m262[0m [1m[94m|[0m         (same, same) => true,
    [1m[94m|[0m                [1m[33m^^^^[0m [1m[33mhelp: if this is intentional, prefix it with an underscore: `_same`[0m

[1mFor more information about this error, try `rustc --explain E0416`.[0m
[1m[33mwarning[0m: `tg-transfer` (lib) generated 3 warnings
[1m[91merror[0m: could not compile `tg-transfer` (lib) due to 1 previous error; 3 warnings emitted
[1m[33mwarning[0m: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install aarch64-linux-android
```

## ci-logs-supply-chain/audit.log
```
[0m[0m[1m[32m    Fetching[0m advisory database from `https://github.com/RustSec/advisory-db.git`
[0m[0m[1m[32m      Loaded[0m 1641 security advisories (from /home/runner/.cargo/advisory-db)
[0m[0m[1m[32m    Updating[0m crates.io index
[0m[0m[1m[32m    Scanning[0m Cargo.lock for vulnerabilities (131 crate dependencies)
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

advisories [32mok[0m, bans [32mok[0m, licenses [32mok[0m, sources [32mok[0m
```

## ci-logs-verify/fmt.log
```
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer/src/lib.rs:546:
         let manifest = manifest(size, 2);
         let progress = vec![PartProgress::new(0), PartProgress::new(1)];
         let steps = remaining_steps(&manifest, &progress);
-        assert_eq!(steps.len() as u64, chunks_in_part(tg_core_types::ByteSize::MAX_PART) + 1);
+        assert_eq!(
+            steps.len() as u64,
+            chunks_in_part(tg_core_types::ByteSize::MAX_PART) + 1
+        );
         assert_eq!(steps[0].part_index, 0);
         let first_part_chunk_count = chunks_in_part(tg_core_types::ByteSize::MAX_PART) as usize;
         assert_eq!(steps[first_part_chunk_count].part_index, 1);
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer/src/lib.rs:590:
         let mut queue = Queue::new(2, 2);
         for id in 0..4 {
             queue
-                .push(Transfer::new(TransferId(id), Kind::Upload, "a.bin", &manifest))
+                .push(Transfer::new(
+                    TransferId(id),
+                    Kind::Upload,
+                    "a.bin",
+                    &manifest,
+                ))
                 .unwrap();
         }
         assert_eq!(queue.active_count(Kind::Upload), 0);
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer/src/lib.rs:696:
         for _ in 0..10 {
             queue.record_chunk(TransferId(1), &manifest, 0).unwrap();
         }
-        assert_eq!(queue.get(TransferId(1)).unwrap().progress[0].chunks_done, 10);
+        assert_eq!(
+            queue.get(TransferId(1)).unwrap().progress[0].chunks_done,
+            10
+        );
         assert_eq!(queue.is_complete(TransferId(1), &manifest).unwrap(), true);
     }
 
Diff in /home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-transfer/src/lib.rs:758:
             assert_eq!(step.chunk_index, chunk.chunk_index);
         }
     }
-
 }
 
```

