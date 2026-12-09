slint::include_modules!();

#[allow(dead_code)] // wired into the store install flow in Task 13
mod archive;
#[allow(dead_code)] // wired into the Cfg screen in Task 14
mod cfg;
#[allow(dead_code)] // wired into the library/store in Tasks 6 and 8
mod classify;
#[allow(dead_code)] // wired into the module list in Task 13
mod dmm;
#[allow(dead_code)] // wired into the UI in Task 12
mod game;
#[allow(dead_code)] // wired into the UI in Task 12
mod gamebanana;
#[allow(dead_code)] // wired in from Task 14 (onboarding)
mod gameinfo;
#[allow(dead_code)] // wired into the UI in Task 12
mod images;
#[allow(dead_code)] // wired into the UI in Task 12
mod library;
#[allow(dead_code)] // wired into the UI in Task 12
mod share;
#[allow(dead_code)] // wired into the library/store in Tasks 6 and 8
mod vpk;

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
