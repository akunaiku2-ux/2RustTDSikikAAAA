# REA — synthesis and decisions (F1)

Commits analysed (clean-room; licences in `docs/LICENSE-NOTES.md`):

| Repo | Commit | Lang | Telegram layer | Licence |
| --- | --- | --- | --- | --- |
| `tgdrive/teldrive` | `49b58a66829fd987433ce75fb72fa471612b8278` | Go | gotd (MTProto), multi-bot | none → clean-room |
| `Mahmud0808/TeleDrive` | `ad345cb46954c7a4befa7f3f29ccbd461e258b8e` | Kotlin MP | TDLib | Apache-2.0 |
| `daveragos/telegrive` | `ff6e448425e2beddd60833458963ae0be01b7d6c` | Flutter | TDLib 1.8.36 | GPL-3.0 |
| `AKS-Labs/CloudGallery` | `9a55b2f5f253420cbd09f581263020f88bd1e24c` | Kotlin | Bot API only | GPL-3.0 |
| `caamer20/Telegram-Drive` | `e73f676f09a9e8ad6c406050ecdedb63770557d5` | Rust + Tauri | grammers | GPL-3.0-only |

## What the references agree on

1. **The user's own account is the drive; a private channel is the container.**
   No reference uses a central server. (`telegrive`, `TeleDrive`,
   `CloudGallery` — though CloudGallery uses a bot + chat, not a user account.)
2. **Telegram is the source of truth** (`telegrive` states it explicitly); the
   device keeps a local index for speed and offline use.
3. **A file larger than one Telegram message is split into parts** and the parts
   are rejoined by the client. `teldrive` uses 512 MiB parts; `telegrive` uses
   `.001/.002` names; `TeleDrive` splits and streams parts.
4. **Downloads resume; single-part uploads do not** (TDLib cannot resume one
   upload), so a split upload resumes at the last completed part.
5. **Rename is metadata-only**: Telegram cannot rename a document inside a sent
   message, so a caption/manifest is updated.
6. **Flood/rate limits need an explicit policy**: `teldrive` uses a gotd flood
   waiter + transient-error retry with backoff and non-retryable RPCs;
   `Telegram-Drive` tracks a per-owner cooldown with jitter.
7. **Integrity is checked**, not assumed: block hashes (`teldrive` 16 MiB BLAKE3
   blocks combined into a tree hash), stored-size checks, sync hashes
   (`Telegram-Drive`).

## Where they disagree

| Topic | Options seen | Decision |
| --- | --- | --- |
| Telegram layer | gotd, TDLib, grammers, Bot API | **grammers** (Rust core; plan default) |
| Storage split | 512 MiB parts vs Telegram's own 512 KiB upload chunks | keep **part = 1.9 GB** (INTI 13.1), MTProto 512 KiB chunks inside a part |
| Index | Postgres (server) vs Drift/Room/SQLite (device) | **SQLite on device** (serverless) |
| Multi-bot | teldrive pool vs single account | **one account first**; bot pool later, no account-supergroup |
| Encryption | TDENC2 envelope vs teldrive per-part cipher | **own format**, XChaCha20-Poly1305 + Argon2id/HKDF |
| Streaming | HLS vs HTTP ranges | **HTTP ranges** (simpler, works with ExoPlayer/Media3) |
| Conflict model | rename/remote-conflict copies vs 3-status sync_state | **3-status sync_state** (local/remote/both) |

## Spikes chosen from the references

- **SP-1 bot pool + flood wait** (from `teldrive`): least-loaded bot selection,
  rotation counter, lease per part, non-retryable RPC list
  (`channels.createChannel` must not be retried). Goal: make `tg-ffi`'s bot
  rotation unit-testable.
- **SP-2 three-status sync_state** (from `Telegram-Drive`): a single table
  storing local hash, remote hash, status, message id. Goal: offline queue with
  a deterministic planner.
- **SP-3 streaming HTTP ranges** (from `Telegram-Drive`): RFC 9110 range
  selection with 416 + `Content-Range: bytes */size`. Goal: offline playback.
- **SP-4 encryption envelope** (independent of TDENC2): chunked XChaCha20-
  Poly1305 with a random 16-byte nonce prefix and an index-derived nonce,
  master key wrapped in Android Keystore.

## Measured vs hypothesised

- `teldrive` part size 512 MiB, upload chunk 512 MiB, MTProto part 512 KiB,
  tree-hash block 16 MiB — **measured** (source reads above).
- Everything about *our* throughput, RAM and battery use is
  [BELUM DIVERIFIKASI DI PERANGKAT] until F5/F6 measurements.

## What we deliberately do not copy

- No code from GPL-3.0 / unlicensed repos (clean-room re-implementation only).
- No assets, strings, names or translations from any reference.
- No TDENC2 format, no WebDAV, no updater, no supporter service.
- No `Telegram-Drive` TDENC1/TDENC2 read compatibility.
