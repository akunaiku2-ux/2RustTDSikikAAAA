# Dependency policy

## Allowed licenses

MIT, Apache-2.0 (and Apache-2.0 WITH LLVM-exception), BSD-2/3-Clause, ISC,
MPL-2.0, Unicode-3.0, Zlib, 0BSD. Enforced by `deny.toml` + `cargo deny check`.

GPL/AGPL/copyleft is not allowed for linked code. MPL-2.0 is allowed only for
unmodified dependencies; any adapted MPL file must keep its licence header and
be listed in `docs/LICENSE-NOTES.md`.

## Rules

1. Prefer the standard library; add a crate only when it removes real,
   repeated complexity, and record the reason and size impact here.
2. Pin exact versions; never use wildcard requirements.
3. `cargo deny check` and `cargo audit` must pass in CI.
4. A new dependency that pulls in a native build (C/C++) needs an explicit
   justification because it grows the APK and the NDK matrix.
5. Unmaintained crates (no release or no commit in 18 months) are rejected
   unless nothing else solves the problem.

## Size budget

The APK target is < 25–35 MB (INTI 19). Every dependency added after F0 must
report its effect on the APK size in `docs/PERFORMANCE.md`.

## Patched dependencies

`grammers-session` 0.8.0 depends on the `sqlite` crate unconditionally. That
crate links a second native `sqlite3`, and cargo rejects two packages with
`links = "sqlite3"` in one graph — `rusqlite`'s bundled `libsqlite3-sys` already
claims it. The app only uses grammers' file session, so `[patch.crates-io]`
replaces `sqlite` with `vendor/sqlite`, a stand-in whose operations all fail.
Rule 4 is satisfied by *removing* a native build, not adding one.

## Current direct dependencies

| Dependency | Version | Why | Licence |
| --- | --- | --- | --- |
| `uniffi` | 0.33.0 | Rust↔Kotlin bridge | MPL-2.0 |
| `grammers-client` | 0.8.0 | MTProto/Telegram transport (`tg-telegram`) | MIT OR Apache-2.0 |
| `grammers-mtsender` | 0.8.0 | sender pool used by the transport | MIT OR Apache-2.0 |
| `grammers-session` | 0.8.0 | file session storage | MIT OR Apache-2.0 |
| `sqlite` (patched) | 0.37.0 | replaced by `vendor/sqlite`; unused | MIT OR Apache-2.0 |
| `net.java.dev.jna:jna` | 5.13.0 | required by UniFFI Kotlin bindings | Apache-2.0/LGPL-2.1 (dual) |
| AndroidX / Compose / Material 3 | see `libs.versions.toml` | UI | Apache-2.0 |
