# TG Cloud — Telegram Cloud Drive (Android)

An independent, serverless Android client that turns a Telegram account into a
cloud drive. The core (networking, Telegram, storage, indexing, transfers,
streaming, encryption) is written in **Rust**; the UI and Android integration are
written in **Kotlin + Jetpack Compose (Material 3)**. The two are joined by
**UniFFI**.

This project is **not affiliated with Telegram**.

## Status

Early (phase F0). See `docs/STATUS.md` for the live state and `docs/TEST_REPORT.md`
for the honest verification level.

## Build

Everything is built by GitHub Actions; there is no required local toolchain.

```bash
git push origin <branch>
gh run list --repo akunaiku2-ux/2RustTDSikikAAAA --limit 5
```

See `docs/BUILD.md` and `docs/CI_ARCHITECTURE.md`.

## Layout

```
crates/            Rust workspace (core + UniFFI bridge)
android/           Gradle project (app module, Compose UI)
scripts/           CI helper scripts
docs/              architecture, specs, reports
.github/           workflows and the shared Android toolchain action
```

## Licence

MIT. Third-party notices in `NOTICE` and `docs/LICENSE-NOTES.md`.
