use slint_build::{CompilerConfiguration, DefaultTranslationContext};
use std::path::PathBuf;

fn main() {
    slint_build::compile_with_config(
        "ui/app.slint",
        CompilerConfiguration::new()
            .with_bundled_translations("i18n")
            // The keyboard tests find elements by name (debug builds only).
            .with_debug_info(std::env::var("PROFILE").is_ok_and(|p| p == "debug"))
            // One context for every component: the .po files list plain msgids.
            .with_default_translation_context(DefaultTranslationContext::None),
    )
    .unwrap();

    // The raw Windows binary carries the app icon in its resources (Explorer,
    // shortcuts, taskbar, pinned). The object is made from the .ico by
    // packaging/make-windows-icon.sh; link.exe, rust-lld and GNU ld all take
    // it as an extra linker input.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let icon = dir.join("packaging/cursed-apple-mod-icon.obj");
        println!("cargo:rerun-if-changed={}", icon.display());
        println!(
            "cargo:rerun-if-changed={}",
            dir.join("packaging/cursed-apple-mod.ico").display()
        );
        println!("cargo:rustc-link-arg={}", icon.display());
    }
}
