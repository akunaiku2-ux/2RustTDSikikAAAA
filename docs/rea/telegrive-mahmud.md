# REA — Mahmud0808/TeleDrive

- Commit: `ad345cb46954c7a4befa7f3f29ccbd461e258b8e`
- Licence: **Apache-2.0** (`LICENSE`) — the only permissive reference repo.
- Stack: Kotlin Multiplatform, Compose Multiplatform, Material 3 Expressive,
  Koin, Room KMP, DataStore, WorkManager, Paging 3, Media3, Coil, **TDLib**.
- Role: UI/UX reference for an Android Telegram drive; also ships desktop.

## Architecture [DARI-DOKUMENTASI README, diverifikasi ke struktur]

Clean Architecture / MVVM: `presentation -> domain <- data`, `core` shared.
`shared/` holds storage engine, crypto, sync, transfers; `ui/` holds screens;
`android/` is the shell (Keystore, MediaStore, workers, Media3 player)
[TERVERIFIKASI-KODE: direktori `shared/src/commonMain`, `ui/src/commonMain`,
`android/src/main`].

TDLib is the Telegram layer: `android/build.gradle.kts:166` declares
`implementation(libs.tdlib)` [TERVERIFIKASI-KODE].

## Storage model

- A private channel holds the files; files larger than one message are split
  into several messages; a **caption manifest** is updated on rename because
  Telegram cannot rename a document in a sent message [DARI-DOKUMENTASI README
  "Good to know", konsisten dengan `shared/schemas`].
- Streaming authenticates the frames it plays rather than the whole file;
  downloads verify everything [DARI-DOKUMENTASI].
- TDLib cannot resume a single-message upload, so pausing one restarts it; a
  split upload resumes at the last completed part; downloads always resume
  [DARI-DOKUMENTASI].

## Security model [DARI-DOKUMENTASI README]

- Room + TDLib databases sealed with a random platform-wrapped key (Android
  Keystore / Windows DPAPI / file key).
- Thumbnails and caches AES-GCM encrypted by default.
- With encryption on, the channel holds sealed bytes, random file names,
  encrypted captions and an encrypted folder tree.
- Content keys are random, wrapped by the platform master key; recovery key is
  backed up to the channel sealed with a passphrase (PBKDF2, 310k iterations).

## Quality

Wide platform coverage and a real test story (`:shared:desktopTest`,
`testDebugUnitTest`, `connectedDebugAndroidTest`) [DARI-DOKUMENTASI].
Weaknesses: TDLib is a large native dependency (binary size, RAM); KMP adds
build complexity; the desktop `tdlight` variant diverges from Android TDLib.

## Scores (1–5)

| Dimension | Score | Note |
| --- | --- | --- |
| Stability | 4 | tests, resume design |
| Leanness | 2 | TDLib + KMP + Compose MP |
| Complexity | 3 | clean layers |
| Licence risk | 1 | Apache-2.0, adaptation allowed with attribution |
