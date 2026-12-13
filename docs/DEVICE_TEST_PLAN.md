# Device test plan

Run on a physical arm64-v8a device. Until a test is run it stays
`[BELUM DIVERIFIKASI DI PERANGKAT]`.

## Setup

```bash
adb install -r app-debug.apk
adb shell pm grant app.tgcloud.drive android.permission.POST_NOTIFICATIONS
adb logcat -c
```

## Built-in instrumentation

Every drive refresh records its sections under the `TGCloudMetrics` logcat tag:

```bash
adb logcat -s TGCloudMetrics:I
```

The line reads `drive.refresh: vault=..ms, index=..ms, decrypt=..ms`. `vault`
is the Keystore unwrap, `index` the SQLite open plus row list, `decrypt` the
per-row metadata decryption. Run one refresh per device and paste the line
into `docs/PERFORMANCE.md`.

## Checks

| Check | Command / action | Expected |
| --- | --- | --- |
| Drive refresh timings | launch, pull-to-refresh, read `adb logcat -s TGCloudMetrics:I` | one `drive.refresh:` line, sections within budget |
| Cold start | `adb shell am start -W -n app.tgcloud.drive/.MainActivity` | status `ok`, total time recorded |
| RAM idle | `adb shell dumpsys meminfo app.tgcloud.drive` | below budget |
| RAM during upload | start an upload, then `dumpsys meminfo` | below budget |
| Battery | `adb shell dumpsys batterystats --reset`, run, then `dumpsys batterystats` | no runaway wakeups |
| Force-stop recovery | `adb shell am force-stop`, relaunch | queue restored from SQLite |
| Reboot recovery | `adb reboot`, relaunch | queue restored |
| Network loss | toggle airplane mode mid-transfer | status "Menunggu Jaringan", auto-resume |
| Rotation | rotate during transfer | no duplicate work, state preserved |
| Stream seek | play, seek to middle | Range request, playback continues |
| Large file | upload a > 2 GB file (or documented simulation) | split into parts, hash verified |
| 24 h soak | leave a transfer running | no crash, no leak |
| Encryption drill | export recovery bundle, wipe vault, import | data recoverable; wrong key fails closed |
| Index rebuild | delete local DB, rebuild from channel | index recreated |

Report results in a GitHub issue with the measured numbers; update
`docs/PERFORMANCE.md` and `docs/TEST_REPORT.md`.
