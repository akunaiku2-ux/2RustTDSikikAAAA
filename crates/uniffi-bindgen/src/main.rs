//! Thin wrapper so the workspace can run `uniffi-bindgen` without a global
//! install: `cargo run -p uniffi-bindgen -- generate ...`.

fn main() {
    uniffi::uniffi_bindgen_main();
}
