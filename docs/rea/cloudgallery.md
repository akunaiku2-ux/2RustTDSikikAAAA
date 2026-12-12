# REA — AKS-Labs/CloudGallery (Chitralaya)

- Commit: `9a55b2f5f253420cbd09f581263020f88bd1e24c`
- Licence: **GPL-3.0** (`LICENSE`) → clean-room only.
- Stack: Kotlin, Jetpack Compose, Room, WorkManager/foreground service.
- Role: narrow reference — photo backup only, no general file drive.

## Telegram usage [TERVERIFIKASI-KODE]

- Uses the **public Bot API**, not a user account:
  `app/build.gradle.kts:139` adds `libs.telegram`
  (`com.github.kotlintelegrambot`), and `api/BotApi.kt:162` calls
  `https://api.telegram.org/bot${token}/sendDocument` [TERVERIFIKASI-KODE].
- Bot API limits apply (no >50 MB uploads, no user account, bot must be admin).

## Local model

Room database (`data/localdb`) with DAOs for photos, remote photos, deleted
photos, sync metadata and an upload queue; versioned migrations
`Migration1to2 … Migration9to10`. Services: `CloudPhotoSyncService`,
`HistoricalImageDiscoveryService`.

## Quality

Simple and focused; many migrations suggest evolving schema. Weaknesses: Bot
API only (small files, bot limits), photos only, GPL.

## Scores (1–5)

| Dimension | Score | Note |
| --- | --- | --- |
| Stability | 3 | single-purpose, migrations |
| Leanness | 4 | small app |
| Complexity | 2 | straightforward |
| Licence risk | 5 | GPL-3.0 → clean-room only |
