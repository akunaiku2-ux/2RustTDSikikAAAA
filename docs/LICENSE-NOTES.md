# Licence notes

Project licence: **MIT** (`LICENSE`). Third-party notices: `NOTICE`.

## Reference repositories (read 2026-12-12)

Licence read from the `LICENSE` file in each checkout, not from the README badge.

| Repository | Commit | Licence file | Verdict |
| --- | --- | --- | --- |
| `tgdrive/teldrive` | `49b58a66829fd987433ce75fb72fa471612b8278` | **none present** | unclear → **clean-room only** |
| `Mahmud0808/TeleDrive` | `ad345cb46954c7a4befa7f3f29ccbd461e258b8e` | `LICENSE` = Apache-2.0 | permissive — adaptation allowed with attribution |
| `daveragos/telegrive` | `ff6e448425e2beddd60833458963ae0be01b7d6c` | `LICENSE` = GPL-3.0 | **clean-room only** |
| `AKS-Labs/CloudGallery` | `9a55b2f5f253420cbd09f581263020f88bd1e24c` | `LICENSE` = GPL-3.0 (plus `LICENSE-APACHE-2.0.md`, likely for a vendored component) | **clean-room only** |
| `caamer20/Telegram-Drive` | `e73f676f09a9e8ad6c406050ecdedb63770557d5` | `LICENSE` = GPL-3.0 | **clean-room only**; no name/logo/translation/asset or TDENC2 compatibility without owner approval |

Consequences:
- Behaviour may be studied and re-implemented from scratch (clean-room) for all five.
- Only `Mahmud0808/TeleDrive` code may be adapted directly, with attribution.
- No asset, string, or translation is copied from any of them.

## Adapted code

| Source | Commit | Licence | Adapted into | Attribution |
| --- | --- | --- | --- | --- |
| — | — | — | — | — |

## Dependency licences

Enforced by `deny.toml` + `cargo deny check`; see `docs/DEPENDENCY_POLICY.md`.
