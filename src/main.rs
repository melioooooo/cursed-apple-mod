slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Software renderer by default (low RAM); SLINT_BACKEND=winit-femtovg opts into GPU.
    if std::env::var_os("SLINT_BACKEND").is_none() {
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .renderer_name("software".into())
            .select()?;
    }
    AppWindow::new()?.run()
}
