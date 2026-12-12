# REA — tgdrive/teldrive

- Commit: `49b58a66829fd987433ce75fb72fa471612b8278`
- Licence: **no `LICENSE` file in the repository** → unclear → clean-room only.
- Language/build: Go 1.26, PostgreSQL, `gotd/td` v0.166.1 (MTProto), rclone, web UI.
- Role: server-side Telegram-backed storage with multi-bot upload, split parts,
  streaming, rclone. Not an Android app.

## Inventory

`internal/`: api, app, authn, botgateway, bots, cache, catalog, channels, config,
contentcrypto, database, events, fileops, health, images, jobs, localtelegram,
logging, principal, secureblob, shares, size, telegramstore, telethonsession,
tools, transfer, treehash, uploads.

## Architecture / data flow

PostgreSQL is the source of truth for metadata; Telegram channels hold the
parts. Upload: client → API → `uploads` service (session, part rows, leases) →
`transfer` pipeline → `botgateway` runner picks a bot → `telegramstore` (gotd
client with middleware) → channel message. Download reverses it, with a download
cache.

## Telegram specifics

- MTProto via `gotd/td`; session storage encrypted (`botSessionStorage` +
  `secureblob.Cipher`) [TERVERIFIKASI-KODE `internal/botgateway/runner.go:206`].
- Middleware: `floodwait.NewSimpleWaiter()` + a retry middleware
  [TERVERIFIKASI-KODE `internal/telegramstore/factory.go:126`].
- Part size default **512 MiB** [TERVERIFIKASI-KODE `internal/uploads/service.go:25`]
  and upload chunk default **512 MiB** [TERVERIFIKASI-KODE
  `internal/jobs/upload_source.go:53`]; the raw MTProto part is **512 KiB**
  [TERVERIFIKASI-KODE `internal/telegramstore/gotd.go:25`].
  → contradicts the 1.9 GB planning value in INTI 13.1; see SYNTHESIS.
- Per-part database lease with token, renew and cleanup
  [TERVERIFIKASI-KODE `internal/transfer/upload.go:99`].
- Integrity: per-block hashes combined into a tree hash; stored-size and
  body-size mismatch checks; optional name randomisation; per-part encryption
  with a random salt [TERVERIFIKASI-KODE `internal/transfer/upload.go:151-235`].
- Bot failure recording and revoked-token detection
  [TERVERIFIKASI-KODE `internal/botgateway/runner.go:137`].

## Streaming

`internal/api` serves files; `internal/contentcrypto` decrypts on the fly.
No HLS; plain HTTP range serving. (Details not read in depth — marked partial.)

## Quality

Strong: integration tests for bot failure, health, uploads, downloads; tree
hashing; leases; metrics. Weaknesses: large generated `internal/api/gen` code;
PostgreSQL required (not serverless); no licence file.

## Scores (1–5)

| Dimension | Score | Note |
| --- | --- | --- |
| Stability | 4 | tests + leases + health |
| Leanness | 2 | server + DB + many deps |
| Complexity | 4 | multi-bot, tree hash, encryption |
| Licence risk | 5 | no licence file → do not copy |
