# Security policy

## Reporting

Report vulnerabilities privately to the repository owner. Do not open a public
issue for an unpatched vulnerability.

## What never belongs in this repository

- API credentials, bot tokens, session strings, keystores, or their base64 forms.
- User data of any kind.
- Secrets in logs, filenames, commit messages, or artifacts.

If you find a secret in the code or history, **do not print its value** — report
the location and recommend rotation.

## Credential handling in the app

- `api_id` / `api_hash` entered by the user are stored in the Android Keystore;
  the hash is never written to logs, crash reports, `BuildConfig`, or the APK.
- Telegram sessions and bot tokens are encrypted at rest with a Keystore-backed key.
- The loopback streaming server binds to `127.0.0.1` only, on a random port, with a
  random per-session token.
- `allowBackup` is disabled; cleartext traffic is disabled.
- No telemetry, analytics, ads, or crash reporting to external servers.

## Supply chain

- All GitHub Actions are pinned to full commit SHAs.
- Minimal `permissions:`; `persist-credentials: false` where push is not needed.
- `pull_request` is used (never `pull_request_target`/`workflow_run`), so fork PRs
  receive no secrets.
- Dependencies are checked with `cargo deny` and `cargo audit`; licenses are
  allow-listed in `deny.toml`.

## Known limitations

The client-side encryption format is **not independently audited**. Losing the
key means the data is unrecoverable. See `docs/ENCRYPTION_SPEC.md` and
`docs/LIMITATIONS.md`.
