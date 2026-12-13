# REA — teldrive bot pool (detail)

Source: `tgdrive/teldrive` @ `49b58a66829fd987433ce75fb72fa471612b8278`
(clean-room notes; no code copied).

## How a bot is chosen per part

- `UploadAwareRunner.acquireBot` lists **eligible** bots for the operation
  (upload vs download) and asks a `botSelector` for a rotation counter
  [TERVERIFIKASI-KODE `internal/botgateway/runner.go:171`].
- `botLoad.acquire` scans the eligible bots starting at the rotation offset and
  picks the one with the **fewest active connections**; ties are broken by the
  round-robin offset [TERVERIFIKASI-KODE `internal/botgateway/runner.go:289`].
- The rotation counter is either in-memory (`memoryBotSelector`) or a database
  sequence (`databaseBotSelector`) so it survives restarts
  [TERVERIFIKASI-KODE `internal/botgateway/selector.go`].
- `LeaseAccount` reserves connections before a unit of work; if no bot is
  eligible it falls back to the **user's own account** and reserves nothing
  [TERVERIFIKASI-KODE `internal/botgateway/runner.go:155`].

## Adding a bot to a channel

Not automated in the read code: bots are stored in the `bots` table with an
encrypted token; the operator adds them as channel admins out of band. No
`AddChatUser` flow was found in `internal/botgateway` [TERVERIFIKASI-KODE:
absence of such a call in `internal/botgateway/*.go`].

## Downloading via a bot

`ListDownloadEligibleBots` limits how many download bots are used
(`downloadBots`); attachment downloads reuse the upload-eligible set
[TERVERIFIKASI-KODE `internal/botgateway/runner.go:171`].

## Rate limit handling

- `gotd/contrib/middleware/floodwait.NewSimpleWaiter()` waits out FLOOD_WAIT.
- A custom `retryMiddleware` retries retryable RPCs with exponential backoff
  [TERVERIFIKASI-KODE `internal/telegramstore/retry.go:120,145`].
- On failure the bot is marked failed (`MarkBotFailure`) for uploads and for
  pre-start download failures; revoked tokens disable the bot
  [TERVERIFIKASI-KODE `internal/botgateway/runner.go:137`].
- `channels.retry_after` is stored per channel
  [TERVERIFIKASI-KODE `internal/db/sqlcgen/models.go:435`].

## Known limits observed

- Part size 512 MiB, so a 2 GB object is ~4 parts; large files work but each
  part is a separate channel message.
- No explicit AIMD global rate limiter in the read code; the per-bot connection
  count plus gotd's flood waiter are the main controls [HIPOTESIS from absence].
- The pool is per-process (`botLoad` is in-memory); the DB rotation counter only
  survives restarts, the load counts do not.
