# Performance

Budgets from INTI 19. All numbers must come from real measurements.

| Metric | Budget | Measured | Level |
| --- | --- | --- | --- |
| APK size (arm64-v8a) | < 25–35 MB | — | `[BELUM DIVERIFIKASI]` |
| `libtg_ffi.so` size | — | — | `[BELUM DIVERIFIKASI]` |
| CI build time (verify / android-debug) | — | — | measured per run |
| RAM idle | < ~150 MB | — | `[BELUM DIVERIFIKASI DI PERANGKAT]` |
| RAM during upload/stream | < ~300 MB | — | `[BELUM DIVERIFIKASI DI PERANGKAT]` |
| CPU idle | ~0% | — | `[BELUM DIVERIFIKASI DI PERANGKAT]` |
| Cold start | < 2 s on a mid-range device | — | `[BELUM DIVERIFIKASI DI PERANGKAT]` |

## Language split

| Language | Files | LOC | Share |
| --- | --- | --- | --- |
| Rust | — | — | — |
| Kotlin | — | — | — |

The Rust share is reported honestly; the app is not "100% Rust".

## Levers if a budget is exceeded

Strip/LTO/opt-level, `isShrinkResources`, drop unused dependency features, reduce
concurrent Telegram sessions, defer non-MVP features.
