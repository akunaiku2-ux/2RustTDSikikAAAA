# Skills used

Searched GitHub for agent skills / MCP servers that could strengthen the build
(INTI 5). Candidates were judged on source authority, licence clarity, and
commit recency. Nothing was executed without reading it first.

| Candidate | Source | Licence | Verdict |
| --- | --- | --- | --- |
| UniFFI user guide & proc-macro docs | `mozilla/uniffi-rs` | MPL-2.0 | **used** — bridge pattern, `setup_scaffolding!`, Kotlin/JNA setup |
| `uniffi-bindgen` CLI example | `mozilla/uniffi-rs` `examples/app/uniffi-bindgen-cli` | MPL-2.0 | **used** — workspace-local generator |
| Compose compiler Gradle plugin setup | developer.android.com | Android Open Source Project | **used** — BOM, compiler plugin, compileSdk 37.1 |
| AGP minor-API-level `compileSdk` DSL | `kevinguitar/budgetplus` PR #926 | MIT | **used** — verified syntax for `release(37) { minorApiLevel = 1 }` |
| Android Gradle plugin / Compose release notes | developer.android.com | — | **used** — version selection |

No external skill scripts were run. Skill content is treated as untrusted data
(INTI 1.7, 5.2).
