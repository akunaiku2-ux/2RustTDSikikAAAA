# REA — daveragos/telegrive

- Commit: `ff6e448425e2beddd60833458963ae0be01b7d6c`
- Licence: **GPL-3.0** (`LICENSE`) → clean-room only.
- Stack: Flutter/Dart, **TDLib 1.8.36** via `handy_tdlib`, Drift (SQLite),
  Riverpod 3, go_router, media_kit, workmanager, local_auth.
- Role: cross-platform Telegram drive; strong sync/offline design.

## Storage model [DARI-DOKUMENTASI TECHNICAL.md]

Telegram is the source of truth. One private channel holds typed messages:

| Message kind | Purpose |
| --- | --- |
| `tgdrive2` | pinned drive message (what the channel is) |
| `tgfolder2` | folder |
| `tgalbum2` | album |
| `tgfile2` | file metadata |
| `tgpart2` | later parts of a split file |
| `tgindex2` | a copy of the index |

Every message carries enough to rebuild the drive from Telegram alone. The
phone keeps a Drift index for speed/offline, writes changes to Telegram first,
then indexes what Telegram returns.

Split files appear as `movie.mkv.001`, `.002`, … and are rejoined only by the
app. Renames update the caption/manifest. Forwards into the channel are adopted
as files.

## Transfers / offline

A persisted transfer queue plus a "waiting changes" outbox; changes reach
Telegram when back online. Photo backup uses WorkManager-style background work
and can wait for Wi-Fi.

## Quality

Documented behaviour in depth (TECHNICAL.md, DESIGN.md), integration tests.
Weaknesses: Flutter + TDLib (binary size), the index copy in the channel can
grow, and rebuild semantics depend on message ordering.

## Scores (1–5)

| Dimension | Score | Note |
| --- | --- | --- |
| Stability | 4 | explicit offline/outbox design |
| Leanness | 2 | Flutter + TDLib |
| Complexity | 3 | typed channel messages |
| Licence risk | 5 | GPL-3.0 → clean-room only |
