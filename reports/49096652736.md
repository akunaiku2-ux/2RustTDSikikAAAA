# CI report run 49096652736

- commit: `5d83df79d1c462ce8638e0b6815531ee777716b4`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: cancelled
- rust-supply-chain: success
- android-debug: cancelled
- apk-verify: cancelled

## Failing steps
```
## verify (rust + kotlin jvm)
  - Run ./.github/actions/android-toolchain
## android-debug (arm64-v8a)
  - Run ./.github/actions/android-toolchain
## apk-verify
```

## Test result lines
```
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

