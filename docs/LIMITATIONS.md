# Limitations

## Device-verification level

Everything below is **[BELUM DIVERIFIKASI DI PERANGKAT]** until it is measured on
a physical device: RAM, battery, cold start, jank, foreground-service behaviour,
PdfRenderer/media-player behaviour, and long-running stability. See
`docs/DEVICE_TEST_PLAN.md`.

## Platform

- **arm64-v8a only.** 32-bit devices (including many older TV boxes) are not
  supported (INTI 9.5).
- `minSdk 26` (Android 8.0). Older versions are not supported.

## Telegram

- Telegram imposes a 2 GB per-object limit for non-Premium accounts and 4 GB for
  Premium; the exact effective limit is measured in F2, not assumed.
- Upload throughput is bounded by per-bot and per-channel rate limits. The app
  schedules around them; it does not try to defeat them.
- Bot accounts have lower limits than user accounts; the pool must respect both.
- The outbox has a `rename` operation, but its single `path` column cannot say
  which name changed, and the planner emits no rename action yet. A rename is
  therefore not producible today; the spec's "uploads before renames" ordering is
  implemented and tested, but nothing queues a rename. Adding it needs a second
  path (or a payload column) plus a planner action.

## Encryption

- The client-side encryption format is **not independently audited**.
- Losing the vault key/passphrase makes encrypted files unrecoverable.
- Telegram still sees transport metadata (file size, part count, channel, message
  ids); client-side encryption protects content, not metadata.
- Encrypted objects cannot be previewed or thumbnailed server-side; the app keeps
  encrypted local thumbnails instead.

## Storage reality

- Telegram is not unlimited and not a backup by itself. The app is a client, not
  a substitute for a second copy elsewhere.

## CI

- The sandbox cannot download raw CI logs or artifacts; `reports/<run_id>.md`
  is committed by the `report` job as the readable substitute.
- Release builds are debug-key signed and labelled "TIDAK UNTUK PEMBARUAN" until
  the owner configures `ANDROID_KEYSTORE_B64`.
