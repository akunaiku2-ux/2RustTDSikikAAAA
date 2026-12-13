# Repository setup (manual steps for the owner)

The CI is designed to run with **no secrets**. Everything below marked
"recommended" improves security but is not required for a green build.

## 1. Actions

- [ ] Actions enabled for the repository (they are: run `49009882864` executed).
- [ ] Workflow permissions: keep the default `contents: read`. The `report` and
      `bootstrap-locks` jobs request `contents: write` only for themselves.

## 2. Branch protection (recommended)

- [ ] Require a green `ci` run before merging to `main`.
- [ ] Require review for `.github/workflows/**` (add a `CODEOWNERS` entry:
      `.github/workflows/** @akunaiku2-ux`).

## 3. Security features (recommended)

- [ ] Secret scanning + push protection.
- [ ] Dependabot alerts and version updates.
- [ ] CodeQL (add `.github/workflows/codeql.yml` if available).

## 4. Secrets

Names only — values are never printed, committed, or logged.

| Secret | Used by | Purpose |
| --- | --- | --- |
| `ANDROID_KEYSTORE_B64` | `release.yml` | base64 PKCS#12/JKS keystore |
| `ANDROID_KEYSTORE_PASSWORD` | `release.yml` | keystore password |
| `ANDROID_KEY_ALIAS` | `release.yml` | key alias |
| `ANDROID_KEY_PASSWORD` | `release.yml` | key password |
| `TG_API_ID`, `TG_API_HASH` | `integration-telegram.yml` | test account API credentials |
| `TG_BOT_TOKENS` | `integration-telegram.yml` | comma-separated test bot tokens |
| `TG_TEST_CHANNEL` | `integration-telegram.yml` | test channel id |

Until `ANDROID_KEYSTORE_B64` exists, release builds are signed with the debug
key and the asset name and release notes are labelled **"TIDAK UNTUK
PEMBARUAN"** (not for updates). See `docs/SIGNING_SETUP.md`.

## 5. Environment `tg-integration`

`integration-telegram.yml` targets the `tg-integration` environment. Create it
and add the four `TG_*` secrets plus a required reviewer. It never runs on pull
requests.

## 6. Verify

```bash
gh run list --repo akunaiku2-ux/2RustTDSikikAAAA --limit 5
gh run view <run-id>
```
