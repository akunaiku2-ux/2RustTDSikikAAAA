# CI report run 49121408691

- commit: `6ae177ddc7f19d04a3495b8e1b7a01ea789f7d1b`
- branch: `arena/4b26ca9c-2rusttdsikikaaaa`
- event: push
- verify: failure
- rust-supply-chain: failure
- android-debug: failure
- apk-verify: skipped

## Failing steps
```
## rust-supply-chain
  - Ensure lockfile
## verify (rust + kotlin jvm)
  - Ensure lockfile
## android-debug (arm64-v8a)
  - Ensure lockfile
```

## Test result lines
```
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
[1m[91merror[0m: failed to select a version for `sqlite3-src`.
    ... required by package `sqlite3-sys v0.18.0`
    ... which satisfies dependency `sqlite3-sys = "^0.18"` of package `sqlite v0.37.0`
    ... which satisfies dependency `sqlite = "^0.37.0"` of package `grammers-session v0.8.0`
    ... which satisfies dependency `grammers-session = "^0.8.0"` of package `tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)`
versions that meet the requirements `^0.7` are: 0.7.2, 0.7.1, 0.7.0

package `sqlite3-src` links to the native library `sqlite3`, but it conflicts with a previous package which links to `sqlite3` as well:
package `libsqlite3-sys v0.41.0`
    ... which satisfies dependency `libsqlite3-sys = "^0.41.0"` of package `rusqlite v0.44.0`
    ... which satisfies dependency `rusqlite = "^0.44.0"` of package `tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)`
    ... which satisfies path dependency `tg-store` (locked to 0.1.0) of package `tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)`
note: only one package in the dependency graph may specify the same links value to ensure that only one copy of a native library is linked in the final binary
for more information, see https://doc.rust-lang.org/cargo/reference/resolver.html#links
help: try to adjust your dependencies so that only one package uses the `links = "sqlite3"` value

failed to select a version for `sqlite3-src` which could resolve this conflict
[1m[92m    Updating[0m crates.io index
[1m[91merror[0m: failed to select a version for `sqlite3-src`.
    ... required by package `sqlite3-sys v0.18.0`
    ... which satisfies dependency `sqlite3-sys = "^0.18"` of package `sqlite v0.37.0`
    ... which satisfies dependency `sqlite = "^0.37.0"` of package `grammers-session v0.8.0`
    ... which satisfies dependency `grammers-session = "^0.8.0"` of package `tg-telegram v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-telegram)`
versions that meet the requirements `^0.7` are: 0.7.2, 0.7.1, 0.7.0

package `sqlite3-src` links to the native library `sqlite3`, but it conflicts with a previous package which links to `sqlite3` as well:
package `libsqlite3-sys v0.41.0`
    ... which satisfies dependency `libsqlite3-sys = "^0.41.0"` of package `rusqlite v0.44.0`
    ... which satisfies dependency `rusqlite = "^0.44.0"` of package `tg-store v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-store)`
    ... which satisfies path dependency `tg-store` (locked to 0.1.0) of package `tg-ffi v0.1.0 (/home/runner/work/2RustTDSikikAAAA/2RustTDSikikAAAA/crates/tg-ffi)`
note: only one package in the dependency graph may specify the same links value to ensure that only one copy of a native library is linked in the final binary
for more information, see https://doc.rust-lang.org/cargo/reference/resolver.html#links
help: try to adjust your dependencies so that only one package uses the `links = "sqlite3"` value

failed to select a version for `sqlite3-src` which could resolve this conflict
```

