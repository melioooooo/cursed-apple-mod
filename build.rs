use slint_build::{CompilerConfiguration, DefaultTranslationContext};

fn main() {
    slint_build::compile_with_config(
        "ui/app.slint",
        CompilerConfiguration::new()
            .with_bundled_translations("i18n")
            // One context for every component: the .po files list plain msgids.
            .with_default_translation_context(DefaultTranslationContext::None),
    )
    .unwrap();
}
