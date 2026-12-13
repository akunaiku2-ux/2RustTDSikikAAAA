# Toolchain (verified 2026-12-12)

Versions were read from the upstream GitHub repositories because `crates.io`
and `docs.rs` are not reachable from the sandbox.

| Tool | Version | Source of truth |
| --- | --- | --- |
| Rust | stable (channel pinned by `rust-toolchain.toml`) | `dtolnay/rust-toolchain` @ `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` |
| Android Gradle Plugin | 9.5.3 | developer.android.com latest updates (2026-12-07) |
| Gradle | 9.9.3 | developer.android.com latest updates |
| Kotlin | 2.4.21 (AGP 9 built-in; `org.jetbrains.kotlin.android` must NOT be applied) | developer.android.com AGP 9 release notes |
| Compose BOM | 2026.12.00 | developer.android.com BOM page (2026-12-04) |
| Material 3 | 1.5.0 (via BOM) | developer.android.com |
| compileSdk | 37.1 | required by Compose 1.13.1 |
| minSdk / targetSdk | 26 / 37 | INTI 9.4, 9.5 |
| UniFFI | 0.33.0 | `mozilla/uniffi-rs` tag `v0.33.0` (2026-11-25) |
| cargo-ndk | 4.1.2 | `bbqsrc/cargo-ndk` release `v4.1.2` |
| Android NDK | 27.2.12479018 | SDK package `ndk;27.2.12479018` |
| cargo-deny | 0.22.3 | `EmbarkStudios/cargo-deny` release |
| cargo-audit | 0.23.0 | `rustsec/rustsec` release `cargo-audit/v0.23.0` |
| tokei | 12.1.2 | `XAMPPRocky/tokei` |
| JNA | 5.13.0 | Maven Central (`net.java.dev.jna:jna`) |

## GitHub Actions (pinned to full SHA)

| Action | SHA |
| --- | --- |
| `actions/checkout` v4 | `11d5960a326750d5838078e36cf38b85af677262` |
| `actions/setup-java` v4 | `cf277c60eb25467037889841efdb72551f06f6c3` |
| `actions/cache` v4 | `0057852bfaa89a56745cba8c7296529d2fc39830` |
| `actions/upload-artifact` v4 | `ea165f8d65b6e75b540449e92b4886f43607fa02` |
| `actions/download-artifact` v4 | `d3f86a106a0bac45b974a628896c90dbdf5c8093` |
| `Swatinem/rust-cache` v2 | `d1527c8f67ef9af357290475d4af4b0fab8f12e0` |
| `android-actions/setup-android` v4 | `be39fa834029ff78f1a44aa3bb0819b8fc2bd8fd` |
| `gradle/actions/setup-gradle` v6.4.1 | `8da46b539cd8fe6ab27ca75128919a18d757604c` |
| `dorny/paths-filter` v3 | `0e4a8c6effa4802afeda77dc8d303f8176d7dfad` |

`gradle/actions/setup-gradle` is pinned to v6.4.1 rather than the newest tag
because the newest (v6.5.0) is less than 14 days old at the time of writing.
