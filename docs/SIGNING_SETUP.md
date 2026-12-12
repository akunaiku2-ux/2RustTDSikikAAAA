# Release signing setup (owner)

The app is sideloaded. A stable release key is required so updates keep the
same signature.

## 1. Create the keystore (once)

```bash
keytool -genkeypair -v \
  -keystore tgcloud-release.keystore \
  -alias tgcloud \
  -keyalg RSA -keysize 4096 -validity 36500 \
  -storetype PKCS12
```

Store the file somewhere safe and offline. Losing it means users cannot update
in place any more.

## 2. Encode and add secrets

```bash
base64 -w0 tgcloud-release.keystore
```

Add to the repository (Settings → Secrets and variables → Actions):

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_B64` | output of the command above |
| `ANDROID_KEYSTORE_PASSWORD` | keystore password |
| `ANDROID_KEY_ALIAS` | `tgcloud` |
| `ANDROID_KEY_PASSWORD` | key password |

Names only. Never paste values into issues, PRs, or chat.

## 3. Behaviour

- With the secrets present, `release.yml` decodes the keystore to
  `android/app/release.keystore`, builds `assembleRelease`, and signs with the
  user key.
- Without them, the release build falls back to the debug key and the asset is
  named `...-debug-key.apk`; release notes say **TIDAK UNTUK PEMBARUAN**.

## 4. versionCode

`release.yml` derives a monotonic `versionCode` from the tag
(`vMAJOR.MINOR.PATCH` → `MAJOR*10000 + MINOR*100 + PATCH`).
