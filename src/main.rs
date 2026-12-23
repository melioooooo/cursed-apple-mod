// No console window next to the app on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

slint::include_modules!();

mod archive;
mod assets;
mod audio;
mod cfg;
mod classify;
mod compat;
mod config;
mod culprit;
#[cfg(target_os = "linux")]
mod desktop;
mod dmm;
mod game;
mod gamebanana;
mod gameinfo;
mod health;
mod images;
mod label;
mod library;
mod link;
mod local;
mod log;
mod matches;
mod news;
mod online;
mod originals;
mod share;
mod single;
mod steam;
mod store;
mod update;
#[allow(dead_code)] // used by library and archive
mod vpk;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use slint::{Image, Model, ModelRc, VecModel};

use classify::Kind;
use library::{InstalledMod, Library};

/// A message Slint translates itself (`notice-text` in ui/app.slint): its
/// code, its one value, and whether it is an error.
#[derive(Clone, PartialEq, Debug)]
struct Notice {
    code: &'static str,
    arg: String,
    /// Second value, for the few messages that need one.
    other: String,
    error: bool,
}

impl Notice {
    fn info(code: &'static str, arg: impl Into<String>) -> Self {
        Notice {
            code,
            arg: arg.into(),
            other: String::new(),
            error: false,
        }
    }
    fn error(code: &'static str, arg: impl Into<String>) -> Self {
        Notice {
            code,
            arg: arg.into(),
            other: String::new(),
            error: true,
        }
    }
}

struct App {
    data: PathBuf,
    cache: PathBuf,
    settings: config::Settings,
    game: Option<game::GamePaths>,
    lib: Library,
    /// The folder open in the list of shared files.
    picks_folder: String,
    /// Mod files are being copied to the game's drive.
    copying: std::cell::Cell<bool>,
    /// Play was asked for during that copy: start once it is done.
    play_after_copy: bool,
    /// The player closed the window during that copy: quit once it is done.
    quit_after_copy: bool,
    /// Looking for the mod that breaks the game.
    search: Option<culprit::Search>,
    notice: Option<Notice>,
    notice_action: Option<NoticeAction>,
    store: store::StoreState,
    first_run: bool,
    /// The last list is readable from `.bak` and the player must choose.
    library_broken: bool,
    /// Old `pakNN` files still have to leave `addons/` once Deadlock closes.
    pending_orphan_paks: bool,
    /// DMM installs seen on the first launch (or after picking a folder).
    dmm: Option<Vec<dmm::DmmMod>>,
    /// One import or DMM takeover at a time.
    busy: bool,
    /// Set by the Share page's cancel button during a friend's setup import.
    import_cancel: Option<Arc<AtomicBool>>,
    /// A parsed `.cursed` file waiting for the player's confirmation.
    share_preview: Option<SharePreview>,
    portraits: RefCell<assets::Portraits>,
    /// Mod preview pictures by URL, and the mods already asked for one.
    pictures: RefCell<std::collections::HashMap<String, Image>>,
    asked: RefCell<BTreeSet<String>>,
    /// Community configs looked at this session.
    previews: RefCell<std::collections::HashMap<String, cfg::Community>>,
    /// The saved custom lines last put in the box: typing is only replaced
    /// when they change.
    custom_shown: RefCell<Option<String>>,
    /// Result of the last pre-launch check, and which run is current.
    problems: Vec<health::Problem>,
    /// The player's kept games, the latest first.
    games: Vec<matches::Match>,
    /// Kept since Deadlock was last started.
    games_new: usize,
    /// A `refresh_library` is already on its way (pictures come in bursts).
    pictures_due: bool,
    check_run: u64,
    lib_view: LibView,
    /// Deadlock closed within a minute of starting with mods on.
    quick_exit: bool,
    /// A check started by Play is running.
    play_pending: bool,
    /// A Home check arrived while a Play check ran: replay it once Play's
    /// result has landed.
    check_replay: bool,
    /// The Play that opened the untested-build panel was "Play anyway".
    play_forced: bool,
    /// "No mods" took the paks out: put them back once the game closes, so a
    /// later launch from Steam has the mods again.
    vanilla_run: bool,
    /// Newer release offered in the sidebar, and whether its install runs.
    update_offer: Option<update::Offer>,
    updating: bool,
    /// The newest GameBanana mods of Home's "Just released", and whether they
    /// are being asked for.
    fresh: Vec<gamebanana::ModSummary>,
    fresh_busy: bool,
    /// Bumped each time Home appears or is left: older thumbnail loads stop.
    home_gen: Arc<std::sync::atomic::AtomicU64>,
    /// News pictures being fetched (one thread per address).
    news_loading: RefCell<BTreeSet<String>>,
}

#[derive(Clone, Debug)]
enum NoticeAction {
    Restore(String),
    OpenUpdatePage,
    /// Look for the games just played, on their page.
    SyncGames,
}

/// Last window geometry seen in window events, saved on quit.
#[derive(Default)]
struct WindowMemory {
    width: Option<u32>,
    height: Option<u32>,
    x: Option<i32>,
    y: Option<i32>,
}

/// A `.cursed` file already read and validated, shown before any download.
struct SharePreview {
    file: share::ShareFile,
    source: String,
}

/// What My mods shows. Empty strings mean "all".
#[derive(Default, Clone)]
struct LibView {
    /// A hero, or "misc" for mods without one.
    hero: String,
    kind: String,
    /// "on", "off" or "check" (an update, or partly hidden by another mod).
    status: String,
    query: String,
}

impl App {
    fn new(
        data: PathBuf,
        cache: PathBuf,
        settings: config::Settings,
        game: Option<game::GamePaths>,
        lib: Library,
    ) -> Self {
        let portraits = assets::Portraits::new(&data);
        App {
            data,
            cache,
            settings,
            game,
            lib,
            picks_folder: String::new(),
            copying: Default::default(),
            play_after_copy: false,
            quit_after_copy: false,
            search: None,
            notice: None,
            notice_action: None,
            store: Default::default(),
            first_run: false,
            library_broken: false,
            pending_orphan_paks: false,
            dmm: None,
            busy: false,
            import_cancel: None,
            share_preview: None,
            portraits: RefCell::new(portraits),
            pictures: Default::default(),
            asked: Default::default(),
            previews: Default::default(),
            custom_shown: Default::default(),
            problems: Vec::new(),
            games: Vec::new(),
            games_new: 0,
            pictures_due: false,
            check_run: 0,
            lib_view: Default::default(),
            quick_exit: false,
            play_pending: false,
            check_replay: false,
            play_forced: false,
            vanilla_run: false,
            update_offer: None,
            updating: false,
            fresh: Vec::new(),
            fresh_busy: false,
            home_gen: Default::default(),
            news_loading: Default::default(),
        }
    }

    fn clear_notice(&mut self) {
        self.notice = None;
        self.notice_action = None;
    }

    /// Errors stay: a choice made during onboarding may just have failed.
    fn clear_info_notice(&mut self) {
        if !self.notice.as_ref().is_some_and(|n| n.error) {
            self.clear_notice();
        }
    }

    /// A notice Slint shows in the player's language from its code.
    fn say_code(&mut self, code: &'static str, arg: impl Into<String>) {
        self.notice = Some(Notice::info(code, arg));
        self.notice_action = None;
    }

    /// Same, shown as an error that stays until dismissed.
    fn say_error(&mut self, code: &'static str, arg: impl Into<String>) {
        let arg = arg.into();
        let code = if code == "failed" {
            log::line(&format!("failed: {arg}"));
            failure_code(&arg)
        } else {
            code
        };
        self.notice = Some(Notice::error(code, arg));
        self.notice_action = None;
    }

    /// "`on` is on, `off` is off": enabling a skin switched others off.
    fn say_swapped(&mut self, on: String, off: &[String]) {
        self.say_code("swapped", on);
        if let Some(notice) = &mut self.notice {
            notice.other = off.join(", ");
        }
    }

    /// A coded notice with an "Undo" action that restores `id`.
    fn say_restore(&mut self, code: &'static str, arg: impl Into<String>, id: String) {
        self.say_code(code, arg);
        self.notice_action = Some(NoticeAction::Restore(id));
    }
}

/// What to tell the player about an error whose text is ours or the system's,
/// in English: the ones they can act on, else "see the log".
fn failure_code(error: &str) -> &'static str {
    if error.contains(game::RUNNING) {
        "game-running"
    } else if error.contains(library::NO_SLOT) {
        "slots-full"
    } else {
        "failed"
    }
}

thread_local! {
    static STATE: std::cell::OnceCell<Rc<RefCell<App>>> = const { std::cell::OnceCell::new() };
}

/// Run `f` on the UI thread with the window and the app state (from any thread).
fn on_ui(weak: &slint::Weak<AppWindow>, f: impl FnOnce(&AppWindow, &mut App) + Send + 'static) {
    let _ = weak.upgrade_in_event_loop(move |ui| {
        STATE.with(|state| {
            if let Some(state) = state.get() {
                f(&ui, &mut state.borrow_mut());
            }
        });
    });
}

/// `--version` and `--help` answer on the standard output without opening a
/// window. Anything else (a 1-click link) is left to the app.
fn cli_text(arg: Option<&str>) -> Option<String> {
    let version = env!("CARGO_PKG_VERSION");
    match arg {
        Some("--version" | "-V") => Some(format!("cursed-apple-mod {version}\n")),
        Some("--help" | "-h") => Some(format!(
            "Cursed Apple's Mods {version}\n\
             A light mod manager for Deadlock.\n\n\
             Usage: cursed-apple-mod [--version | --help | --before-game]\n\n\
             \x20 --version, -V   print the version and exit\n\
             \x20 --help, -h      show this help\n\
             \x20 --before-game   plug the mods back in and exit (Steam launch options)\n\n\
             A cursed-apple-mod:https://gamebanana.com/mmdl/... link opens the\n\
             Store on that mod with its file ticked.\n"
        )),
        _ => None,
    }
}

struct LaunchLibrary {
    lib: Library,
    offer_backup: bool,
    rebuilt: bool,
}

fn recover_launch_library(data: &Path, backup_readable: bool) -> LaunchLibrary {
    if backup_readable {
        return LaunchLibrary {
            lib: Library::new(data),
            offer_backup: true,
            rebuilt: false,
        };
    }
    match Library::rebuild_from_store(data) {
        Ok(lib) => LaunchLibrary {
            lib,
            offer_backup: false,
            rebuilt: true,
        },
        Err(re) => {
            log::line(&format!("store rebuild failed: {re}"));
            LaunchLibrary {
                lib: Library::new(data),
                offer_backup: false,
                rebuilt: false,
            }
        }
    }
}

/// Load the list, offering a readable backup when the current file is broken
/// and otherwise rebuilding from `store/`. A missing index next to a readable
/// backup or a previous quarantine is not a first run: keep offering recovery.
fn load_launch_library(data: &Path, notice: &mut Option<Notice>) -> LaunchLibrary {
    match Library::load(data) {
        Ok(lib) => {
            if data.join("library.json").exists() {
                return LaunchLibrary {
                    lib,
                    offer_backup: false,
                    rebuilt: false,
                };
            }
            let backup = Library::backup_readable(data);
            if !backup && !Library::quarantined_index_exists(data) {
                return LaunchLibrary {
                    lib,
                    offer_backup: false,
                    rebuilt: false,
                };
            }
            log::line("library.json missing while a previous list remains");
            *notice = Some(Notice::error("library-reset", ""));
            recover_launch_library(data, backup)
        }
        Err(e) => {
            log::line(&format!("library unreadable: {e}"));
            *notice = Some(Notice::error("library-reset", ""));
            recover_launch_library(data, Library::backup_readable(data))
        }
    }
}

fn sweep_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn sweep_is_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
}

fn sweep_is_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir())
}

/// Delete leftovers of ours at launch: download/import work folders, the
/// updater's half-downloaded binary, and our temp files. Only names we make
/// are touched; foreign files in those folders stay. Callers only run it
/// while holding the single-instance claim, never next to a live download.
fn sweep_launch_leftovers(cache: &Path, data: &Path, exe: Option<&Path>) {
    // `cache/downloads/<mod id>-<attempt>/`
    let downloads = cache.join("downloads");
    if let Ok(items) = std::fs::read_dir(&downloads) {
        for item in items.flatten() {
            let path = item.path();
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some((mod_id, attempt)) = name.split_once('-') else {
                continue;
            };
            if sweep_digits(mod_id) && sweep_digits(attempt) && sweep_is_dir(&path) {
                let _ = std::fs::remove_dir_all(&path);
            }
        }
    }
    let _ = std::fs::remove_dir(&downloads);

    // The flat VPKs an interrupted local import leaves.
    let add = cache.join("add");
    if sweep_is_dir(&add) {
        let _ = std::fs::remove_dir_all(&add);
    }

    // `cache/import/<mod id>/` for shared profiles, and the flat VPKs older
    // versions left directly in `cache/import/`.
    let import = cache.join("import");
    if let Ok(items) = std::fs::read_dir(&import) {
        for item in items.flatten() {
            let path = item.path();
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if sweep_digits(name) && sweep_is_dir(&path) {
                let _ = std::fs::remove_dir_all(&path);
            } else if name.to_ascii_lowercase().ends_with(".vpk") && sweep_is_file(&path) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    let _ = std::fs::remove_dir(&import);

    // `cache/configs/<file id>.7z` and its `.part`.
    let configs = cache.join("configs");
    if let Ok(items) = std::fs::read_dir(&configs) {
        for item in items.flatten() {
            let path = item.path();
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let id = name
                .strip_suffix(".7z")
                .or_else(|| name.strip_suffix(".part"));
            if id.is_some_and(sweep_digits) && sweep_is_file(&path) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }

    for path in [
        data.join("library.json.tmp"),
        data.join("settings.json.tmp"),
        cache.join("news.json.tmp"),
    ] {
        if sweep_is_file(&path) {
            let _ = std::fs::remove_file(&path);
        }
    }

    // Store journal temps and trash entry temps.
    let store = data.join("store");
    if let Ok(items) = std::fs::read_dir(&store) {
        for item in items.flatten() {
            let path = item.path();
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if (name.ends_with(".add.json.tmp") || name.ends_with(".update.json.tmp"))
                && sweep_is_file(&path)
            {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    let trash = data.join("trash");
    if let Ok(items) = std::fs::read_dir(&trash) {
        for item in items.flatten() {
            let dir = item.path();
            if !sweep_is_dir(&dir) {
                continue;
            }
            for name in ["entry.json.tmp", ".removing.tmp", ".restoring.tmp"] {
                let path = dir.join(name);
                if sweep_is_file(&path) {
                    let _ = std::fs::remove_file(&path);
                }
            }
        }
    }

    if let Some(exe) = exe {
        let mut new = exe.as_os_str().to_os_string();
        new.push(".new");
        let new = PathBuf::from(new);
        let mut part = new.as_os_str().to_os_string();
        part.push(".part");
        let part = PathBuf::from(part);
        if sweep_is_file(&new) {
            let _ = std::fs::remove_file(&new);
        }
        if sweep_is_file(&part) {
            let _ = std::fs::remove_file(&part);
        }
    }
}

/// Remove our `.tmp` writes next to `gameinfo.gi` and in `addons/`.
fn sweep_game_leftovers(game: &game::GamePaths) {
    for name in [
        "gameinfo.gi.tmp",
        "gameinfo.gi.cursed-backup.tmp",
        "gameinfo.gi.cursed-backup-build.tmp",
    ] {
        let path = game.root.join(name);
        if sweep_is_file(&path) {
            let _ = std::fs::remove_file(&path);
        }
    }
    let addons = game.addons();
    if let Ok(items) = std::fs::read_dir(&addons) {
        for item in items.flatten() {
            let path = item.path();
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let ours = name
                .strip_prefix("pak")
                .and_then(|rest| rest.strip_suffix("_dir.vpk.tmp"))
                .is_some_and(|slot| slot.len() == 2 && sweep_digits(slot));
            if ours && sweep_is_file(&path) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    // The browser starts us with a GameBanana 1-click link as argument.
    let arg = std::env::args().nth(1);
    if let Some(text) = cli_text(arg.as_deref()) {
        use std::io::Write;
        let _ = std::io::stdout().write_all(text.as_bytes());
        return Ok(());
    }
    // Steam calls us right before Deadlock (its launch options).
    if arg.as_deref() == Some(steam::FLAG) {
        steam::before_game();
        let command: Vec<String> = std::env::args().skip(2).collect();
        std::process::exit(steam::run(&command));
    }

    // glibc keeps freed memory in per-thread arenas and stops returning large
    // buffers: decoding artwork and thumbnails would stay resident.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: called before any other thread exists.
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 2);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 128 * 1024);
    }

    // Software renderer by default (low RAM); SLINT_BACKEND=winit-femtovg opts into GPU.
    if std::env::var_os("SLINT_BACKEND").is_none() {
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .renderer_name("software".into())
            .select()?;
    }

    let data = config::data_dir();
    let cache = config::cache_dir();

    // A second launch brings the open window forward instead. Debug builds
    // skip it so headless captures can run next to the app.
    let instance = if cfg!(debug_assertions) {
        None
    } else {
        match single::claim(&data, arg.as_deref()) {
            Some(listener) => Some(listener),
            None => return Ok(()),
        }
    };
    let owns_instance = instance.is_some();
    log::init(&cache);
    log::line(&format!(
        "start v{} on {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    let current_exe = std::env::current_exe().ok();
    // Only clear leftovers when this launch owns the single instance: another
    // running app (or a debug build next to it) may still be downloading.
    if owns_instance {
        sweep_launch_leftovers(&cache, &data, current_exe.as_deref());
    }

    let mut notice = None;
    let (settings, first_run) = match config::Settings::load(&data) {
        Ok(loaded) => config::Settings::first_launch(loaded),
        Err(e) => {
            log::line(&format!("settings unreadable: {e}"));
            notice = Some(Notice::error("settings-reset", ""));
            (config::Settings::default(), false)
        }
    };

    if owns_instance && let Some(why) = update::take_failed_install(&std::env::temp_dir()) {
        log::line(&format!("last app update failed: {why}"));
        // Keep an earlier settings-reset notice.
        notice = notice.or(Some(Notice::error("update-failed", "")));
    }

    let version = env!("CARGO_PKG_VERSION").to_string();
    let show_notes = update::should_show(settings.last_seen.as_deref(), &version, first_run);
    let (game, game_notice) = resolve_game(&settings);
    log::line(&format!(
        "game folder: {}",
        game.as_ref()
            .map_or("not found".into(), |g| g.root.display().to_string())
    ));
    if game_notice.is_some() {
        notice = game_notice;
    }

    if let Some(game) = &game {
        sweep_game_leftovers(game);
    }
    let loaded = load_launch_library(&data, &mut notice);
    let mut lib = loaded.lib;
    let library_broken = loaded.offer_backup;
    let library_rebuilt = loaded.rebuilt;
    if !library_broken && let Err(e) = lib.recover_store() {
        log::line(&format!("store recovery failed: {e}"));
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if !library_broken {
        lib.purge_trash(now);
    }
    // Store images are not kept on disk any more (older versions cached every
    // thumbnail, and audio previews piled up): only installed mods' pictures stay.
    let _ = std::fs::remove_dir_all(cache.join("thumbs"));
    let _ = std::fs::remove_dir_all(cache.join("previews"));
    if !library_broken {
        let keep: Vec<&str> = lib.mods.iter().filter_map(|m| m.image.as_deref()).collect();
        images::prune(&cache.join("pictures"), &keep);
    }

    // Deadlock updates and other managers may rewrite gameinfo.gi: repair at
    // every launch, and re-place our paks if a slot was removed.
    // While the game runs these wait: its banner says so, and the home check
    // offers the repair once it closes.
    let busy = |e: &std::io::Error| e.kind() == std::io::ErrorKind::ResourceBusy;
    let mut pending_orphan_paks = false;
    if let Some(game) = &game {
        // One game check for both writes (each one starts `tasklist` on
        // Windows).
        match game::ensure_closed() {
            Err(e) if busy(&e) => {
                // A rebuilt list still has old paks in addons: clean them once
                // Deadlock closes.
                pending_orphan_paks = library_rebuilt;
            }
            Err(e) => notice = Some(Notice::error("addons-failed", e.to_string())),
            Ok(()) => {
                if library_rebuilt
                    && let Err(e) =
                        library::remove_orphan_paks(&lib.data().join("store"), &game.addons())
                {
                    log::line(&format!("orphan paks cleanup failed: {e}"));
                    notice = Some(Notice::error("addons-failed", e.to_string()));
                    pending_orphan_paks = true;
                }
                library::sweep_ahead(&game.addons());
                lib.defer_copies = true;
                if let Err(e) = lib.sync_checked(game) {
                    notice = Some(Notice::error("addons-failed", e.to_string()));
                }
                // Same for the FPS convars: a game update drops them.
                if settings.cfg != cfg::CfgState::default()
                    && let Err(e) = cfg::write_checked(game, &settings.cfg)
                {
                    notice = Some(Notice::error("fps-failed", e.to_string()));
                }
            }
        }
    }

    lib.defer_copies = true;
    let dmm = game
        .as_ref()
        .and_then(|g| dmm::read(&g.addons()))
        .filter(|mods| !mods.is_empty());
    let mut app = App::new(data, cache, settings, game, lib);
    app.notice = notice;
    app.first_run = first_run;
    app.library_broken = library_broken;
    app.pending_orphan_paks = pending_orphan_paks;
    app.dmm = dmm;
    // A new game build: the launch repairs above already ran, say so once.
    if let Some(steam) = app.game.as_ref().and_then(game::steam_state)
        && steam.ready
        && app.settings.last_build.as_ref() != Some(&steam.build)
    {
        if app.settings.last_build.is_some() && app.notice.is_none() {
            app.say_code("game-updated", "");
        }
        app.settings.last_build = Some(steam.build);
    }
    // Remember this launch, so the next app update knows to show its notes.
    app.settings.last_seen = Some(version);
    if let Err(e) = app.settings.save(&app.data) {
        app.say_error("save-failed", e.to_string());
    }
    let language = app
        .settings
        .language
        .clone()
        .unwrap_or_else(system_language);

    // Import the game fonts into the app's data folder, then register them.
    // Fonts come from the real install even when CURSED_GAME_DIR points at a
    // fake one.
    let font_source = app
        .game
        .as_ref()
        .filter(|g| !assets::game_font_files(g).is_empty())
        .cloned()
        .or_else(game::discover);
    let fonts = assets::load_fonts(font_source.as_ref(), &app.data);
    log::line(&format!("game fonts loaded: {fonts}"));

    let _ = slint::set_xdg_app_id("cursed-apple-mod");
    // App-menu entry and 1-click link handler for the downloaded binary;
    // cargo builds keep out of it.
    if let Ok(exe) = std::env::current_exe()
        && !exe.components().any(|c| c.as_os_str() == "target")
    {
        #[cfg(target_os = "linux")]
        if let Some(share) = dirs::data_dir() {
            let _ = desktop::install(&share, &exe);
        }
        #[cfg(windows)]
        let _ = link::register(&exe);
    }
    let ui = AppWindow::new()?;
    label::attach(&ui);
    // Slint tells the focused control it is "out" when the window is not the
    // active one, but has no property for it: the focus check needs to know.
    // The same events remember the window's size and place for next launch.
    let window_memory = Rc::new(RefCell::new(WindowMemory::default()));
    {
        use slint::winit_030::{EventResult, WinitWindowAccessor, winit};
        let weak = ui.as_weak();
        let memory = window_memory.clone();
        ui.window().on_winit_window_event(move |window, event| {
            use winit::event::WindowEvent;
            match event {
                WindowEvent::Focused(active) => {
                    if let Some(ui) = weak.upgrade() {
                        ui.global::<Focus>().set_active(*active);
                    }
                }
                WindowEvent::Moved(pos) => {
                    let mut m = memory.borrow_mut();
                    m.x = Some(pos.x);
                    m.y = Some(pos.y);
                }
                WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                    let scale = window.scale_factor();
                    let mut m = memory.borrow_mut();
                    m.width = Some((size.width as f32 / scale).round() as u32);
                    m.height = Some((size.height as f32 / scale).round() as u32);
                }
                _ => {}
            }
            EventResult::Propagate
        });
    }
    ui.global::<Labels>()
        .on_tilted(|text, size, angle, w, h, centered, _revision| {
            label::image(&text, size, angle, w, h, centered)
        });
    if let Some(listener) = instance {
        let weak = ui.as_weak();
        single::listen(listener, move |arg| {
            on_ui(&weak, move |ui, app| {
                bring_forward(ui);
                // Opened again: the player wants it after all.
                app.quit_after_copy = false;
                if let Some((mod_id, file)) = link::parse(&arg) {
                    store::one_click(ui, app, mod_id, file);
                }
            });
        });
    }
    // The translation must be selected after the first component exists.
    let _ = slint::select_bundled_translation(&language);
    // Dev aid for screenshots: open on a given page (0 Store … 4 Settings).
    if let Some(page) = std::env::var("CURSED_PAGE")
        .ok()
        .and_then(|p| p.parse().ok())
    {
        ui.set_page(page);
    }
    // Dev aid: start at a given size, e.g. CURSED_SIZE=1920x1040.
    let size_override = std::env::var("CURSED_SIZE")
        .ok()
        .and_then(|v| v.split_once('x').map(|(w, h)| (w.parse(), h.parse())))
        .and_then(|(w, h)| match (w, h) {
            (Ok(w), Ok(h)) => Some((w, h)),
            _ => None,
        });
    if let Some((w, h)) = size_override {
        ui.window().set_size(slint::LogicalSize::new(w, h));
    }
    // Put the window back where the player left it, then fit it to today's
    // screens once the window exists (a display may have been unplugged).
    if size_override.is_none()
        && let Some(place) = app.settings.window
    {
        ui.window().set_size(slint::LogicalSize::new(
            place.width as f32,
            place.height as f32,
        ));
        if let (Some(x), Some(y)) = (place.x, place.y) {
            ui.window().set_position(slint::PhysicalPosition::new(x, y));
        }
        let weak = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(50), move || {
            use slint::winit_030::{WinitWindowAccessor, winit};
            let Some(ui) = weak.upgrade() else { return };
            let fitted = ui.window().with_winit_window(|w| {
                let mut monitors = Vec::new();
                let mut add = |m: winit::monitor::MonitorHandle| {
                    let size = m.size();
                    let at = m.position();
                    let rect = config::ScreenRect {
                        x: at.x,
                        y: at.y,
                        width: size.width,
                        height: size.height,
                    };
                    if !monitors.contains(&rect) {
                        monitors.push(rect);
                    }
                };
                if let Some(primary) = w.primary_monitor() {
                    add(primary);
                }
                for monitor in w.available_monitors() {
                    add(monitor);
                }
                place.fit(w.scale_factor() as f32, &monitors)
            });
            if let Some(fitted) = fitted {
                ui.window()
                    .set_size(slint::PhysicalSize::new(fitted.width, fitted.height));
                if let Some((x, y)) = fitted.position {
                    ui.window().set_position(slint::PhysicalPosition::new(x, y));
                }
            }
        });
    }
    refresh_all(&ui, &app);

    let state = Rc::new(RefCell::new(app));
    STATE.with(|s| s.set(state.clone()).ok());
    wire(&ui, &state);
    store::wire(&ui, &state);

    // Dev aids for the test setup and screenshots (also used by CURSED_PAGE).
    #[cfg(debug_assertions)]
    {
        if let Ok(path) = std::env::var("CURSED_EXPORT") {
            export_share(&ui, &mut state.borrow_mut(), PathBuf::from(path));
        }
        if let Ok(path) = std::env::var("CURSED_IMPORT") {
            import_share(&ui, &mut state.borrow_mut(), path);
        }
        // CURSED_ONBOARD=0|1|2: the onboarding step shown first.
        if let Some(step) = std::env::var("CURSED_ONBOARD")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            ui.set_onboarding_start(step);
        }
        // CURSED_OPEN=mod:<id> | store:<gb id> | trash | picks | space | untested | updates | whatsnew: a panel or sheet open.
        if let Ok(what) = std::env::var("CURSED_OPEN") {
            match what.split_once(':') {
                Some((kind @ ("mod" | "files" | "pics"), id)) => {
                    // After start-up, when nothing holds the app state. "files": an
                    // installed mod with an update that offers 24 files. "pics": two
                    // pictures and a check that found it up to date.
                    let (weak, id, files) = (ui.as_weak(), id.to_string(), kind == "files");
                    let pics = kind == "pics";
                    slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
                        let Some(ui) = weak.upgrade() else { return };
                        ui.invoke_open_mod(id.as_str().into());
                        if pics {
                            let picture = |w: u32, h: u32| {
                                let mut px =
                                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(w, h);
                                for (i, p) in px.make_mut_slice().iter_mut().enumerate() {
                                    let (x, y) = (i as u32 % w, i as u32 / w);
                                    *p = slint::Rgba8Pixel::new(
                                        (x * 255 / w) as u8,
                                        (y * 255 / h) as u8,
                                        140,
                                        255,
                                    );
                                }
                                Image::from_rgba8(px)
                            };
                            let images = vec![picture(1280, 720), picture(600, 900)];
                            ui.set_detail_big(images[0].clone());
                            ui.set_detail_images(ModelRc::new(VecModel::from(images)));
                            ui.set_detail_check("current".into());
                        }
                        if files {
                            let rows: Vec<FileRow> = (0..24)
                                .map(|i| FileRow {
                                    id: i,
                                    name: format!("A_rather_long_file_name_{i}.vpk").into(),
                                    size_kb: 300.0 * (i + 1) as f32,
                                    checked: i % 3 == 0,
                                })
                                .collect();
                            ui.set_detail_files(ModelRc::new(VecModel::from(rows)));
                            ui.set_detail_updatable(true);
                            ui.set_detail_author("Somebody".into());
                            ui.set_detail_downloads("12 345".into());
                            ui.set_detail_likes("678".into());
                            ui.set_detail_updated("3 days ago".into());
                            ui.set_detail_text("A long description. ".repeat(40).into());
                        }
                    });
                }
                // A GameBanana mod's store sheet (network).
                Some(("store", id)) => {
                    let (weak, id) = (ui.as_weak(), id.parse().unwrap_or(0));
                    slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
                        if let Some(ui) = weak.upgrade() {
                            ui.invoke_store_open(id);
                        }
                    });
                }
                _ if what == "trash" => ui.set_trash_open(true),
                // Once the callbacks are there.
                _ if what == "picks" || what == "space" => {
                    let (weak, picks) = (ui.as_weak(), what == "picks");
                    slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
                        match weak.upgrade() {
                            Some(ui) if picks => ui.invoke_open_picks(),
                            Some(ui) => ui.invoke_open_space(),
                            None => {}
                        }
                    });
                }
                _ if what == "untested" => ui.set_untested_open(true),
                _ if what == "updates" => {
                    let row = |id: &str, name: &str, choose| UpdateRow {
                        id: id.into(),
                        name: name.into(),
                        choose,
                    };
                    ui.set_update_rows(ModelRc::new(VecModel::from(vec![
                        row(
                            "a",
                            "A very long mod name that goes on and on and on and on",
                            false,
                        ),
                        row("b", "Short", true),
                    ])));
                    ui.set_updates_open(true);
                }
                _ if what == "whatsnew" => {
                    ui.set_whats_new("Fixed a few things.\nAdded others.".into())
                }
                _ => {}
            }
        }
        // Saves an image of our own window only, then quits.
        if let Ok(path) = std::env::var("CURSED_SNAPSHOT") {
            let weak = ui.as_weak();
            if std::env::var_os("CURSED_BIG").is_some() {
                ui.window().set_size(slint::LogicalSize::new(1500.0, 900.0));
            }
            // CURSED_INPUT="2:c:300,200;4:s:400,300,-900": at 2 s click, at 4 s scroll.
            let input = std::env::var("CURSED_INPUT").unwrap_or_default();
            for step in input.split(';') {
                let mut parts = step.splitn(3, ':');
                let (Some(at), Some(kind), Some(args)) = (parts.next(), parts.next(), parts.next())
                else {
                    continue;
                };
                let at = std::time::Duration::from_secs_f32(at.parse().unwrap_or(1.0));
                let n: Vec<f32> = args.split(',').filter_map(|v| v.parse().ok()).collect();
                let (weak, click) = (ui.as_weak(), kind == "c");
                let (text, resize) = (kind == "t", kind == "r");
                let (key, combo, words) = (kind == "k", args.to_string(), args.to_string());
                slint::Timer::single_shot(at, move || {
                    use slint::platform::{Key, PointerEventButton, WindowEvent};
                    let Some(ui) = weak.upgrade() else { return };
                    let at = |i: usize| n.get(i).copied().unwrap_or_default();
                    let position = slint::LogicalPosition::new(at(0), at(1));
                    let send = |e| ui.window().dispatch_event(e);
                    if resize {
                        // "1:r:910,512": resize the window.
                        ui.window().set_size(slint::LogicalSize::new(at(0), at(1)));
                        return;
                    }
                    if text {
                        for c in words.chars() {
                            let text = slint::SharedString::from(c);
                            send(WindowEvent::KeyPressed { text: text.clone() });
                            send(WindowEvent::KeyReleased { text });
                        }
                        return;
                    }
                    if key {
                        // "ctrl+2", "Escape", "ctrl+f": modifier keys first, then the key.
                        let parts: Vec<&str> = combo.split('+').collect();
                        let mut mods: Vec<slint::SharedString> = Vec::new();
                        for token in &parts[..parts.len().saturating_sub(1)] {
                            match *token {
                                "ctrl" | "control" => mods.push(Key::Control.into()),
                                "shift" => mods.push(Key::Shift.into()),
                                "alt" => mods.push(Key::Alt.into()),
                                _ => {}
                            }
                        }
                        let main: slint::SharedString = match parts.last().copied().unwrap_or("") {
                            "Escape" | "Esc" => Key::Escape.into(),
                            "Enter" => Key::Return.into(),
                            "Tab" => Key::Tab.into(),
                            "Left" => Key::LeftArrow.into(),
                            "Right" => Key::RightArrow.into(),
                            other => other
                                .chars()
                                .next()
                                .map(slint::SharedString::from)
                                .unwrap_or_default(),
                        };
                        for m in &mods {
                            send(WindowEvent::KeyPressed { text: m.clone() });
                        }
                        send(WindowEvent::KeyPressed { text: main.clone() });
                        send(WindowEvent::KeyReleased { text: main });
                        for m in mods.iter().rev() {
                            send(WindowEvent::KeyReleased { text: m.clone() });
                        }
                        return;
                    }
                    send(WindowEvent::PointerMoved { position });
                    if click {
                        let button = PointerEventButton::Left;
                        send(WindowEvent::PointerPressed { position, button });
                        send(WindowEvent::PointerReleased { position, button });
                    } else {
                        send(WindowEvent::PointerScrolled {
                            position,
                            delta_x: 0.0,
                            delta_y: at(2),
                        });
                    }
                });
            }
            let wait = std::env::var("CURSED_WAIT")
                .ok()
                .and_then(|v| v.parse().ok());
            slint::Timer::single_shot(
                std::time::Duration::from_secs(wait.unwrap_or(5)),
                move || {
                    let Some(ui) = weak.upgrade() else { return };
                    match ui.window().take_snapshot() {
                        Ok(shot) => {
                            let saved = image::save_buffer(
                                &path,
                                shot.as_bytes(),
                                shot.width(),
                                shot.height(),
                                image::ExtendedColorType::Rgba8,
                            );
                            if let Err(e) = saved {
                                eprintln!("snapshot: {e}");
                            }
                        }
                        Err(e) => eprintln!("snapshot: {e}"),
                    }
                    let _ = slint::quit_event_loop();
                },
            );
        }
        if std::env::var_os("CURSED_TAKEOVER").is_some() {
            takeover_dmm(&ui.as_weak(), &state);
        }
    }

    store::start(&ui, &mut state.borrow_mut());
    draw_brand(&ui);
    run_check(&ui, &mut state.borrow_mut(), false);
    if let Some((mod_id, file)) = arg.as_deref().and_then(link::parse) {
        store::one_click(&ui, &mut state.borrow_mut(), mod_id, file);
    }
    watch_game(&ui);
    collect_games(&ui, Look::Quiet);
    check_app_update(&ui, &state);
    let french = current_language(&state.borrow().settings).starts_with("fr");
    check_whats_new(&ui, show_notes, french);
    show_news(
        &ui,
        &state.borrow(),
        news::load(&news_file(&state.borrow())),
    );
    if ui.get_page() == 0 {
        home_shown(&ui, &mut state.borrow_mut(), true);
    }

    ui.window().on_close_requested({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else {
                return slint::CloseRequestResponse::HideWindow;
            };
            close_window(&ui, &mut state.borrow_mut())
        }
    });
    let result = ui.run();
    let mut app = state.borrow_mut();
    // A dev size (screenshots) is not the player's choice: do not remember it.
    if size_override.is_none() {
        let memory = window_memory.borrow();
        if let (Some(width), Some(height)) = (memory.width, memory.height) {
            let old = app.settings.window;
            app.settings.window = Some(config::WindowPlace {
                width,
                height,
                x: memory.x.or(old.and_then(|p| p.x)),
                y: memory.y.or(old.and_then(|p| p.y)),
            });
            if let Err(e) = app.settings.save(&app.data) {
                log::line(&format!("window place not saved: {e}"));
            }
        }
    }
    app.store.stop_audio();
    drop_search(&mut app);
    // Quit after "No mods": put the mods back if Deadlock is closed. Files still
    // to copy to another drive wait for the next launch: copied here, with no
    // window, the app would look closed and refuse to open again.
    put_mods_back(&mut app);
    result
}

/// After a "No mods" run, place the mods again. The game may have been
/// relaunched since the watcher last saw it closed, so check it fresh; if it
/// is running, leave the mods off and the next launch puts them back.
fn put_mods_back(app: &mut App) {
    if !app.vanilla_run {
        return;
    }
    let Some(game) = app.game.clone() else { return };
    drop_alone(app);
    match app.lib.sync(&game) {
        Ok(()) => {
            app.vanilla_run = false;
            log::line("mods put back after a run without mods");
        }
        Err(e) if e.kind() == std::io::ErrorKind::ResourceBusy => {
            log::line("mods kept off: Deadlock is running");
        }
        Err(e) => app.say_error("addons-failed", e.to_string()),
    }
}

/// Show the release notes window when the app was just updated.
fn check_whats_new(ui: &AppWindow, show: bool, french: bool) {
    ui.on_whats_new_done({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_whats_new("".into());
            }
        }
    });
    // Home keeps the notes of this version at hand, shown or not.
    let version = env!("CARGO_PKG_VERSION").to_string();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Some(text) = update::notes(&version, french) else {
            return;
        };
        on_ui(&weak, move |ui, _| {
            let lines: Vec<slint::SharedString> = news::notes_lines(&text)
                .into_iter()
                .map(Into::into)
                .collect();
            ui.set_home_notes_lines(ModelRc::new(VecModel::from(lines)));
            ui.set_home_notes(text.as_str().into());
            if show {
                ui.set_whats_new(text.into());
            }
        });
    });
}

fn news_file(app: &App) -> PathBuf {
    app.cache.join("news.json")
}

/// Size of the latest announcement's picture, as Slint's `NewsLook` draws it.
const HERO: (f32, f32) = (400.0, 188.0);

/// Show Valve's announcements: the latest large, the others as lines. Its
/// picture is cached on disk, so it also shows offline.
fn show_news(ui: &AppWindow, app: &App, items: Vec<news::Item>) {
    let row = |i: &news::Item| {
        let day = store::day(i.date);
        let mut parts = day.split('-').skip(1);
        NewsItem {
            title: i.title.as_str().into(),
            url: i.url.as_str().into(),
            month: parts.next().unwrap_or_default().into(),
            day: parts.next().unwrap_or_default().into(),
            excerpt: i.excerpt.as_str().into(),
            picture: Image::default(),
            has_picture: i.image.is_some(),
        }
    };
    let mut rows = items.iter().map(row);
    let mut latest = rows.next().unwrap_or_default();
    let old = ui.get_home_news_latest();
    if old.url == latest.url {
        latest.picture = old.picture;
    }
    let loaded = latest.picture.size().width > 0;
    ui.set_home_news_latest(latest);
    ui.set_home_news_rest(ModelRc::new(VecModel::from(rows.collect::<Vec<_>>())));
    let dir = app.cache.join("news");
    let url = items.first().and_then(|i| i.image.clone());
    images::prune(&dir, &url.as_deref().into_iter().collect::<Vec<_>>());
    let Some(url) = url.filter(|_| !loaded) else {
        return;
    };
    if !app.news_loading.borrow_mut().insert(url.clone()) {
        return;
    }
    let page = items[0].url.clone();
    let scale = ui.window().scale_factor();
    let size = ((HERO.0 * scale) as u32, (HERO.1 * scale) as u32);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let picture = images::cover(&url, &dir, size.0, size.1);
        on_ui(&weak, move |ui, app| {
            app.news_loading.borrow_mut().remove(&url);
            let mut latest = ui.get_home_news_latest();
            if latest.url != page.as_str() {
                return;
            }
            match picture {
                Ok(pixels) => {
                    latest.picture = Image::from_rgba8(pixels);
                    latest.has_picture = true;
                }
                Err(e) => {
                    log::line(&format!("news picture: {e}"));
                    latest.has_picture = false;
                }
            }
            ui.set_home_news_latest(latest);
        });
    });
}

/// Ask Steam for the news, off the UI thread; a failure keeps what is shown.
fn refresh_news(weak: &slint::Weak<AppWindow>) {
    if let Some(items) = news::fetch() {
        on_ui(weak, move |ui, app| {
            news::save(&news_file(app), &items);
            show_news(ui, app, items);
        });
    }
}

/// Home appears or is left. The "Just released" pictures only live while it
/// is shown.
fn home_shown(ui: &AppWindow, app: &mut App, shown: bool) {
    app.home_gen.fetch_add(1, Ordering::Relaxed);
    if shown {
        return show_fresh(ui, app);
    }
    let model = ui.get_home_fresh();
    for i in 0..model.row_count() {
        if let Some(mut tile) = model.row_data(i) {
            tile.picture = Image::default();
            model.set_row_data(i, tile);
        }
    }
}

fn show_fresh(ui: &AppWindow, app: &mut App) {
    if app.fresh.is_empty() {
        if !app.fresh_busy {
            app.fresh_busy = true;
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let found = gamebanana::list(1, gamebanana::Sort::Latest, None, false);
                on_ui(&weak, move |ui, app| {
                    app.fresh_busy = false;
                    match found {
                        Ok((mods, _)) => app.fresh = mods.into_iter().take(4).collect(),
                        Err(e) => log::line(&format!("just released: {e}")),
                    }
                    if ui.get_page() == 0 && !app.fresh.is_empty() {
                        show_fresh(ui, app);
                    }
                });
            });
        }
        return;
    }
    let old = ui.get_home_fresh();
    let tiles: Vec<PicTile> = app
        .fresh
        .iter()
        .map(|s| PicTile {
            id: s.id.to_string().into(),
            name: s.name.as_str().into(),
            subtitle: if s.subcategory.is_empty() {
                &s.category
            } else {
                &s.subcategory
            }
            .as_str()
            .into(),
            kind: store::category_kind(&s.category).into(),
            picture: (0..old.row_count())
                .filter_map(|i| old.row_data(i))
                .find(|t| t.id == s.id.to_string().as_str())
                .map(|t| t.picture)
                .unwrap_or_default(),
            portrait: Image::default(),
        })
        .collect();
    let missing: Vec<(String, String, bool)> = tiles
        .iter()
        .zip(&app.fresh)
        .filter(|(t, s)| t.picture.size().width == 0 && s.thumb.is_some())
        .map(|(t, s)| {
            let url = s.thumb.clone().unwrap_or_default();
            (t.id.to_string(), url, store::veiled(app, s))
        })
        .collect();
    ui.set_home_fresh(ModelRc::new(VecModel::from(tiles)));
    let scale = ui.window().scale_factor();
    let size = ((232.0 * scale) as u32, (130.0 * scale) as u32);
    let weak = ui.as_weak();
    let (generation, now) = (app.home_gen.clone(), app.home_gen.load(Ordering::Relaxed));
    std::thread::spawn(move || {
        for (id, url, veiled) in missing {
            // Home was left or shown again meanwhile: a newer load owns this.
            if generation.load(Ordering::Relaxed) != now {
                return;
            }
            let Ok(mut pixels) = images::cover_fresh(&url, size.0, size.1) else {
                continue;
            };
            if veiled {
                pixels = images::veil(&pixels);
            }
            let generation = generation.clone();
            on_ui(&weak, move |ui, _| {
                // Home was left meanwhile: the picture is not kept.
                if ui.get_page() != 0 || generation.load(Ordering::Relaxed) != now {
                    return;
                }
                let model = ui.get_home_fresh();
                if let Some(i) = (0..model.row_count())
                    .find(|&i| model.row_data(i).is_some_and(|t| t.id == id.as_str()))
                    && let Some(mut tile) = model.row_data(i)
                {
                    tile.picture = Image::from_rgba8(pixels);
                    model.set_row_data(i, tile);
                }
            });
        }
    });
}

/// Look for a newer release once per launch and show it in the sidebar.
fn check_app_update(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_start_update({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            start_update(&ui, &mut app);
        }
    });
    let weak = ui.as_weak();
    // At launch, then every 6 hours: an app left open still hears of a release.
    std::thread::spawn(move || {
        loop {
            refresh_news(&weak);
            if let Some(offer) = update::latest() {
                log::line(&format!("update available: v{}", offer.version));
                on_ui(&weak, move |ui, app| {
                    if app.updating {
                        return;
                    }
                    ui.set_update_version(offer.version.clone().into());
                    app.update_offer = Some(offer);
                });
            }
            if let Some(tested) = compat::fetch() {
                on_ui(&weak, move |ui, app| {
                    if app.settings.tested_build == Some(tested) {
                        return;
                    }
                    app.settings.tested_build = Some(tested);
                    if let Err(e) = app.settings.save(&app.data) {
                        app.say_error("save-failed", e.to_string());
                    }
                    run_check(ui, app, false);
                });
            }
            std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
        }
    });
}

/// Download, verify, swap the binary and restart the app. One run at a time;
/// errors return to the offer with a notice that opens the release page.
fn start_update(ui: &AppWindow, app: &mut App) {
    if app.updating {
        return;
    }
    let Some(offer) = app.update_offer.clone() else {
        return;
    };
    if offer.asset_url.is_none() || offer.sums_url.is_none() || offer.asset_name.is_none() {
        // No file to swap on this platform or in this release: open its page.
        let _ = open_url(&offer.page_url);
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            log::line(&format!("update failed: cannot find the app file: {e}"));
            app.say_error("update-failed", "");
            app.notice_action = Some(NoticeAction::OpenUpdatePage);
            return show_notice(ui, app);
        }
    };
    let downloaded = {
        let Some(dir) = exe.parent() else {
            log::line("update failed: the app file has no folder");
            app.say_error("update-failed", "");
            app.notice_action = Some(NoticeAction::OpenUpdatePage);
            return show_notice(ui, app);
        };
        let mut name = exe.file_name().unwrap_or_default().to_os_string();
        name.push(".new");
        dir.join(name)
    };
    app.updating = true;
    app.clear_notice();
    show_notice(ui, app);
    ui.set_update_state(1);
    ui.set_update_progress(0);
    log::line(&format!("updating to v{}", offer.version));
    let weak = ui.as_weak();
    let pid = std::process::id();
    std::thread::spawn(move || {
        let mut last = -1i32;
        let result = update::download(&offer, &downloaded, &mut |done, total| {
            let percent = (done * 100).checked_div(total).unwrap_or(0).min(100) as i32;
            if percent == last {
                return;
            }
            last = percent;
            on_ui(&weak, move |ui, app| {
                if app.updating {
                    ui.set_update_progress(percent);
                }
            });
        })
        .and_then(|()| update::install(&downloaded, &exe, pid));
        on_ui(&weak, move |ui, app| match result {
            Ok(()) => {
                log::line(&format!("updated to v{}, restarting", offer.version));
                ui.set_update_progress(100);
                ui.set_update_state(2);
                let _ = slint::quit_event_loop();
            }
            Err(e) => {
                log::line(&format!("update failed: {e}"));
                app.updating = false;
                ui.set_update_state(0);
                ui.set_update_progress(0);
                app.say_error("update-failed", "");
                app.notice_action = Some(NoticeAction::OpenUpdatePage);
                show_notice(ui, app);
            }
        });
    });
}

/// Windows starts a process (`tasklist`) for each look; Linux reads `/proc`.
const WATCH: std::time::Duration =
    std::time::Duration::from_secs(if cfg!(windows) { 10 } else { 3 });
/// Less than this in Deadlock and no match was played to its end.
const GAME_LENGTH: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// Track whether Deadlock is open: the banner says why changes are refused,
/// and the home check runs again once the game closes.
fn watch_game(ui: &AppWindow) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let mut was = false;
        let mut started = std::time::Instant::now();
        let mut looked = started;
        loop {
            let now = game::running();
            if now != was {
                was = now;
                log::line(if now {
                    "Deadlock started"
                } else {
                    "Deadlock closed"
                });
                // Under a minute is a crash or a quit at the menu: worth a hint.
                let played = started.elapsed();
                let quick = !now && played < std::time::Duration::from_secs(60);
                if now {
                    started = std::time::Instant::now();
                }
                on_ui(&weak, move |ui, app| {
                    ui.set_game_running(now);
                    if now {
                        drop_alone(app);
                        ui.set_culprit_seen(true);
                        app.games_new = 0;
                    } else if played > GAME_LENGTH {
                        collect_games(ui, Look::Played);
                    }
                    if !now {
                        let modded = app.lib.mods.iter().any(|m| m.enabled);
                        // A search already deals with it.
                        app.quick_exit =
                            app.search.is_none() && suspect_mods(quick, app.vanilla_run, modded);
                        ui.set_culprit_seconds(if quick { played.as_secs() as i32 } else { 0 });
                        retry_pending_orphans(app);
                        if app.vanilla_run {
                            put_mods_back(app);
                            show_notice(ui, app);
                        }
                        run_check(ui, app, false);
                    }
                });
            }
            // Steam only keeps a few matches: copy them while the player looks.
            if now && looked.elapsed() > std::time::Duration::from_secs(60) {
                looked = std::time::Instant::now();
                on_ui(&weak, |ui, _| collect_games(ui, Look::Quiet));
            }
            std::thread::sleep(WATCH);
        }
    });
}

/// A quick exit points at the mods only when the run actually had some.
fn suspect_mods(quick: bool, vanilla_run: bool, modded: bool) -> bool {
    quick && !vanilla_run && modded
}

/// Un-minimise and raise the window. Wayland may only flash it in the
/// taskbar: compositors decide who gets focus.
fn bring_forward(ui: &AppWindow) {
    use slint::winit_030::{WinitWindowAccessor, winit::window::UserAttentionType};
    let window = ui.window();
    window.set_minimized(false);
    let _ = window.show();
    window.with_winit_window(|w| {
        w.focus_window();
        if !w.has_focus() {
            w.request_user_attention(Some(UserAttentionType::Informational));
        }
    });
}

fn resolve_game(settings: &config::Settings) -> (Option<game::GamePaths>, Option<Notice>) {
    if let Some(dir) = std::env::var_os("CURSED_GAME_DIR") {
        let path = PathBuf::from(dir);
        return match game::validate(&path) {
            Some(found) => (Some(found), None),
            None => (
                None,
                Some(Notice::error("not-found-at", path.display().to_string())),
            ),
        };
    }
    if let Some(found) = settings.game() {
        return (Some(found), None);
    }
    match game::discover() {
        Some(found) => (Some(found), None),
        None => (None, Some(Notice::info("no-game", ""))),
    }
}

/// Download one community config and keep what it changes. Off the UI thread.
fn fetch_community(
    id: &str,
    game: &game::GamePaths,
    cache: &Path,
) -> Result<cfg::Community, String> {
    let (_, _, prefix, _) = cfg::COMMUNITY
        .iter()
        .find(|(known, ..)| *known == id)
        .ok_or("unknown config")?;
    let profile = gamebanana::profile(cfg::COMMUNITY_MOD)?;
    let file = profile
        .files
        .iter()
        .filter(|f| f.name.starts_with(prefix))
        .max_by_key(|f| f.added)
        .ok_or("this config is no longer published")?;
    std::fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    let archive = cache.join(format!("{}.7z", file.id));
    gamebanana::download(file, &archive, &mut |_, _| true)?;
    let config = archive::read_7z_text(&archive, "gameinfo.gi").map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&archive);
    let own = std::fs::read_to_string(game.gameinfo()).map_err(|e| e.to_string())?;
    let entries = cfg::community_entries(&config?, &own);
    if entries.is_empty() {
        return Err("nothing to change was found in it".into());
    }
    Ok(cfg::Community {
        id: id.into(),
        entries,
    })
}

fn add_local(app: &mut App, found: local::Prepared) -> Result<(), String> {
    let game = app
        .game
        .clone()
        .ok_or("Set the Deadlock folder in Settings first.")?;
    let id = app
        .lib
        .add(
            &found.name,
            found.kind,
            found.hero.as_deref(),
            library::Source::Local,
            found.vpks,
        )
        .map_err(|e| e.to_string())?;
    match app.lib.set_enabled(&id, true, &game) {
        Err(e) => {
            log::line(&format!("could not enable {id}: {e}"));
            app.say_error("enable-failed", e.to_string());
        }
        Ok(off) if !off.is_empty() => app.say_swapped(found.name, &off),
        Ok(_) => app.say_code("imported", found.name),
    }
    Ok(())
}

/// The logo, drawn at its exact on-screen size.
fn draw_brand(ui: &AppWindow) {
    let scale = ui.window().scale_factor();
    let (symbol, wordmark) = assets::logo((34.0 * scale) as u32, (24.0 * scale) as u32);
    ui.set_brand_symbol(symbol);
    ui.set_brand_wordmark(wordmark);
}

/// The installed Deadlock build when it is newer than the last tested one.
fn untested_build(app: &App) -> Option<String> {
    let build = game::steam_state(app.game.as_ref()?)?.build;
    compat::untested(&build, app.settings.tested_build).then_some(build)
}

/// The installed build in Settings, read again: Steam may have updated.
fn show_build(ui: &AppWindow, app: &App) {
    let build = app.game.as_ref().and_then(game::steam_state);
    ui.set_game_build(build.map(|s| s.build).unwrap_or_default().into());
}

/// A check made for Play is never replaced by one made for Home: it would
/// drop the click on Play.
fn starts_check(play_pending: bool, then_play: bool) -> bool {
    then_play || !play_pending
}

/// What a check request does: start it, and whether a Home check is owed a
/// replay after the running Play check lands. A dropped Home check sets the
/// flag; starting a Home check clears it; a Play check keeps it.
fn check_decision(play_pending: bool, then_play: bool, replay: bool) -> (bool, bool) {
    if starts_check(play_pending, then_play) {
        (true, if then_play { replay } else { false })
    } else {
        (false, true)
    }
}

/// Check the mods off the UI thread, then show the result on the home page.
/// With `then_play`, start the game when nothing blocks it.
fn run_check(ui: &AppWindow, app: &mut App, then_play: bool) {
    if copy_waiting(ui, app) {
        app.play_after_copy |= then_play;
        return;
    }
    let (start, replay) = check_decision(app.play_pending, then_play, app.check_replay);
    app.check_replay = replay;
    if !start {
        return;
    }
    app.check_run += 1;
    let run = app.check_run;
    let Some(game) = app.game.clone() else {
        ui.set_home_state(3);
        ui.set_home_problems(ModelRc::default());
        return;
    };
    app.play_pending = then_play;
    ui.set_home_state(0);
    let lib = app.lib.clone();
    let state = app.settings.cfg.clone();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let found = health::check(&game, &lib, &state);
        on_ui(&weak, move |ui, app| {
            if app.check_run != run {
                return;
            }
            app.play_pending = false;
            // A mod was switched on meanwhile: checked again once it is copied.
            if copy_waiting(ui, app) {
                app.play_after_copy |= then_play;
                return;
            }
            show_build(ui, app);
            let mut found = found;
            if app.quick_exit {
                found.push(health::Problem {
                    code: health::Code::QuickExit,
                    subject: String::new(),
                    other: String::new(),
                    id: String::new(),
                });
            }
            let untested = untested_build(app).is_some();
            if untested {
                found.push(health::Problem {
                    code: health::Code::GameUntested,
                    subject: String::new(),
                    other: String::new(),
                    id: String::new(),
                });
            }
            let blocked = found.iter().any(|p| p.code.blocking());
            ui.set_home_state(if blocked { 2 } else { 1 });
            ui.set_home_mods_off(
                found
                    .iter()
                    .any(|p| p.code == health::Code::GameinfoUnknown),
            );
            app.problems = found;
            show_home_problems(ui, app);
            if then_play && blocked && app.search.is_some() {
                stop_search(ui, app);
                app.say_error("culprit-repair", "");
                return show_notice(ui, app);
            }
            if then_play && blocked && app.lib.only.is_some() {
                put_mods_back(app);
                app.say_error("alone-repair", "");
                show_notice(ui, app);
                return run_check(ui, app, false);
            }
            if then_play && !blocked {
                launch_game(ui, app);
            }
            if then_play && app.check_replay {
                app.check_replay = false;
                run_check(ui, app, false);
            }
        });
    });
}

/// The window stays open while mods are copied to the game's drive.
fn close_window(ui: &AppWindow, app: &mut App) -> slint::CloseRequestResponse {
    drop_search(app);
    ui.set_culprit_open(false);
    put_mods_back(app);
    let copying = copy_waiting(ui, app);
    if close_now(&mut app.quit_after_copy, copying) {
        return slint::CloseRequestResponse::HideWindow;
    }
    app.play_after_copy = false;
    app.say_code("closing-after-copy", "");
    show_notice(ui, app);
    slint::CloseRequestResponse::KeepWindowShown
}

/// Closed at once, except the first time during a copy. Closed again, the
/// next launch does the rest of the copy.
fn close_now(asked: &mut bool, copying: bool) -> bool {
    let now = !copying || *asked;
    *asked = !now;
    now
}

/// Copy the files the library waits for on their own thread, then place them.
/// Returns whether something is (still) being copied: no check, no Play then.
fn copy_waiting(ui: &AppWindow, app: &App) -> bool {
    let Some(game) = app.game.clone() else {
        return false;
    };
    if app.lib.waiting().is_empty() {
        return false;
    }
    ui.set_home_state(4);
    if app.copying.replace(true) {
        return true;
    }
    let files = app.lib.waiting().to_vec();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let copied = library::copy_ahead(&files);
        on_ui(&weak, move |ui, app| {
            app.copying.set(false);
            // Empty: switched off again, or "No mods" was started.
            if !app.lib.waiting().is_empty()
                && let Some(game) = app.game.clone()
                && let Err(e) = copied.and_then(|()| app.lib.sync(&game))
            {
                app.lib.stop_waiting();
                app.play_after_copy = false;
                app.say_error("addons-failed", e.to_string());
                show_notice(ui, app);
            }
            // More was switched on meanwhile: `refresh_library` goes on with it.
            if app.lib.waiting().is_empty() {
                library::sweep_ahead(&game.addons());
            }
            refresh_library(ui, app);
            if app.quit_after_copy && !app.copying.get() {
                let _ = slint::quit_event_loop();
                return;
            }
            let play = std::mem::take(&mut app.play_after_copy);
            run_check(ui, app, play);
        });
    });
    true
}

/// The home page's checks, most urgent first: what Repair fixes, then what is
/// worth a look, then what is only for information. Updates join them.
fn show_home_problems(ui: &AppWindow, app: &App) {
    let rows = home_rows(
        &app.problems,
        ui.get_updates_auto(),
        ui.get_updates_choose(),
    );
    ui.set_home_problems(ModelRc::new(VecModel::from(rows)));
}

fn home_rows(problems: &[health::Problem], auto: i32, choose: i32) -> Vec<ProblemRow> {
    let row = |code: &str, subject: String, other: &str, level: i32| ProblemRow {
        code: code.into(),
        subject: subject.into(),
        other: other.into(),
        blocking: level == 0,
        level,
        count: 0,
    };
    let mut rows: Vec<ProblemRow> = problems
        .iter()
        .map(|p| row(p.code.id(), p.subject.clone(), &p.other, p.code.level()))
        .collect();
    if choose > 0 {
        rows.push(row("updates-choose", choose.to_string(), "", 1));
    }
    if auto > 0 {
        rows.push(row("updates-auto", auto.to_string(), "", 2));
    }
    // Stable: the untested game leads its group, the rest keep the check's order.
    rows.sort_by_key(|r| (r.level, r.code != "game-untested"));
    for i in 0..rows.len() {
        rows[i].count = rows.iter().filter(|r| r.level == rows[i].level).count() as i32;
    }
    rows
}

/// Open a link or a file with the system's default program.
fn open_url(url: &str) -> std::io::Result<()> {
    if !url_allowed(url) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "refused link",
        ));
    }
    open_target(url)
}

/// Only web pages and Steam links go through `open_url`.
fn url_allowed(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("steam://"))
        && !url.chars().any(char::is_control)
}

/// `open_path`, saying so when it fails.
fn open_reporting(ui: &AppWindow, app: &mut App, path: &std::path::Path) {
    if let Err(e) = open_path(path) {
        log::line(&format!("could not open {}: {e}", path.display()));
        app.say_error("open-failed", path.display().to_string());
        show_notice(ui, app);
    }
}

/// Open a path we built ourselves (the log file, our folders).
fn open_path(path: &std::path::Path) -> std::io::Result<()> {
    if cfg!(windows) {
        local::helper("explorer.exe").arg(path).spawn()?;
        Ok(())
    } else {
        open_target(&path.to_string_lossy())
    }
}

fn open_target(url: &str) -> std::io::Result<()> {
    if cfg!(windows) {
        // No shell in between: a `&` in a path or URL cannot split the command.
        local::helper("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()?;
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    Ok(())
}

/// Ask Steam to start Deadlock.
/// Put back the paks "Play without mods" took out, and what a game update may
/// have dropped: the mount and the FPS convars. Returns whether all went well.
fn make_ready(ui: &AppWindow, app: &mut App) -> bool {
    let Some(game) = app.game.clone() else {
        return false;
    };
    // One game check for both writes (each one starts `tasklist` on Windows).
    let placed = game::ensure_closed().and_then(|()| {
        if app.pending_orphan_paks {
            cleanup_orphans_checked(&mut app.lib, &game)?;
            app.pending_orphan_paks = false;
            Ok(())
        } else {
            app.lib.sync_checked(&game)
        }
    });
    let failed = match placed {
        Err(e) => Some(("addons-failed", e)),
        Ok(()) if app.settings.cfg == cfg::CfgState::default() => None,
        Ok(()) => cfg::write_checked(&game, &app.settings.cfg)
            .err()
            .map(|e| ("fps-failed", e)),
    };
    let Some((code, e)) = failed else {
        return true;
    };
    app.say_error(code, e.to_string());
    show_notice(ui, app);
    false
}

/// Ask before looking for the mod that breaks the game.
fn open_search(ui: &AppWindow, app: &mut App) {
    let Some(game) = &app.game else { return };
    if app.problems.iter().any(|p| p.code.blocking()) {
        app.say_error("culprit-repair", "");
        ui.set_page(0);
        return show_notice(ui, app);
    }
    app.search = culprit::Search::new(health::suspects(game, &app.lib));
    if app.search.is_none() {
        return;
    }
    app.clear_notice();
    show_notice(ui, app);
    ui.set_culprit_stage(0);
    show_search(ui, app);
    ui.set_culprit_open(true);
}

fn show_search(ui: &AppWindow, app: &App) {
    let Some(search) = &app.search else { return };
    let name = |id: &str| {
        let found = app.lib.mods.iter().find(|m| m.id == id);
        found.map(|m| m.name.clone()).unwrap_or_default()
    };
    let (this, most) = search.step();
    ui.set_culprit_try(this as i32);
    ui.set_culprit_tries(most as i32);
    ui.set_culprit_count(search.suspects().len() as i32);
    ui.set_culprit_accused(search.accused().map(name).unwrap_or_default().into());
    const SHOWN: usize = 6;
    let mut names: Vec<String> = search.suspects().iter().map(|id| name(id)).collect();
    if names.len() > SHOWN {
        names.truncate(SHOWN);
        names.push("…".into());
    }
    ui.set_culprit_suspects(names.join(", ").into());
}

/// Whether the mods that are on are no longer the ones the search began with.
fn search_changed(app: &App) -> bool {
    let on: BTreeSet<&String> = app
        .lib
        .mods
        .iter()
        .filter(|m| m.enabled)
        .map(|m| &m.id)
        .collect();
    app.search
        .as_ref()
        .is_some_and(|s| !s.all().iter().eq(on.iter().copied()))
}

/// Load this try's mods and start the game.
fn try_mods(ui: &AppWindow, app: &mut App) {
    if search_changed(app) {
        stop_search(ui, app);
        app.say_error("culprit-changed", "");
        return show_notice(ui, app);
    }
    let Some(search) = &app.search else { return };
    app.lib.only = Some(search.on());
    log::line(&format!("faulty mod search: try {:?}", app.lib.only));
    app.clear_notice();
    show_notice(ui, app);
    ui.set_culprit_seen(false);
    ui.set_culprit_seconds(0);
    show_search(ui, app);
    ui.set_culprit_stage(1);
    if make_ready(ui, app) {
        app.vanilla_run = false;
        app.quick_exit = false;
        run_check(ui, app, true);
    }
}

fn answer_search(ui: &AppWindow, app: &mut App, back: bool) {
    // The next try moves files: with the game open it would count for nothing.
    if game::ensure_closed().is_err() {
        app.say_error("game-running", "");
        return show_notice(ui, app);
    }
    let Some(search) = &mut app.search else {
        return;
    };
    match search.answer(back) {
        None => try_mods(ui, app),
        Some(end) => {
            log::line(&format!("faulty mod search: {end:?}"));
            let found = matches!(end, culprit::Outcome::Found(_));
            ui.set_culprit_stage(if found { 2 } else { 3 });
        }
    }
}

/// Back to all the mods, and nothing on its way starts the game any more. The
/// files are put back by `put_mods_back`, now or once Deadlock is closed.
fn drop_search(app: &mut App) {
    if app.search.take().is_none() || app.lib.only.take().is_none() {
        return;
    }
    app.vanilla_run = true;
    app.play_after_copy = false;
    app.play_pending = false;
    app.check_run += 1;
}

fn stop_search(ui: &AppWindow, app: &mut App) {
    ui.set_culprit_open(false);
    if app.lib.only.is_none() {
        // Cancelled before the first try.
        app.search = None;
        return;
    }
    drop_search(app);
    app.clear_notice();
    put_mods_back(app);
    if app.notice.is_none() {
        if app.vanilla_run {
            app.say_code("culprit-later", "");
        } else {
            app.say_code("culprit-stopped", "");
        }
    }
    refresh_library(ui, app);
    show_notice(ui, app);
    run_check(ui, app, false);
}

/// Close the search; with `off`, switch the accused mod off for good.
fn finish_search(ui: &AppWindow, app: &mut App, off: bool) {
    let accused = app.search.as_ref().and_then(|s| s.accused());
    let mut name = None;
    if off
        && let Some(id) = accused.map(str::to_string)
        && let Some(game) = app.game.clone()
    {
        let only = app.lib.only.take();
        if let Err(e) = app.lib.set_enabled(&id, false, &game) {
            app.lib.only = only;
            let e = e.to_string();
            app.say_error(failure_code(&e), e);
            return show_notice(ui, app);
        }
        app.lib.only = only;
        let found = app.lib.mods.iter().find(|m| m.id == id);
        name = found.map(|m| m.name.clone());
    }
    stop_search(ui, app);
    if let Some(name) = name
        && !app.vanilla_run
    {
        app.say_code("culprit-off", name);
        show_notice(ui, app);
    }
}

/// Start the game with this one mod, on or off. The others come back like
/// after "No mods": once the game closes.
fn try_alone(ui: &AppWindow, app: &mut App, id: &str) {
    if app.game.is_none() {
        app.say_error("no-game", "");
        return show_notice(ui, app);
    }
    if app.play_pending || app.copying.get() {
        return;
    }
    app.lib.only = Some(BTreeSet::from([id.to_string()]));
    app.vanilla_run = true;
    app.quick_exit = false;
    app.clear_notice();
    if make_ready(ui, app) {
        run_check(ui, app, true);
    } else {
        drop_alone(app);
    }
}

/// The next `sync` places every mod that is on again. The search keeps its own.
fn drop_alone(app: &mut App) {
    if app.search.is_none() {
        app.lib.only = None;
    }
}

fn launch_game(ui: &AppWindow, app: &mut App) {
    const URL: &str = "steam://rungameid/1422450";
    // No xdg-open on some minimal setups: Steam takes the URL itself.
    let started = open_url(URL).or_else(|e| {
        if cfg!(windows) {
            Err(e)
        } else {
            std::process::Command::new("steam")
                .arg(URL)
                .spawn()
                .map(drop)
        }
    });
    match started {
        Ok(_) if app.search.is_none() && app.lib.only.is_some() => {
            app.say_code("alone-starting", "");
        }
        Ok(_) => app.say_code("steam-starting", ""),
        Err(e) => app.say_error("steam-failed", e.to_string()),
    }
    show_notice(ui, app);
}

fn wire(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    wire_home(ui, state);
    wire_library(ui, state);
    wire_cfg(ui, state);
    wire_settings(ui, state);
    wire_shell(ui, state);
    wire_share(ui, state);
    wire_games(ui, state);
    wire_onboarding(ui, state);
}

fn wire_home(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_home_refresh({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let mut app = state.borrow_mut();
                retry_pending_orphans(&mut app);
                run_check(&ui, &mut app, false);
            }
        }
    });

    ui.on_home_shown({
        let state = state.clone();
        let weak = ui.as_weak();
        move |shown| {
            if let Some(ui) = weak.upgrade() {
                home_shown(&ui, &mut state.borrow_mut(), shown);
            }
        }
    });

    ui.on_open_news(|url| {
        // Only what Steam sent: the cache file is not trusted to name a file.
        if news::allowed(&url) {
            let _ = open_url(&url);
        }
    });

    ui.on_play({
        let state = state.clone();
        let weak = ui.as_weak();
        move |force| {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            // Steam may have updated since launch: read the build again.
            if app.lib.mods.iter().any(|m| m.enabled)
                && let Some(build) = untested_build(&app)
                && app.settings.warned_build.as_ref() != Some(&build)
            {
                app.play_forced = force;
                ui.set_untested_open(true);
                return;
            }
            if force {
                launch_game(&ui, &mut app);
            } else {
                app.quick_exit = false;
                drop_alone(&mut app);
                make_ready(&ui, &mut app);
                run_check(&ui, &mut app, true);
            }
        }
    });

    // The panel's two buttons: remember the build, then take the usual path.
    ui.on_untested_answer({
        let state = state.clone();
        let weak = ui.as_weak();
        move |vanilla| {
            let Some(ui) = weak.upgrade() else { return };
            let forced = {
                let mut app = state.borrow_mut();
                app.settings.warned_build = untested_build(&app);
                if let Err(e) = app.settings.save(&app.data) {
                    app.say_error("save-failed", e.to_string());
                }
                app.play_forced
            };
            if vanilla {
                ui.invoke_play_vanilla();
            } else {
                ui.invoke_play(forced);
            }
        }
    });

    ui.on_mods_fit({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            originals::accept(&app.lib);
            run_check(&weak.unwrap(), &mut app, false);
        }
    });

    ui.on_culprit_find({
        let state = state.clone();
        let weak = ui.as_weak();
        move || open_search(&weak.unwrap(), &mut state.borrow_mut())
    });
    ui.on_culprit_try_now({
        let state = state.clone();
        let weak = ui.as_weak();
        move || try_mods(&weak.unwrap(), &mut state.borrow_mut())
    });
    ui.on_culprit_answer({
        let state = state.clone();
        let weak = ui.as_weak();
        move |back| answer_search(&weak.unwrap(), &mut state.borrow_mut(), back)
    });
    ui.on_culprit_stop({
        let state = state.clone();
        let weak = ui.as_weak();
        move || stop_search(&weak.unwrap(), &mut state.borrow_mut())
    });
    ui.on_culprit_finish({
        let state = state.clone();
        let weak = ui.as_weak();
        move |off| finish_search(&weak.unwrap(), &mut state.borrow_mut(), off)
    });
    ui.on_play_vanilla({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            let Some(game) = app.game.clone() else { return };
            match app.lib.unplace(&game) {
                Ok(()) => {
                    app.vanilla_run = true;
                    launch_game(&ui, &mut app);
                }
                Err(e) => {
                    app.say_error("unplace-failed", e.to_string());
                    show_notice(&ui, &app);
                }
            }
        }
    });

    ui.on_repair({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            let app = &mut *app;
            let Some(game) = app.game.clone() else { return };
            match health::repair(&game, &mut app.lib, &app.settings.cfg, &app.problems) {
                Ok(()) => {
                    let mut cleaned = true;
                    if app.pending_orphan_paks {
                        match cleanup_orphans_checked(&mut app.lib, &game) {
                            Ok(()) => app.pending_orphan_paks = false,
                            Err(e) => {
                                cleaned = false;
                                app.say_error("addons-failed", e.to_string());
                            }
                        }
                    }
                    if cleaned {
                        app.say_code("repaired", "");
                    }
                }
                Err(e) => app.say_error("repair-failed", e.to_string()),
            }
            refresh_all(&ui, app);
            run_check(&ui, app, false);
        }
    });
}

fn wire_library(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_open_mod({
        let state = state.clone();
        let weak = ui.as_weak();
        // An installed mod's id, or a GameBanana mod number.
        move |id| {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            let installed = app.lib.mods.iter().find(|m| m.id == id.as_str()).cloned();
            match installed {
                Some(m) => match m.source {
                    library::Source::GameBanana { mod_id, .. } => {
                        store::open(&ui, &mut app, mod_id)
                    }
                    library::Source::Local => open_local(&ui, &app, &m),
                },
                None => {
                    if let Ok(id) = id.parse() {
                        store::open(&ui, &mut app, id);
                    }
                }
            }
        }
    });

    ui.on_check_updates({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            store::check_updates_now(&ui, &mut app);
        }
    });

    ui.on_check_mod_update({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            store::check_one(&ui, &mut app, &id);
        }
    });

    ui.on_update_mod({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            // One file on the page: update right away. Several: open the mod
            // page so the player picks which new file to take.
            if let Some(library::Source::GameBanana { mod_id, .. }) = app
                .lib
                .mods
                .iter()
                .find(|m| m.id == id.as_str())
                .map(|m| m.source.clone())
            {
                if matches!(
                    app.store.updates.get(&mod_id),
                    Some((_, store::UpdateNeed::Auto(_)))
                ) {
                    store::update_one(&ui, &mut app, mod_id);
                } else {
                    store::open(&ui, &mut app, mod_id);
                }
            }
        }
    });

    ui.on_browse_file({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            {
                let mut app = state.borrow_mut();
                if app.game.is_none() {
                    app.say_error("no-game", "");
                    return show_library(&weak, &app);
                }
            }
            let weak = weak.clone();
            std::thread::spawn(move || {
                let picked = local::pick_file();
                on_ui(&weak, move |ui, app| match picked {
                    Ok(Some(path)) => import_local(ui, app, path),
                    Ok(None) => {}
                    Err(local::NoDialog) => {
                        app.say_error("no-dialog", "");
                        show_notice(ui, app);
                    }
                });
            });
        }
    });

    ui.on_toggle({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            drop_alone(&mut app);
            let id = id.to_string();
            let Some(game) = app.game.clone() else {
                app.say_error("no-game", "");
                return show_library(&weak, &app);
            };
            let (enabled, name) = app
                .lib
                .mods
                .iter()
                .find(|m| m.id == id)
                .map(|m| (m.enabled, m.name.clone()))
                .unwrap_or_default();
            match app.lib.set_enabled(&id, !enabled, &game) {
                Err(e) => app.say_error("failed", e.to_string()),
                Ok(off) if !off.is_empty() => app.say_swapped(name, &off),
                Ok(_) => {}
            }
            show_library(&weak, &app);
        }
    });

    ui.on_try_alone({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| try_alone(&weak.unwrap(), &mut state.borrow_mut(), &id)
    });

    ui.on_put_first({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let Some(game) = app.game.clone() else {
                app.say_error("no-game", "");
                return show_library(&weak, &app);
            };
            if let Err(e) = app.lib.put_first(&id, &game) {
                app.say_error("failed", e.to_string());
            }
            show_library(&weak, &app);
        }
    });

    ui.on_remove({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let id = id.to_string();
            let Some(game) = app.game.clone() else {
                app.say_error("no-game", "");
                return show_library(&weak, &app);
            };
            let name = app
                .lib
                .mods
                .iter()
                .find(|m| m.id == id)
                .map(|m| m.name.clone())
                .unwrap_or_default();
            let gb = app
                .lib
                .mods
                .iter()
                .find(|m| m.id == id)
                .and_then(|m| match m.source {
                    library::Source::GameBanana { mod_id, .. } => Some(mod_id),
                    library::Source::Local => None,
                });
            match app.lib.remove(&id, &game) {
                Ok(key) => {
                    if let (Some(mod_id), Some(ui)) = (gb, weak.upgrade()) {
                        store::forget(&ui, &mut app, mod_id);
                    }
                    app.say_restore("removed", name, key)
                }
                Err(e) => app.say_error("failed", e.to_string()),
            }
            show_library(&weak, &app);
        }
    });

    ui.on_restore({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            restore_mod(&ui, &mut app, &id);
        }
    });

    ui.on_restore_library({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            restore_last_library(&ui, &mut app);
        }
    });

    ui.on_start_empty_library({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            start_empty_library(&ui, &mut app);
        }
    });

    ui.on_open_picks({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let ui = weak.unwrap();
            state.borrow_mut().picks_folder.clear();
            ui.set_picks_open(true);
            show_picks(&ui, &state.borrow());
        }
    });
    ui.on_pick_folder({
        let state = state.clone();
        let weak = ui.as_weak();
        move |row| {
            let mut app = state.borrow_mut();
            let path = files_in_common(&app)
                .into_iter()
                .nth(row as usize)
                .map_or(String::new(), |r| r.path);
            app.picks_folder = if app.picks_folder == path {
                String::new()
            } else {
                path
            };
            show_picks(&weak.unwrap(), &app);
        }
    });
    ui.on_pick_file({
        let state = state.clone();
        let weak = ui.as_weak();
        move |row, m| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let row = files_in_common(&app).into_iter().nth(row as usize);
            if let (Some(row), Some(game)) = (row, app.game.clone())
                && let Some(id) = row.mods.get(m as usize)
                && let Err(e) = app.lib.choose(&row.files, id, &game)
            {
                app.say_error("failed", e.to_string());
            }
            let ui = weak.unwrap();
            show_library(&weak, &app);
            run_check(&ui, &mut app, false);
        }
    });
    ui.on_open_space({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let ui = weak.unwrap();
            ui.set_space_open(true);
            show_space(&ui, &state.borrow());
        }
    });
    ui.on_empty_trash({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            // Its "Undo" would restore what is deleted here.
            app.clear_notice();
            if let Err(e) = app.lib.empty_trash() {
                app.say_error("failed", e.to_string());
            }
            show_library(&weak, &app);
        }
    });
    ui.on_open_trash({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_trash_open(true);
            }
        }
    });

    ui.on_rename_mod({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id, name| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            // An empty name changes nothing.
            if !name.trim().is_empty()
                && let Err(e) = app.lib.set_name(&id, &name)
            {
                app.say_error("failed", e.to_string());
            }
            show_library(&weak, &app);
        }
    });

    ui.on_set_kind({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id, kind| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let Some(kind) = kind_from_id(&kind) else {
                app.say_error("unknown-kind", "");
                return show_library(&weak, &app);
            };
            if let Err(e) = app.lib.set_kind(&id, kind) {
                app.say_error("failed", e.to_string());
            }
            show_library(&weak, &app);
        }
    });

    // My mods: pick a hero ("", "misc" or one), a type or a state.
    ui.on_lib_filter({
        let state = state.clone();
        let weak = ui.as_weak();
        move |what, value| {
            let mut app = state.borrow_mut();
            let view = &mut app.lib_view;
            match what.as_str() {
                "hero" => view.hero = value.into(),
                "kind" => view.kind = value.into(),
                _ => view.status = value.into(),
            }
            show_library(&weak, &app);
        }
    });

    ui.on_library_search({
        let state = state.clone();
        let weak = ui.as_weak();
        move |query| {
            let mut app = state.borrow_mut();
            app.lib_view.query = query.to_string();
            show_library(&weak, &app);
        }
    });
}

fn wire_cfg(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_cfg_select({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            if let Some(ui) = weak.upgrade() {
                focus_stop(&ui, &state.borrow(), &id);
            }
        }
    });

    ui.on_cfg_apply_focus({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            apply_stop(&ui, &mut state.borrow_mut());
        }
    });

    ui.on_apply_cfg({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let Some(ui) = weak.upgrade() else { return };
            let custom: Vec<String> = ui
                .get_custom_text()
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect();
            let cfg_state = cfg::CfgState {
                preset: app.settings.cfg.preset.clone(),
                custom: custom.clone(),
                community: app.settings.cfg.community.clone(),
            };
            match &app.game {
                Some(game) => match cfg::write(game, &cfg_state) {
                    Ok(_) => {
                        app.settings.cfg = cfg_state;
                        app.say_code("fps-written", "");
                        save_settings(&mut app);
                    }
                    Err(e) => say_fps_error(&mut app, e),
                },
                None => app.say_error("no-game", ""),
            }
            ui.set_custom_text(custom.join("\n").into());
            refresh_cfg(&ui, &app);
            show_notice(&ui, &app);
        }
    });
}

fn wire_settings(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_apply_game_path({
        let state = state.clone();
        let weak = ui.as_weak();
        move |path| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let input = path.trim().to_string();
            let selected = if input.is_empty() {
                game::discover()
            } else {
                game::validate(Path::new(&input))
            };
            match selected {
                Some(found) => switch_game(&mut app, found),
                None if input.is_empty() => app.say_error("not-found-steam", ""),
                None => app.say_error("not-found-at", input),
            }
            save_settings(&mut app);
            show_settings(&weak, &app);
        }
    });

    ui.on_browse_game({
        let weak = ui.as_weak();
        move || {
            // The folder dialog blocks: keep the window alive while it is open.
            let weak = weak.clone();
            std::thread::spawn(move || {
                let picked = local::pick_folder(&game::steam_hint());
                on_ui(&weak, move |ui, app| match picked {
                    Ok(Some(path)) => {
                        let found = game::validate(Path::new(&path));
                        if app.first_run {
                            match found {
                                Some(found) => onboarding_game(ui, app, found),
                                None => onboarding_status(ui, "not-found-at", path),
                            }
                        } else {
                            app.clear_notice();
                            match found {
                                Some(found) => switch_game(app, found),
                                None => app.say_error("not-found-at", path),
                            }
                            save_settings(app);
                            show_settings(&ui.as_weak(), app);
                        }
                    }
                    Ok(None) => {}
                    // The notice bar is hidden under the onboarding veil.
                    Err(local::NoDialog) if app.first_run => onboarding_status(ui, "no-dialog", ""),
                    Err(local::NoDialog) => {
                        app.say_error("no-dialog", "");
                        show_notice(ui, app);
                    }
                });
            });
        }
    });
    ui.on_open_mods_folder({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            let Some(game) = app.game.clone() else { return };
            let dir = game.addons();
            // Absent until the first mod: an empty folder beats an error.
            let _ = std::fs::create_dir_all(&dir);
            open_reporting(&weak.unwrap(), &mut app, &dir);
        }
    });
    ui.on_open_data_folder({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            let dir = app.data.clone();
            open_reporting(&weak.unwrap(), &mut app, &dir);
        }
    });
    ui.on_open_log({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            let file = log::path(&app.cache);
            open_reporting(&weak.unwrap(), &mut app, &file);
        }
    });
    ui.on_settings_shown({
        let weak = ui.as_weak();
        move || show_steam_line(&weak.unwrap())
    });
    ui.on_steam_properties({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            if let Err(e) = open_url("steam://gameproperties/1422450") {
                let mut app = state.borrow_mut();
                app.say_error("steam-failed", e.to_string());
                show_notice(&weak.unwrap(), &app);
            }
        }
    });
    ui.on_detect_game({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            app.clear_notice();
            match game::discover() {
                Some(found) => switch_game(&mut app, found),
                None => app.say_error("not-found-steam", ""),
            }
            save_settings(&mut app);
            show_settings(&weak, &app);
        }
    });

    ui.on_set_show_sensitive({
        let state = state.clone();
        let weak = ui.as_weak();
        move |on| {
            let mut app = state.borrow_mut();
            app.settings.show_sensitive = on;
            save_settings(&mut app);
            if let Some(ui) = weak.upgrade() {
                ui.set_show_sensitive(on);
                // Home drops its pictures when left and loads them again when shown.
                store::refresh_veils(&ui, &app);
            }
        }
    });

    ui.on_set_reduce_motion({
        let state = state.clone();
        let weak = ui.as_weak();
        move |on| {
            let mut app = state.borrow_mut();
            app.settings.reduce_motion = on;
            save_settings(&mut app);
            if let Some(ui) = weak.upgrade() {
                ui.global::<Motion>().set_reduce(on);
            }
        }
    });

    ui.on_set_language({
        let state = state.clone();
        let weak = ui.as_weak();
        move |lang| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let lang = lang.to_string();
            app.settings.language = if lang == "system" {
                None
            } else {
                Some(lang.clone())
            };
            let selected = current_language(&app.settings);
            let _ = slint::select_bundled_translation(&selected);
            if let Some(ui) = weak.upgrade() {
                check_whats_new(&ui, false, selected.starts_with("fr"));
                refresh_profiles(&ui, &app);
            }
            save_settings(&mut app);
            show_settings(&weak, &app);
        }
    });
}

fn wire_shell(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_notice_act({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut app = state.borrow_mut();
            match app.notice_action.take() {
                Some(NoticeAction::Restore(id)) => restore_mod(&ui, &mut app, &id),
                Some(NoticeAction::SyncGames) => {
                    app.clear_notice();
                    show_notice(&ui, &app);
                    drop(app);
                    ui.invoke_go_page(6);
                    collect_games(&ui, Look::Asked);
                }
                Some(NoticeAction::OpenUpdatePage) => {
                    let url = app
                        .update_offer
                        .as_ref()
                        .map(|offer| offer.page_url.clone())
                        .unwrap_or_default();
                    let opened = !url.is_empty() && open_url(&url).is_ok();
                    if opened {
                        app.clear_notice();
                        show_notice(&ui, &app);
                    }
                }
                None => {}
            }
        }
    });

    ui.on_set_sidebar({
        let state = state.clone();
        move |open| {
            let mut app = state.borrow_mut();
            app.settings.sidebar_folded = !open;
            save_settings(&mut app);
        }
    });

    ui.on_switch_profile({
        let state = state.clone();
        let weak = ui.as_weak();
        move |index| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let Some(game) = app.game.clone() else {
                app.say_error("no-game", "");
                return show_library(&weak, &app);
            };
            let index = index.max(0) as usize;
            let name = app
                .lib
                .profiles()
                .get(index)
                .map(|p| profile_label(&app, &p.name).to_string())
                .unwrap_or_default();
            if let Err(e) = app.lib.switch_profile(index, &game) {
                app.say_error("failed", e.to_string());
            } else {
                app.say_code("profile-on", name);
            }
            show_library(&weak, &app);
        }
    });

    ui.on_new_profile({
        let state = state.clone();
        let weak = ui.as_weak();
        move |name| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let Some(game) = app.game.clone() else {
                app.say_error("no-game", "");
                return show_library(&weak, &app);
            };
            if let Err(e) = crate::game::ensure_closed() {
                app.say_error("failed", e.to_string());
                return show_library(&weak, &app);
            }
            match app.lib.create_profile(&name) {
                Ok(index) => {
                    let created = app.lib.profiles()[index].name.clone();
                    match app.lib.switch_profile_checked(index, &game) {
                        Ok(()) => app.say_code("profile-on", created),
                        Err(e) => app.say_error("failed", e.to_string()),
                    }
                }
                Err(e) => app.say_error("failed", e.to_string()),
            }
            show_library(&weak, &app);
        }
    });

    ui.on_rename_profile({
        let state = state.clone();
        let weak = ui.as_weak();
        move |name| {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let index = app.lib.active();
            if let Err(e) = app.lib.rename_profile(index, &name) {
                app.say_error("failed", e.to_string());
            }
            show_library(&weak, &app);
        }
    });

    ui.on_delete_profile({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            app.clear_notice();
            let Some(game) = app.game.clone() else {
                app.say_error("no-game", "");
                return show_library(&weak, &app);
            };
            let index = app.lib.active();
            if let Err(e) = app.lib.delete_profile(index, &game) {
                app.say_error("failed", e.to_string());
            }
            show_library(&weak, &app);
        }
    });
}

fn wire_share(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_share_export({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            {
                let mut app = state.borrow_mut();
                if app.busy {
                    return;
                }
                app.clear_notice();
                ui.set_share_export_done(false);
                share_status(&ui, true, "", "");
                show_notice(&ui, &app);
            }
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let picked = local::save_file("cursed-apple-mods.cursed");
                on_ui(&weak, move |ui, app| match picked {
                    Ok(Some(path)) => export_share(ui, app, PathBuf::from(path)),
                    Ok(None) => {}
                    Err(local::NoDialog) => {
                        app.say_error("no-dialog", "");
                        show_notice(ui, app);
                    }
                });
            });
        }
    });

    ui.on_share_import({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            {
                let mut app = state.borrow_mut();
                if app.busy {
                    return;
                }
                app.clear_notice();
                share_status(&ui, false, "", "");
                show_notice(&ui, &app);
            }
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let picked = local::pick_file_with(&["cursed"]);
                on_ui(&weak, move |ui, app| match picked {
                    Ok(Some(path)) => import_share(ui, app, path),
                    Ok(None) => {}
                    Err(local::NoDialog) => {
                        app.say_error("no-dialog", "");
                        show_notice(ui, app);
                    }
                });
            });
        }
    });

    ui.on_share_cancel({
        let state = state.clone();
        move || {
            let flag = state.borrow().import_cancel.clone();
            if let Some(flag) = flag {
                flag.store(true, Ordering::Relaxed);
            }
        }
    });

    ui.on_share_preview_confirm({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let apply_fps = ui.get_share_preview_fps();
            let preview = state.borrow_mut().share_preview.take();
            ui.set_share_preview_open(false);
            ui.set_share_preview_names(ModelRc::default());
            ui.set_share_preview_has_fps(false);
            ui.set_share_preview_fps(false);
            let Some(preview) = preview else { return };
            let mut app = state.borrow_mut();
            start_import(&ui, &mut app, preview.file, &preview.source, apply_fps);
        }
    });

    ui.on_share_preview_cancel({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            state.borrow_mut().share_preview = None;
            if let Some(ui) = weak.upgrade() {
                ui.set_share_preview_open(false);
                ui.set_share_preview_names(ModelRc::default());
                ui.set_share_preview_has_fps(false);
                ui.set_share_preview_fps(false);
            }
        }
    });
}

fn wire_onboarding(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_onboard_detect({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            let Some(ui) = weak.upgrade() else { return };
            match game::discover() {
                Some(found) => onboarding_game(&ui, &mut app, found),
                None => onboarding_status(&ui, "not-found-steam", ""),
            }
        }
    });

    ui.on_onboard_use_path({
        let state = state.clone();
        let weak = ui.as_weak();
        move |path| {
            let mut app = state.borrow_mut();
            let Some(ui) = weak.upgrade() else { return };
            let input = path.trim().to_string();
            let selected = if input.is_empty() {
                game::discover()
            } else {
                game::validate(Path::new(&input))
            };
            match selected {
                Some(found) => onboarding_game(&ui, &mut app, found),
                None if input.is_empty() => onboarding_status(&ui, "not-found-steam", ""),
                None => onboarding_status(&ui, "not-found-at", input),
            }
        }
    });

    ui.on_onboard_takeover({
        let state = state.clone();
        let weak = ui.as_weak();
        move || takeover_dmm(&weak, &state)
    });

    ui.on_onboard_finish({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            let Some(ui) = weak.upgrade() else { return };
            app.first_run = false;
            app.settings.onboarding_pending = false;
            app.clear_info_notice();
            save_settings(&mut app);
            ui.set_first_run(false);
            refresh_all(&ui, &app);
            run_check(&ui, &mut app, false);
            refresh_onboarding(&ui, &app);
        }
    });
}

fn onboarding_game(ui: &AppWindow, app: &mut App, found: game::GamePaths) {
    switch_game(app, found);
    app.clear_notice();
    save_settings(app);
    refresh_onboarding(ui, app);
    refresh_settings(ui, app);
    // The step itself now says the game was found.
    onboarding_status(ui, "", "");
}

fn takeover_dmm(weak: &slint::Weak<AppWindow>, state: &Rc<RefCell<App>>) {
    let (mods, game) = {
        let app = state.borrow();
        let Some(mods) = app.dmm.clone() else {
            if let Some(ui) = weak.upgrade() {
                onboarding_status(&ui, "no-dmm", "");
            }
            return;
        };
        let Some(game) = app.game.clone() else {
            if let Some(ui) = weak.upgrade() {
                onboarding_status(&ui, "no-game-first", "");
            }
            return;
        };
        if app.busy {
            return;
        }
        (mods, game)
    };

    if let Some(ui) = weak.upgrade() {
        ui.set_onboarding_busy(true);
        onboarding_status(&ui, "dmm-reading", "");
    }
    let weak = weak.clone();
    std::thread::spawn(move || {
        let mut names = std::collections::HashMap::new();
        for id in mods.iter().filter_map(|m| m.key.parse::<u64>().ok()) {
            if let Ok(profile) = gamebanana::profile(id) {
                names.insert(id, (profile.summary.name, profile.summary.category));
            }
        }
        on_ui(&weak, move |ui, app| {
            app.busy = false;
            ui.set_onboarding_busy(false);
            let result = dmm::adopt(&mut app.lib, &game, mods, &|id| names.get(&id).cloned());
            match result {
                Ok(count) if count > 0 => {
                    app.dmm = None;
                    ui.set_onboarding_dmm(0);
                    onboarding_status(ui, "dmm-count", count.to_string());
                    app.say_code("dmm-taken", count.to_string());
                    refresh_library(ui, app);
                }
                Ok(_) => {
                    onboarding_status(ui, "dmm-none-left", "");
                }
                Err(e) => {
                    onboarding_status(ui, "dmm-failed", e.to_string());
                }
            }
            show_notice(ui, app);
        });
    });
}

/// "Config de max" or "max's setup" for /x/max.cursed: the imported setup's profile name.
fn import_profile_name(path: &Path, french: bool) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "config".into());
    if french {
        format!("Config de {stem}")
    } else {
        format!("{stem}'s setup")
    }
}

fn export_share(ui: &AppWindow, app: &mut App, mut path: PathBuf) {
    app.clear_notice();
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cursed"))
    {
        let mut name = path
            .file_name()
            .map(|n| n.to_os_string())
            .unwrap_or_default();
        name.push(".cursed");
        path.set_file_name(name);
    }
    match share::write(&path, &app.lib, &app.settings.cfg) {
        Ok((exported, skipped)) => {
            ui.set_share_export_done(true);
            ui.set_share_exported(exported as i32);
            ui.set_share_skipped(skipped as i32);
            app.say_code("shared", exported.to_string());
        }
        Err(e) => {
            ui.set_share_export_done(false);
            share_status(ui, true, "cursed-failed", e.to_string());
            app.say_error("cursed-failed", e.to_string());
        }
    }
    show_notice(ui, app);
}

/// The imported setup changes FPS settings only when the file carries some
/// and the player confirmed it in the preview panel.
fn import_should_apply_cfg(cfg_state: &cfg::CfgState, confirmed: bool) -> bool {
    confirmed && share::has_fps(cfg_state)
}

fn share_refusal(error: &share::ParseError) -> &'static str {
    use share::ParseError::*;
    match error {
        TooBig => "share-too-big",
        TooManyMods => "share-too-many-mods",
        TooManyFiles => "share-too-many-files",
        Newer => "share-too-new",
        Invalid(_) => "share-invalid",
    }
}

/// A share with no mods and no FPS settings has nothing to import.
fn import_is_empty(file: &share::ShareFile) -> bool {
    file.mods.is_empty() && !share::has_fps(&file.cfg)
}

/// Read a friend's `.cursed` file and show what it contains. Nothing is
/// downloaded until the player confirms in the preview panel.
fn import_share(ui: &AppWindow, app: &mut App, input: String) {
    app.clear_notice();
    if app.busy {
        return;
    }
    if app.game.is_none() {
        app.say_error("no-game", "");
        return show_notice(ui, app);
    }
    app.share_preview = None;
    ui.set_share_preview_open(false);
    let meta = match std::fs::metadata(&input) {
        Ok(meta) => meta,
        Err(e) => {
            share_status(ui, false, "open-failed", format!("{input}: {e}"));
            return;
        }
    };
    if meta.len() > share::MAX_BYTES {
        log::line(&format!("share file refused: larger than 1 MB ({input})"));
        share_status(ui, false, "share-too-big", "");
        app.say_error("share-too-big", "");
        return show_notice(ui, app);
    }
    let mut text = String::new();
    let read = {
        use std::io::Read;
        std::fs::File::open(&input)
            .and_then(|file| file.take(share::MAX_BYTES + 1).read_to_string(&mut text))
    };
    if let Err(e) = read {
        share_status(ui, false, "open-failed", format!("{input}: {e}"));
        return;
    }
    let file = match share::parse(&text) {
        Ok(file) => file,
        Err(e) => {
            log::line(&format!("share file refused: {e}"));
            let code = share_refusal(&e);
            share_status(ui, false, code, "");
            app.say_error(code, "");
            return show_notice(ui, app);
        }
    };
    let names: Vec<slint::SharedString> = file
        .mods
        .iter()
        .map(|m| {
            if m.name.trim().is_empty() {
                format!("Mod {}", m.gb_mod_id).into()
            } else {
                m.name.as_str().into()
            }
        })
        .collect();
    let has_fps = share::has_fps(&file.cfg);
    let plan = share::plan(&file, &app.lib);
    ui.set_share_preview_download(plan.download.len() as i32);
    ui.set_share_preview_installed(plan.already.len() as i32);
    app.share_preview = Some(SharePreview {
        file,
        source: input,
    });
    share_status(ui, false, "", "");
    ui.set_share_preview_names(ModelRc::new(VecModel::from(names)));
    ui.set_share_preview_has_fps(has_fps);
    ui.set_share_preview_fps(false);
    ui.set_share_preview_open(true);
}

fn start_import(
    ui: &AppWindow,
    app: &mut App,
    file: share::ShareFile,
    input: &str,
    apply_fps: bool,
) {
    if app.busy {
        return;
    }
    if app.game.is_none() {
        app.say_error("no-game", "");
        return show_notice(ui, app);
    }
    if import_is_empty(&file) {
        return;
    }
    app.clear_notice();
    let plan = share::plan(&file, &app.lib);
    let cfg_state = file.cfg.clone();
    let cfg_to_apply = import_should_apply_cfg(&cfg_state, apply_fps).then_some(cfg_state);
    let mut jobs: Vec<PendingImport> = plan
        .already
        .into_iter()
        .map(|(id, shared)| PendingImport::Existing(id, shared))
        .collect();
    let to_download = plan.download;
    let total = to_download.len();
    let work_root = app.cache.join("import");
    let cancel = Arc::new(AtomicBool::new(false));
    app.busy = true;
    app.import_cancel = Some(cancel.clone());
    ui.set_share_busy(true);
    ui.set_share_total(total as i32);
    ui.set_share_step(0);
    share_status(ui, false, "", "");
    let input = input.to_string();

    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let mut errors = Vec::new();
        let mut cancelled = false;
        for (index, shared) in to_download.into_iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                break;
            }
            let position = index + 1;
            on_ui(&weak, move |ui, _| {
                ui.set_share_step(position as i32);
            });
            match fetch_shared_mod(&shared, &work_root, &cancel) {
                Ok((profile, files, prepared)) => {
                    jobs.push(PendingImport::Downloaded(
                        Box::new(profile),
                        files,
                        prepared,
                        shared,
                    ));
                }
                // A download stopped by Cancel is not a failed mod.
                Err(_) if cancel.load(Ordering::Relaxed) => {}
                Err(e) => errors.push(e),
            }
        }
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
        }
        on_ui(&weak, move |ui, app| {
            finish_import(ui, app, jobs, cfg_to_apply, errors, &input, cancelled);
        });
    });
}

enum PendingImport {
    Existing(String, share::SharedMod),
    Downloaded(
        Box<gamebanana::ModProfile>,
        Vec<gamebanana::GbFile>,
        store::Prepared,
        share::SharedMod,
    ),
}

impl PendingImport {
    fn order(&self) -> u32 {
        match self {
            Self::Existing(_, shared) | Self::Downloaded(_, _, _, shared) => shared.order,
        }
    }
}

/// End of the error of a mod whose file the player must pick in the Store.
const PICK_FILE: &str = ": several files, and the shared one is not known";

/// The files of `page` to download for a shared mod: the sender's, else the
/// only one there is. Empty when the player has to pick.
fn shared_files(file_ids: &[u64], page: &[gamebanana::GbFile]) -> Vec<gamebanana::GbFile> {
    if let [only] = page {
        return vec![only.clone()];
    }
    page.iter()
        .filter(|file| file_ids.contains(&file.id))
        .cloned()
        .collect()
}

/// Profile + chosen files + extracted VPKs for one shared mod. Thread side.
fn fetch_shared_mod(
    shared: &share::SharedMod,
    work_root: &Path,
    cancel: &AtomicBool,
) -> Result<
    (
        gamebanana::ModProfile,
        Vec<gamebanana::GbFile>,
        store::Prepared,
    ),
    String,
> {
    let profile =
        gamebanana::profile(shared.gb_mod_id).map_err(|e| format!("{}: {e}", shared.name))?;
    if profile.files.is_empty() {
        return Err(format!("{}: no downloadable file", shared.name));
    }
    let files = shared_files(&shared.file_ids, &profile.files);
    if files.is_empty() {
        return Err(format!("{}{PICK_FILE}", shared.name));
    }
    let work = work_root.join(shared.gb_mod_id.to_string());
    let prepared = store::fetch_and_extract(&profile, &files, &work, &mut |_| {
        !cancel.load(Ordering::Relaxed)
    })?;
    Ok((profile, files, prepared))
}

fn finish_import(
    ui: &AppWindow,
    app: &mut App,
    mut jobs: Vec<PendingImport>,
    cfg_to_apply: Option<cfg::CfgState>,
    mut errors: Vec<String>,
    source: &str,
    cancelled: bool,
) {
    app.busy = false;
    app.import_cancel = None;
    ui.set_share_busy(false);
    let Some(game) = app.game.clone() else {
        app.say_error("no-game", "");
        return show_notice(ui, app);
    };

    jobs.sort_by_key(PendingImport::order);
    let mut downloaded = 0usize;
    // (library id, shared entry) in the shared file's order.
    let mut resolved: Vec<(String, share::SharedMod)> = Vec::new();
    for job in jobs {
        match job {
            PendingImport::Existing(id, shared) => resolved.push((id, shared)),
            PendingImport::Downloaded(profile, files, prepared, shared) => {
                let source = library::Source::GameBanana {
                    mod_id: profile.summary.id,
                    file_ids: files.iter().map(|f| f.id).collect(),
                    version: files.iter().map(|f| f.added).max().unwrap_or(0),
                };
                let added = app.lib.add(
                    &profile.summary.name,
                    prepared.kind,
                    prepared.hero.as_deref(),
                    source,
                    prepared.vpks,
                );
                let id = match added {
                    Ok(id) => Some(id),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => app
                        .lib
                        .mods
                        .iter()
                        .find(|m| {
                            matches!(m.source, library::Source::GameBanana { mod_id, .. } if mod_id == profile.summary.id)
                        })
                        .map(|m| m.id.clone())
                        .or_else(|| {
                            errors.push(format!("{}: {e}", profile.summary.name));
                            None
                        }),
                    Err(e) => {
                        errors.push(format!("{}: {e}", profile.summary.name));
                        None
                    }
                };
                if let Some(id) = id {
                    downloaded += 1;
                    resolved.push((id, shared));
                }
            }
        }
    }
    // Extracted VPKs have been moved into the store; drop the temp tree.
    let _ = std::fs::remove_dir_all(app.cache.join("import"));

    if cancelled {
        // Keep what was already downloaded (installed in the library, off),
        // leave the current profile, add-ons folder and FPS settings alone.
        let _ = app.lib.sync(&game);
        refresh_library(ui, app);
        show_notice(ui, app);
        share_status(ui, false, "", "");
        app.say_code("import-cancelled", downloaded.to_string());
        return show_notice(ui, app);
    }

    let name = app.lib.unique_name(&import_profile_name(
        Path::new(source),
        current_language(&app.settings).starts_with("fr"),
    ));
    let enabled: Vec<String> = resolved
        .iter()
        .filter(|(_, shared)| shared.enabled)
        .map(|(id, _)| id.clone())
        .collect();
    // One game check for the profile switch and the FPS write.
    let closed = crate::game::ensure_closed();
    let closed_err = |e: &std::io::Error| std::io::Error::new(e.kind(), e.to_string());
    let mut activated = None;
    match app.lib.create_profile_with(&name, enabled) {
        Ok(index) => {
            let created = app.lib.profiles()[index].name.clone();
            let switched = match &closed {
                Ok(()) => app.lib.switch_profile_checked(index, &game),
                Err(e) => Err(closed_err(e)),
            };
            match switched {
                Ok(()) => {
                    activated = Some(created);
                }
                Err(e) => errors.push(e.to_string()),
            }
        }
        Err(e) => errors.push(e.to_string()),
    }

    if let Some(mut cfg_state) = cfg_to_apply {
        cfg_state.custom = cfg::merge_custom(&app.settings.cfg.custom, &cfg_state.custom);
        let written = match &closed {
            Ok(()) => cfg::write_checked(&game, &cfg_state),
            Err(e) => Err(closed_err(e)),
        };
        match written {
            Ok(_) => {
                app.settings.cfg = cfg_state;
                save_settings(app);
            }
            Err(e) => errors.push(format!("gameinfo.gi: {e}")),
        }
    }

    if errors.is_empty() {
        share_status(ui, false, "", "");
        if let Some(created) = activated {
            app.say_code("profile-on", created);
        }
    } else {
        let mut summary = errors.join(" · ");
        let to_pick: Vec<&str> = errors
            .iter()
            .filter_map(|e| e.strip_suffix(PICK_FILE))
            .collect();
        let code = if !to_pick.is_empty() {
            // The message names these mods; the log keeps every error.
            log::line(&format!("import: {summary}"));
            summary = to_pick.join(", ");
            "import-pick"
        // Only the game being open: the mods and the profile are there.
        } else if errors.iter().all(|e| e.contains(game::RUNNING)) {
            "import-waiting"
        } else {
            "import-problems"
        };
        share_status(ui, false, code, summary.clone());
        app.say_error(code, summary);
    }
    refresh_library(ui, app);
    refresh_cfg(ui, app);
    show_notice(ui, app);
}

fn switch_game(app: &mut App, found: game::GamePaths) {
    if app.game.as_ref().map(|g| g.root.clone()) != Some(found.root.clone()) {
        // Recorded slots belong to the previous install: never delete files
        // in the new one based on the old map.
        app.lib.clear_slots();
    }
    app.settings.game_dir = Some(found.root.clone());
    let fonts = assets::load_fonts(Some(&found), &app.data);
    log::line(&format!("game fonts loaded: {fonts}"));
    label::clear();
    app.game = Some(found);
    *app.portraits.borrow_mut() = assets::Portraits::new(&app.data);
    app.dmm = app
        .game
        .as_ref()
        .and_then(|g| dmm::read(&g.addons()))
        .filter(|mods| !mods.is_empty());
    if let Some(game) = &app.game
        && let Err(e) = app.lib.sync(game)
    {
        app.say_error("addons-failed", e.to_string());
    }
}

fn save_settings(app: &mut App) {
    if let Err(e) = app.settings.save(&app.data) {
        app.say_error("save-failed", e.to_string());
    }
}

fn show_library(weak: &slint::Weak<AppWindow>, app: &App) {
    if let Some(ui) = weak.upgrade() {
        refresh_library(&ui, app);
        show_notice(&ui, app);
    }
}

fn show_settings(weak: &slint::Weak<AppWindow>, app: &App) {
    if let Some(ui) = weak.upgrade() {
        refresh_settings(&ui, app);
        refresh_library(&ui, app);
        show_notice(&ui, app);
    }
}

fn import_local(ui: &AppWindow, app: &mut App, path: String) {
    if ui.get_import_busy() || path.trim().is_empty() {
        return;
    }
    app.clear_notice();
    if app.game.is_none() {
        app.say_error("no-game", "");
        return show_notice(ui, app);
    }
    ui.set_import_busy(true);
    let source = local::clean_path(&path);
    // Not `import`: a shared setup may be downloading there.
    let work = app.cache.join("add");
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let prepared = local::prepare(&source, &work);
        on_ui(&weak, move |ui, app| {
            ui.set_import_busy(false);
            // "Damaged" is for what cannot be read; a failed write is not that.
            match prepared {
                Err(e) => {
                    log::line(&format!("could not add {}: {e}", source.display()));
                    app.say_error("add-failed", "");
                }
                Ok(found) => {
                    if let Err(e) = add_local(app, found) {
                        app.say_error("failed", e);
                    }
                }
            }
            let _ = std::fs::remove_dir_all(&work);
            refresh_library(ui, app);
            show_notice(ui, app);
        });
    });
}

fn restore_mod(ui: &AppWindow, app: &mut App, id: &str) {
    app.clear_notice();
    let Some(game) = app.game.clone() else {
        app.say_error("no-game", "");
        refresh_library(ui, app);
        return show_notice(ui, app);
    };
    let name = app
        .lib
        .trash()
        .into_iter()
        .find(|item| item.id == id)
        .map(|item| item.name)
        .unwrap_or_else(|| id.to_string());
    match app.lib.restore(id, &game) {
        Ok(()) => {
            app.say_code("restored", name);
            store::show_cards(ui, app);
        }
        Err(e) => app.say_error("failed", e.to_string()),
    }
    refresh_library(ui, app);
    show_notice(ui, app);
}

fn restore_backup_library(data: &Path) -> std::io::Result<Library> {
    let mut lib = Library::load_backup(data)?;
    lib.defer_copies = true;
    lib.recover_store()?;
    // Never let saving the choice overwrite the readable backup with the
    // unreadable current file.
    crate::config::quarantine(&data.join("library.json"))?;
    lib.save()?;
    Ok(lib)
}

fn start_empty_library_at(data: &Path) -> std::io::Result<Library> {
    let mut lib = Library::new(data);
    lib.defer_copies = true;
    if let Err(e) = lib.recover_store() {
        log::line(&format!("store recovery failed: {e}"));
    }
    // Keep the previous list readable for anyone inspecting `.bak`, never
    // replaced by the unreadable current file. Stored mod files stay.
    crate::config::quarantine(&data.join("library.json"))?;
    lib.save()?;
    Ok(lib)
}

/// Delete old paks matching `store/`, then place what the library wants.
/// The caller has already checked that Deadlock is closed.
fn cleanup_orphans_checked(lib: &mut Library, game: &game::GamePaths) -> std::io::Result<()> {
    library::remove_orphan_paks(&lib.data().join("store"), &game.addons())?;
    lib.sync_checked(game)
}

/// Finish a Start empty / Restore choice once Deadlock is known closed.
/// Returns `true` when the game was busy and cleanup must be retried later.
fn settle_chosen_library(
    lib: &mut Library,
    game: Option<&game::GamePaths>,
    closed: std::io::Result<()>,
) -> std::io::Result<bool> {
    let Some(game) = game else { return Ok(false) };
    match closed {
        Ok(()) => {
            cleanup_orphans_checked(lib, game)?;
            Ok(false)
        }
        Err(e) if e.kind() == std::io::ErrorKind::ResourceBusy => Ok(true),
        Err(e) => Err(e),
    }
}

/// Retry deferred orphan-pak cleanup when the game is no longer running.
fn retry_pending_orphans(app: &mut App) {
    if !app.pending_orphan_paks {
        return;
    }
    let Some(game) = app.game.clone() else {
        app.pending_orphan_paks = false;
        return;
    };
    match game::ensure_closed() {
        Ok(()) => match cleanup_orphans_checked(&mut app.lib, &game) {
            Ok(()) => {
                app.pending_orphan_paks = false;
                log::line("orphan paks cleaned");
            }
            Err(e) => log::line(&format!("orphan paks cleanup failed: {e}")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::ResourceBusy => {}
        Err(e) => log::line(&format!("could not check game before orphan cleanup: {e}")),
    }
}

fn restore_last_library(ui: &AppWindow, app: &mut App) {
    app.clear_notice();
    let mut lib = match restore_backup_library(&app.data) {
        Ok(lib) => lib,
        Err(e) => {
            app.say_error("failed", e.to_string());
            return refresh_all(ui, app);
        }
    };
    let closed = if app.game.is_some() {
        game::ensure_closed()
    } else {
        Ok(())
    };
    let settled = settle_chosen_library(&mut lib, app.game.as_ref(), closed);
    app.lib = lib;
    app.library_broken = false;
    match settled {
        Ok(pending) => app.pending_orphan_paks = pending,
        Err(e) => {
            app.pending_orphan_paks = true;
            app.say_error("addons-failed", e.to_string());
        }
    }
    refresh_all(ui, app);
}

fn start_empty_library(ui: &AppWindow, app: &mut App) {
    app.clear_notice();
    let mut empty = match start_empty_library_at(&app.data) {
        Ok(empty) => empty,
        Err(e) => {
            app.say_error("failed", e.to_string());
            return refresh_all(ui, app);
        }
    };
    let closed = if app.game.is_some() {
        game::ensure_closed()
    } else {
        Ok(())
    };
    let settled = settle_chosen_library(&mut empty, app.game.as_ref(), closed);
    app.lib = empty;
    app.library_broken = false;
    match settled {
        Ok(pending) => app.pending_orphan_paks = pending,
        Err(e) => {
            app.pending_orphan_paks = true;
            app.say_error("addons-failed", e.to_string());
        }
    }
    refresh_all(ui, app);
}

/// Onboarding line under the steps, translated by Slint from its code.
fn onboarding_status(ui: &AppWindow, code: &str, arg: impl Into<String>) {
    let arg = arg.into();
    if !code.is_empty() {
        log::line(&format!("onboarding: {code} {arg}"));
    }
    ui.set_onboarding_status(code.into());
    ui.set_onboarding_arg(arg.into());
}

/// The Share page's export (`export` true) or import error line, as a code.
fn share_status(ui: &AppWindow, export: bool, code: &str, arg: impl Into<String>) {
    let arg: String = arg.into();
    if !code.is_empty() {
        log::line(&format!("share: {code} {arg}"));
    }
    let arg: slint::SharedString = arg.into();
    if export {
        ui.set_share_export_summary(code.into());
        ui.set_share_export_arg(arg);
    } else {
        ui.set_share_import_summary(code.into());
        ui.set_share_import_arg(arg);
    }
}

fn show_notice(ui: &AppWindow, app: &App) {
    let notice = app.notice.clone();
    let (code, arg, error) = notice
        .as_ref()
        .map_or(("", "", false), |n| (n.code, n.arg.as_str(), n.error));
    if !code.is_empty() {
        log::line(&format!(
            "{} {code} {arg}",
            if error { "error:" } else { "notice:" }
        ));
    }
    let action = match &app.notice_action {
        Some(NoticeAction::Restore(_)) => 1,
        Some(NoticeAction::OpenUpdatePage) => 2,
        Some(NoticeAction::SyncGames) => 3,
        None => 0,
    };
    let showing = !code.is_empty();
    ui.set_notice_error(error);
    ui.set_notice_code(code.into());
    ui.set_notice_arg(arg.into());
    let other = app.notice.as_ref().map(|n| n.other.as_str());
    ui.set_notice_other(other.unwrap_or_default().into());
    ui.set_notice_action(action);
    // Plain information goes away by itself; errors, "Undo" and "Open page" stay.
    if !error && action == 0 && showing {
        let shown = notice;
        let weak = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_secs(6), move || {
            on_ui(&weak, move |ui, app| {
                if app.notice == shown {
                    app.clear_notice();
                    show_notice(ui, app);
                }
            });
        });
    }
}

/// The rows of a list the window already shows, changed in place. A repeater
/// that gets another model object drops all its items, and with them the
/// keyboard focus on one of them: after a switch or a filter the player would
/// have to Tab back from the top.
fn fill<T: Clone + PartialEq + 'static>(shown: ModelRc<T>, rows: Vec<T>) -> ModelRc<T> {
    let Some(model) = shown.as_any().downcast_ref::<VecModel<T>>() else {
        return ModelRc::new(VecModel::from(rows));
    };
    for (i, row) in rows.iter().enumerate() {
        if i < model.row_count() {
            if model.row_data(i).as_ref() != Some(row) {
                model.set_row_data(i, row.clone());
            }
        } else {
            model.push(row.clone());
        }
    }
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    shown
}

fn refresh_all(ui: &AppWindow, app: &App) {
    refresh_library(ui, app);
    refresh_cfg(ui, app);
    refresh_settings(ui, app);
    refresh_onboarding(ui, app);
    show_notice(ui, app);
}

fn refresh_onboarding(ui: &AppWindow, app: &App) {
    ui.set_first_run(app.first_run);
    ui.set_library_broken(app.library_broken);
    ui.set_onboarding_has_game(app.game.is_some());
    let path = app
        .game
        .as_ref()
        .map(|g| g.root.clone())
        .or_else(|| app.settings.game_dir.clone())
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    ui.set_onboarding_path(path.into());
    ui.set_onboarding_dmm(app.dmm.as_ref().map_or(0, |mods| mods.len()) as i32);
    ui.set_onboarding_busy(app.busy);
}

/// A profile's name on screen: the one the app made itself is translated.
fn profile_label<'a>(app: &App, name: &'a str) -> &'a str {
    if name == "Principal" && !current_language(&app.settings).starts_with("fr") {
        "Main"
    } else {
        name
    }
}

fn refresh_profiles(ui: &AppWindow, app: &App) {
    let names: Vec<slint::SharedString> = app
        .lib
        .profiles()
        .iter()
        .map(|p| profile_label(app, &p.name).into())
        .collect();
    ui.set_profile_names(ModelRc::new(VecModel::from(names)));
    ui.set_profile(app.lib.active() as i32);
}

/// Files that the same enabled mods share: a folder, or one file of the
/// folder that is open.
struct SharedFiles {
    path: String,
    files: Vec<String>,
    /// A folder's row; otherwise one file.
    folder: bool,
    /// Ids, in the same order whoever wins.
    mods: Vec<String>,
    /// `None` when the files do not all come from the same mod.
    winner: Option<usize>,
}

fn files_in_common(app: &App) -> Vec<SharedFiles> {
    // shortcut: an open folder shows its first 200 files, the panel needs a
    // ListView to go further.
    const FILES: usize = 200;
    let mut groups: BTreeMap<(Vec<String>, String), Vec<library::Conflict>> = BTreeMap::new();
    for conflict in app.lib.conflicts() {
        let mut mods = conflict.losers.clone();
        mods.push(conflict.winner.clone());
        mods.sort();
        let folder = conflict.path.rsplit_once('/').map_or("", |(dir, _)| dir);
        groups
            .entry((mods, folder.to_string()))
            .or_default()
            .push(conflict);
    }
    let mut out = Vec::new();
    for ((mods, folder), conflicts) in groups {
        let place = |c: &library::Conflict| mods.iter().position(|id| *id == c.winner);
        let first = place(&conflicts[0]);
        let open = conflicts.len() > 1 && app.picks_folder == folder;
        out.push(SharedFiles {
            path: if conflicts.len() == 1 {
                conflicts[0].path.clone()
            } else {
                folder
            },
            files: conflicts.iter().map(|c| c.path.clone()).collect(),
            folder: true,
            winner: first.filter(|_| conflicts.iter().all(|c| place(c) == first)),
            mods: mods.clone(),
        });
        if open {
            out.extend(conflicts.iter().take(FILES).map(|c| SharedFiles {
                path: c.path.clone(),
                files: vec![c.path.clone()],
                folder: false,
                winner: place(c),
                mods: mods.clone(),
            }));
        }
    }
    out
}

fn show_picks(ui: &AppWindow, app: &App) {
    let name = |id: &String| {
        let found = app.lib.mods.iter().find(|m| m.id == *id);
        slint::SharedString::from(found.map_or(id, |m| &m.name))
    };
    let rows: Vec<PickRow> = files_in_common(app)
        .iter()
        .map(|row| PickRow {
            // Inside its folder a file needs only its name.
            path: match row.path.rsplit_once('/') {
                Some((_, file)) if !row.folder => file.into(),
                _ => row.path.as_str().into(),
            },
            files: if row.folder {
                row.files.len() as i32
            } else {
                0
            },
            open: row.folder && app.picks_folder == row.path,
            mods: ModelRc::new(VecModel::from(
                row.mods.iter().map(name).collect::<Vec<_>>(),
            )),
            winner: row.winner.map_or(-1, |i| i as i32),
        })
        .collect();
    ui.set_pick_rows(ModelRc::new(VecModel::from(rows)));
}

fn show_space(ui: &AppWindow, app: &App) {
    let mb = |bytes: u64| bytes as f32 / 1_048_576.0;
    let now = library::now_unix();
    let unused = app.lib.unused();
    ui.set_space_total(mb(unused.iter().map(|(_, size)| size).sum()));
    ui.set_space_trash(mb(app.lib.trash_size()));
    let rows: Vec<SpaceRow> = unused
        .iter()
        .map(|(m, size)| SpaceRow {
            id: m.id.as_str().into(),
            name: m.name.as_str().into(),
            mb: mb(*size),
            days: m.off_since.map_or(0, |t| now.saturating_sub(t) / 86_400) as i32,
        })
        .collect();
    ui.set_space_rows(ModelRc::new(VecModel::from(rows)));
}

fn refresh_library(ui: &AppWindow, app: &App) {
    copy_waiting(ui, app);
    refresh_profiles(ui, app);
    // Mod id -> names of the mods it beats / is beaten by, each once.
    let mut beats: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut beaten_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let name = |id: &str| {
        app.lib
            .mods
            .iter()
            .find(|m| m.id == id)
            .map_or(id, |m| m.name.as_str())
            .to_string()
    };
    let conflicts = app.lib.conflicts();
    ui.set_shared_files(!conflicts.is_empty());
    ui.set_unused_mods(!app.lib.unused().is_empty());
    if ui.get_picks_open() {
        show_picks(ui, app);
    }
    if ui.get_space_open() {
        show_space(ui, app);
    }
    for conflict in conflicts {
        for loser in &conflict.losers {
            beats
                .entry(conflict.winner.clone())
                .or_default()
                .insert(name(loser));
            beaten_by
                .entry(loser.clone())
                .or_default()
                .insert(name(&conflict.winner));
        }
    }

    let mut mods: Vec<&InstalledMod> = app.lib.mods.iter().collect();
    // By type, then hero, then install order.
    mods.sort_by(|a, b| {
        (kind_rank(a.kind), &a.hero, a.order).cmp(&(kind_rank(b.kind), &b.hero, b.order))
    });
    let check = |m: &InstalledMod| mod_row_update(app, m) || beaten_by.contains_key(&m.id);
    let (mut updates_auto, mut updates_choose) = (0, 0);
    for m in &app.lib.mods {
        if let library::Source::GameBanana { mod_id, .. } = &m.source {
            match app.store.updates.get(mod_id) {
                Some((_, store::UpdateNeed::Auto(_))) => updates_auto += 1,
                Some((_, store::UpdateNeed::Choose)) => updates_choose += 1,
                None => {}
            }
        }
    }
    let mut update_rows: Vec<UpdateRow> = app
        .lib
        .mods
        .iter()
        .filter_map(|m| match &m.source {
            library::Source::GameBanana { mod_id, .. } => {
                app.store.updates.get(mod_id).map(|(_, need)| UpdateRow {
                    id: m.id.as_str().into(),
                    name: m.name.as_str().into(),
                    choose: matches!(need, store::UpdateNeed::Choose),
                })
            }
            library::Source::Local => None,
        })
        .collect();
    update_rows.sort_by(|a, b| (a.choose, &a.name).cmp(&(b.choose, &b.name)));
    if update_rows.is_empty() {
        ui.set_updates_open(false);
    }
    ui.set_update_rows(ModelRc::new(VecModel::from(update_rows)));
    ui.set_updates_auto(updates_auto);
    ui.set_updates_choose(updates_choose);
    ui.set_update_count(updates_auto + updates_choose);
    show_home_problems(ui, app);

    let view = &app.lib_view;
    let kinds = |list: &[&InstalledMod]| -> ModelRc<slint::SharedString> {
        let mut ids: Vec<Kind> = list.iter().map(|m| m.kind).collect();
        ids.sort_by_key(|k| kind_rank(*k));
        ids.dedup();
        ModelRc::new(VecModel::from(
            ids.into_iter()
                .map(|k| kind_id(k).into())
                .collect::<Vec<_>>(),
        ))
    };
    // Portraits and "all"/"misc" follow the type and state filters, not the hero.
    let any_hero = LibView {
        hero: String::new(),
        ..view.clone()
    };
    let shown = lib_rows(&mods, &any_hero, check);
    let scale = ui.window().scale_factor();
    let mini = (48.0 * scale).round() as u32;
    let mut heroes: Vec<&str> = classify::HEROES.to_vec();
    heroes.extend(mods.iter().filter_map(|m| mod_hero(m)));
    heroes.sort_unstable();
    heroes.dedup();
    let tiles: Vec<HeroTile> = heroes
        .into_iter()
        .map(|hero| {
            let of_hero: Vec<&InstalledMod> = shown
                .iter()
                .copied()
                .filter(|m| mod_hero(m) == Some(hero))
                .collect();
            HeroTile {
                key: hero.into(),
                name: hero_label(hero).into(),
                mini: app
                    .portraits
                    .borrow_mut()
                    .sized(app.game.as_ref(), hero, mini, mini),
                kinds: kinds(&of_hero),
            }
        })
        .collect();
    let misc: Vec<&InstalledMod> = shown
        .iter()
        .copied()
        .filter(|m| mod_hero(m).is_none())
        .collect();
    ui.set_lib_heroes(fill(ui.get_lib_heroes(), tiles));
    ui.set_lib_all_count(shown.len() as i32);
    ui.set_lib_misc_kinds(kinds(&misc));

    // State counts follow the hero and the type filter.
    let counts: Vec<i32> = ["", "on", "off", "check"]
        .iter()
        .map(|status| {
            let by_state = LibView {
                hero: view.hero.clone(),
                kind: view.kind.clone(),
                status: status.to_string(),
                query: view.query.clone(),
            };
            lib_rows(&mods, &by_state, check).len() as i32
        })
        .collect();
    ui.set_lib_counts(ModelRc::new(VecModel::from(counts)));

    let picked = lib_rows(&mods, view, check);
    let all_kinds = [
        Kind::Skin,
        Kind::Audio,
        Kind::Ui,
        Kind::Qol,
        Kind::Model,
        Kind::Map,
        Kind::Other,
    ];
    // Count per type with the type filter left out, so every chip shows its number.
    let by_any_kind = LibView {
        hero: view.hero.clone(),
        kind: String::new(),
        status: view.status.clone(),
        query: view.query.clone(),
    };
    let of_kind = lib_rows(&mods, &by_any_kind, check);
    let tags: Vec<KindCount> = all_kinds
        .iter()
        .map(|k| KindCount {
            id: kind_id(*k).into(),
            n: of_kind.iter().filter(|m| m.kind == *k).count() as i32,
        })
        .collect();
    ui.set_lib_tags(ModelRc::new(VecModel::from(tags)));
    let card = if matches!(view.hero.as_str(), "" | "misc") {
        Image::default()
    } else {
        let size = |n: f32| (n * scale).round() as u32;
        app.portraits
            .borrow_mut()
            .sized(app.game.as_ref(), &view.hero, size(136.0), size(220.0))
    };
    ui.set_lib_card(card);
    let name_art = if matches!(view.hero.as_str(), "" | "misc") {
        Image::default()
    } else {
        app.portraits
            .borrow_mut()
            .name_art(app.game.as_ref(), &view.hero)
    };
    ui.set_lib_name_art(name_art);
    let rows: Vec<ModRow> = picked
        .iter()
        .map(|m| mod_row(app, m, &beats, &beaten_by))
        .collect();
    ui.set_lib_rows(fill(ui.get_lib_rows(), rows));
    ui.set_lib_hero(view.hero.as_str().into());
    ui.set_lib_hero_label(hero_label(&view.hero).into());
    ui.set_lib_kind(view.kind.as_str().into());
    ui.set_lib_status(view.status.as_str().into());
    if ui.get_library_query().as_str() != view.query {
        ui.set_library_query(view.query.as_str().into());
    }
    let trash: Vec<TrashRow> = app
        .lib
        .trash()
        .into_iter()
        .map(|item| TrashRow {
            id: item.id.into(),
            name: item.name.into(),
            days: item.days_left as i32,
        })
        .collect();
    ui.set_trash(ModelRc::new(VecModel::from(trash)));

    ui.set_mod_total(app.lib.mods.len() as i32);
    // Keep the open sheet in step; close it when its mod was uninstalled.
    let open = ui.get_detail_mod();
    if !open.is_empty() {
        match app.lib.mods.iter().find(|m| m.id == open.as_str()) {
            Some(m) => sheet_mod(ui, app, Some(m)),
            None => {
                ui.set_detail_open(false);
                sheet_mod(ui, app, None);
                ui.set_sheet_backdrop(Image::default());
            }
        }
    }
    ui.set_has_game(app.game.is_some());
    refresh_loadout(ui, app);
    fetch_pictures(ui, app);
}

/// The sheet of a mod added from the player's disk: no GameBanana page.
fn open_local(ui: &AppWindow, app: &App, m: &InstalledMod) {
    store::sheet_backdrop(ui);
    let hero = m.hero.as_deref().map(hero_label).unwrap_or_default();
    ui.set_detail_name(m.name.as_str().into());
    ui.set_detail_author("".into());
    ui.set_detail_category(hero.to_uppercase().into());
    ui.set_detail_text(slint::SharedString::default());
    ui.set_detail_images(ModelRc::default());
    ui.set_detail_big(Image::default());
    ui.set_detail_veiled(false);
    ui.set_detail_files(ModelRc::default());
    ui.set_detail_installed(true);
    ui.set_detail_updatable(false);
    ui.set_detail_loading(false);
    ui.set_detail_audio(false);
    ui.set_detail_downloads("".into());
    ui.set_detail_likes("".into());
    ui.set_detail_updated("".into());
    ui.set_detail_web(false);
    sheet_mod(ui, app, Some(m));
    ui.set_detail_open(true);
}

/// The installed mod the open sheet shows (switch, type, uninstall), and
/// the mods that hide part of it in game.
fn sheet_mod(ui: &AppWindow, app: &App, m: Option<&InstalledMod>) {
    let hidden_by: BTreeSet<&str> = m
        .map(|m| {
            app.lib
                .conflicts()
                .iter()
                .filter(|c| c.losers.contains(&m.id))
                .filter_map(|c| app.lib.mods.iter().find(|w| w.id == c.winner))
                .map(|w| w.name.as_str())
                .collect()
        })
        .unwrap_or_default();
    let hidden_by: Vec<&str> = hidden_by.into_iter().collect();
    ui.set_detail_hidden_by(hidden_by.join(", ").into());
    // What the sheet can say about updates; a check's answer stays while the
    // sheet shows the same mod (every library refresh comes through here).
    let id = m.map_or("", |m| m.id.as_str());
    let check = match m.map(|m| &m.source) {
        Some(library::Source::Local) => "local".into(),
        Some(library::Source::GameBanana { file_ids, .. }) if file_ids.is_empty() => {
            "unknown".into()
        }
        _ if ui.get_detail_mod().as_str() == id => ui.get_detail_check(),
        _ => "".into(),
    };
    ui.set_detail_check(check);
    ui.set_detail_mod(m.map(|m| m.id.as_str()).unwrap_or_default().into());
    ui.set_detail_enabled(m.is_some_and(|m| m.enabled));
    ui.set_detail_kind(m.map_or("", |m| kind_id(m.kind)).into());
    ui.set_detail_mod_name(m.map_or("", |m| m.name.as_str()).into());
}

/// The hero a mod belongs to, by its canonical name.
fn mod_hero(m: &InstalledMod) -> Option<&str> {
    let hero = m.hero.as_deref().filter(|h| !classify::lab_hero(h))?;
    Some(classify::canonical_hero(hero).unwrap_or(hero))
}

/// The mods My mods lists for `view`; `check` says a mod needs a look.
fn lib_rows<'a>(
    mods: &[&'a InstalledMod],
    view: &LibView,
    check: impl Fn(&InstalledMod) -> bool,
) -> Vec<&'a InstalledMod> {
    mods.iter()
        .copied()
        .filter(|m| match view.hero.as_str() {
            "" => true,
            "misc" => mod_hero(m).is_none(),
            hero => mod_hero(m) == Some(hero),
        })
        .filter(|m| view.kind.is_empty() || kind_id(m.kind) == view.kind)
        .filter(|m| match view.status.as_str() {
            "on" => m.enabled,
            "off" => !m.enabled,
            "check" => check(m),
            _ => true,
        })
        .filter(|m| matches(m, &view.query))
        .collect()
}

/// Lowercase and strip simple accents, so "modele" finds "Modèle".
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        for lower in c.to_lowercase() {
            match lower {
                'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => out.push('a'),
                'ç' => out.push('c'),
                'é' | 'è' | 'ê' | 'ë' => out.push('e'),
                'î' | 'ï' | 'í' | 'ì' => out.push('i'),
                'ô' | 'ö' | 'ó' | 'ò' | 'õ' => out.push('o'),
                'ù' | 'û' | 'ü' | 'ú' => out.push('u'),
                'ý' | 'ÿ' => out.push('y'),
                'ñ' => out.push('n'),
                'œ' => out.push_str("oe"),
                'æ' => out.push_str("ae"),
                other => out.push(other),
            }
        }
    }
    out
}

/// Words a search can use for a mod type, in both interface languages.
fn kind_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Skin => "skin skins",
        Kind::Audio => "audio sound sounds son sons",
        Kind::Ui => "ui interface hud",
        Kind::Qol => "qol comfort confort",
        Kind::Model => "model models modele modeles",
        Kind::Map => "map maps carte cartes",
        Kind::Other => "other others autre autres",
    }
}

/// Whether `query` names this mod by its name, hero or type.
fn matches(m: &InstalledMod, query: &str) -> bool {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    if words.is_empty() {
        return true;
    }
    let mut hay = fold(&m.name);
    hay.push(' ');
    if let Some(hero) = &m.hero {
        hay.push_str(&fold(hero));
        hay.push(' ');
        if let Some(canonical) = classify::canonical_hero(hero) {
            hay.push_str(canonical);
            hay.push(' ');
        }
    }
    hay.push_str(kind_words(m.kind));
    words.iter().all(|word| hay.contains(word.as_str()))
}

/// Home page: the mods that are switched on.
fn refresh_loadout(ui: &AppWindow, app: &App) {
    let enabled: Vec<&InstalledMod> = app.lib.mods.iter().filter(|m| m.enabled).collect();
    ui.set_home_mod_count(enabled.len() as i32);
    let tiles: Vec<PicTile> = enabled
        .iter()
        .map(|m| {
            let hero = m.hero.as_deref().map(hero_label).unwrap_or_default();
            PicTile {
                id: m.id.as_str().into(),
                name: m.name.as_str().into(),
                subtitle: hero.into(),
                kind: kind_id(m.kind).into(),
                picture: picture_for(app, m),
                portrait: m
                    .hero
                    .as_deref()
                    .map(|h| portrait_for(app, h))
                    .unwrap_or_default(),
            }
        })
        .collect();
    ui.set_home_loadout(ModelRc::new(VecModel::from(tiles)));
}

fn picture_for(app: &App, m: &InstalledMod) -> Image {
    m.image
        .as_ref()
        .and_then(|url| app.pictures.borrow().get(url).cloned())
        .unwrap_or_default()
}

/// Load what the cards miss, off the UI thread: the picture's address for
/// mods installed before we kept it, then the picture itself.
fn fetch_pictures(ui: &AppWindow, app: &App) {
    let mut wanted: Vec<(String, Option<u64>, String)> = Vec::new();
    for m in &app.lib.mods {
        let (url, mod_id) = match (&m.image, &m.source) {
            // Added before we kept the rating: its page is read once.
            (Some(url), library::Source::GameBanana { mod_id, .. })
                if !url.is_empty() && m.sensitive.is_none() =>
            {
                (url.clone(), Some(*mod_id))
            }
            (Some(url), _) if !url.is_empty() => (url.clone(), None),
            (None, library::Source::GameBanana { mod_id, .. }) => (String::new(), Some(*mod_id)),
            _ => continue,
        };
        if !app.pictures.borrow().contains_key(&url) && app.asked.borrow_mut().insert(m.id.clone())
        {
            wanted.push((m.id.clone(), mod_id, url));
        }
    }
    if wanted.is_empty() {
        return;
    }
    let cache = app.cache.join("pictures");
    let scale = ui.window().scale_factor();
    let size = ((232.0 * scale) as u32, (130.0 * scale) as u32);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for (id, mod_id, mut url) in wanted {
            let looked_up = mod_id.and_then(|mod_id| gamebanana::profile(mod_id).ok());
            if let Some(profile) = &looked_up {
                url = profile.images.first().cloned().unwrap_or_default();
            }
            let picture = (!url.is_empty())
                .then(|| images::cover(&url, &cache, size.0, size.1).ok())
                .flatten();
            on_ui(&weak, move |ui, app| {
                if let Some(profile) = looked_up {
                    let _ = app
                        .lib
                        .set_image(&id, url.clone(), profile.summary.sensitive);
                }
                if let Some(mut pixels) = picture {
                    // Decided now, not when it was asked for: the setting may have changed.
                    if app
                        .lib
                        .mods
                        .iter()
                        .any(|m| m.id == id && store::mod_veiled(app, m))
                    {
                        pixels = images::veil(&pixels);
                    }
                    app.pictures
                        .borrow_mut()
                        .insert(url, Image::from_rgba8(pixels));
                    // The URL was unknown when this mod was asked for.
                    app.asked.borrow_mut().remove(&id);
                    // One refresh for all that come close together.
                    if !std::mem::replace(&mut app.pictures_due, true) {
                        let weak = ui.as_weak();
                        let wait = std::time::Duration::from_millis(150);
                        slint::Timer::single_shot(wait, move || {
                            on_ui(&weak, |ui, app| {
                                app.pictures_due = false;
                                refresh_library(ui, app);
                            });
                        });
                    }
                }
            });
        }
    });
}

/// The veil setting changed or a mod was revealed: load the pictures again.
pub(crate) fn reload_pictures(ui: &AppWindow, app: &App) {
    app.pictures.borrow_mut().clear();
    app.asked.borrow_mut().clear();
    refresh_library(ui, app);
}

fn portrait_for(app: &App, hero: &str) -> Image {
    app.portraits.borrow_mut().get(app.game.as_ref(), hero)
}

fn mod_row_update(app: &App, installed: &InstalledMod) -> bool {
    matches!(installed.source, library::Source::GameBanana { mod_id, .. } if app.store.updates.contains_key(&mod_id))
}

fn mod_row(
    app: &App,
    installed: &InstalledMod,
    beats: &BTreeMap<String, BTreeSet<String>>,
    beaten_by: &BTreeMap<String, BTreeSet<String>>,
) -> ModRow {
    let names = |map: &BTreeMap<String, BTreeSet<String>>| -> slint::SharedString {
        map.get(&installed.id)
            .map(|set| set.iter().cloned().collect::<Vec<_>>().join(", "))
            .unwrap_or_default()
            .into()
    };
    ModRow {
        id: installed.id.clone().into(),
        name: installed.name.clone().into(),
        kind: kind_id(installed.kind).into(),
        hero: installed
            .hero
            .as_deref()
            .map(hero_label)
            .unwrap_or_default()
            .into(),
        enabled: installed.enabled,
        beats: names(beats),
        beaten_by: names(beaten_by),
        update: mod_row_update(app, installed),
        choose: matches!(
            installed.source,
            library::Source::GameBanana { mod_id, .. }
                if matches!(
                    app.store.updates.get(&mod_id),
                    Some((_, store::UpdateNeed::Choose))
                )
        ),
        portrait: installed
            .hero
            .as_deref()
            .map(|hero| portrait_for(app, hero))
            .unwrap_or_default(),
        picture: picture_for(app, installed),
    }
}

/// Id of the stop written in the settings: "", a level, or "c:<config>".
fn active_stop(state: &cfg::CfgState) -> String {
    match &state.community {
        Some(c) => format!("c:{}", c.id),
        None => state.preset.clone().unwrap_or_default(),
    }
}

fn stop_name(id: &str) -> &'static str {
    match id.strip_prefix("c:") {
        Some(config) => cfg::COMMUNITY
            .iter()
            .find(|(known, ..)| *known == config)
            .map_or("", |c| c.1),
        None => cfg::TIERS
            .iter()
            .find(|t| t.id == id)
            .map_or("", |t| t.label),
    }
}

/// The settings behind a stop, when we have them without the network.
fn stop_entries(app: &App, id: &str) -> Option<Vec<(String, String)>> {
    match id.strip_prefix("c:") {
        Some(config) => app
            .previews
            .borrow()
            .get(config)
            .or(app
                .settings
                .cfg
                .community
                .as_ref()
                .filter(|c| c.id == config))
            .map(|c| c.entries.clone()),
        None => Some(cfg::entries(&cfg::CfgState {
            preset: (!id.is_empty()).then(|| id.to_string()),
            custom: vec![],
            community: None,
        })),
    }
}

/// Show what a stop changes, downloading a community config to read it.
fn focus_stop(ui: &AppWindow, app: &App, id: &str) {
    ui.set_cfg_focus(id.into());
    ui.set_cfg_focus_name(stop_name(id).into());
    let found = stop_entries(app, id);
    let entries = found.as_deref().unwrap_or_default();
    let (counts, seen) = cfg::explain(entries);
    let parts: Vec<CfgPart> = counts
        .into_iter()
        .map(|(id, count)| CfgPart {
            id: id.into(),
            count: count as i32,
        })
        .collect();
    ui.set_cfg_parts(ModelRc::new(VecModel::from(parts)));
    // A taste of the list; the rest is under "show every setting".
    let mut watch = seen.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
    if seen.len() > 6 {
        watch.push_str(&format!(" … (+{})", seen.len() - 6));
    }
    ui.set_cfg_watch(watch.into());
    let lines: Vec<String> = entries.iter().map(|(n, v)| format!("{n}  {v}")).collect();
    ui.set_cfg_listing(lines.join("\n").into());
    ui.set_cfg_count(entries.len() as i32);
    ui.set_cfg_loading(false);
    ui.set_cfg_unread(false);

    let Some(config) = id.strip_prefix("c:").filter(|_| found.is_none()) else {
        return;
    };
    let Some(game) = app.game.clone() else { return };
    ui.set_cfg_loading(true);
    let (id, config) = (id.to_string(), config.to_string());
    let cache = app.cache.join("configs");
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let fetched = fetch_community(&config, &game, &cache);
        on_ui(&weak, move |ui, app| {
            let ok = match fetched {
                Ok(community) => {
                    app.previews.borrow_mut().insert(config, community);
                    true
                }
                Err(e) => {
                    app.say_error("config-read-failed", e.to_string());
                    show_notice(ui, app);
                    false
                }
            };
            if ui.get_cfg_focus() == id.as_str() {
                ui.set_cfg_loading(false);
                if ok {
                    focus_stop(ui, app, &id);
                } else {
                    ui.set_cfg_unread(true);
                }
            }
        });
    });
}

fn say_fps_error(app: &mut App, error: std::io::Error) {
    let error = error.to_string();
    let code = match failure_code(&error) {
        "failed" => "fps-failed",
        known => known,
    };
    app.say_error(code, error);
}

/// Write the stop on screen into gameinfo.gi, keeping the custom lines.
fn apply_stop(ui: &AppWindow, app: &mut App) {
    let id = ui.get_cfg_focus().to_string();
    let Some(game) = app.game.clone() else {
        app.say_error("no-game", "");
        return show_notice(ui, app);
    };
    let custom = app.settings.cfg.custom.clone();
    let state = match id.strip_prefix("c:") {
        Some(config) => {
            let Some(found) = app.previews.borrow().get(config).cloned() else {
                return;
            };
            cfg::CfgState {
                preset: None,
                custom,
                community: Some(found),
            }
        }
        None => cfg::CfgState {
            preset: (!id.is_empty()).then(|| id.clone()),
            custom,
            community: None,
        },
    };
    match cfg::write(&game, &state) {
        Ok(_) => {
            app.settings.cfg = state;
            save_settings(app);
            app.say_code("fps-written", "");
        }
        Err(e) => say_fps_error(app, e),
    }
    refresh_cfg(ui, app);
    show_notice(ui, app);
}

/// What to put in the custom lines box, only when the saved lines changed.
fn new_custom_text(shown: &mut Option<String>, custom: &[String]) -> Option<String> {
    let saved = custom.join("\n");
    (shown.as_deref() != Some(saved.as_str())).then(|| {
        *shown = Some(saved.clone());
        saved
    })
}

fn refresh_cfg(ui: &AppWindow, app: &App) {
    let state = &app.settings.cfg;
    let active = active_stop(state);
    ui.set_cfg_active(active.as_str().into());
    ui.set_home_fps_name(stop_name(&active).into());
    if let Some(saved) = new_custom_text(&mut app.custom_shown.borrow_mut(), &state.custom) {
        ui.set_custom_text(saved.into());
    }
    ui.set_custom_ignored(cfg::ignored(&state.custom).join(" · ").into());
    let steps = cfg::TIERS.len() as f32;
    let off = CfgStop {
        id: "".into(),
        label: "Off".into(),
        community: false,
        position: 0.0,
        low: false,
    };
    let stops: Vec<CfgStop> = std::iter::once(off)
        .chain(cfg::TIERS.iter().enumerate().map(|(i, t)| CfgStop {
            id: t.id.into(),
            label: t.label.into(),
            community: false,
            position: (i + 1) as f32 / steps,
            low: false,
        }))
        .chain(
            cfg::COMMUNITY
                .iter()
                .enumerate()
                .map(|(i, (id, name, _, position))| CfgStop {
                    id: format!("c:{id}").into(),
                    label: (*name).into(),
                    community: true,
                    position: *position,
                    low: i % 2 == 1,
                }),
        )
        .collect();
    ui.set_cfg_stops(fill(ui.get_cfg_stops(), stops));
    focus_stop(ui, app, &active);
    let applied = app
        .game
        .as_ref()
        .and_then(|game| std::fs::read_to_string(game.gameinfo()).ok())
        .is_some_and(|text| cfg::installed(&text));
    ui.set_cfg_applied(applied);
}

/// What to paste in Steam, and whether Steam already runs the app.
fn show_steam_line(ui: &AppWindow) {
    let roots = game::steam_roots();
    let options = steam::launch_options(&roots, &matches::accounts(&roots)).unwrap_or_default();
    ui.set_steam_ready(options.contains(steam::FLAG));
    let exe = std::env::current_exe().unwrap_or_default();
    ui.set_steam_line(steam::line(&exe, &options).into());
    ui.set_on_windows(cfg!(windows));
}

fn refresh_settings(ui: &AppWindow, app: &App) {
    let path = app
        .game
        .as_ref()
        .map(|g| g.root.clone())
        .or_else(|| app.settings.game_dir.clone())
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    ui.set_game_path(path.into());
    ui.set_game_hint(game::steam_hint().display().to_string().into());
    ui.set_sidebar_open(!app.settings.sidebar_folded);
    ui.global::<Motion>().set_reduce(app.settings.reduce_motion);
    ui.set_show_sensitive(app.settings.show_sensitive);
    ONLINE.store(app.settings.online_games, Ordering::Relaxed);
    ui.set_games_online(app.settings.online_games);
    ui.set_has_account(!matches::accounts(&game::steam_roots()).is_empty());
    ui.set_language(
        app.settings
            .language
            .clone()
            .unwrap_or_else(|| "system".into())
            .into(),
    );
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    show_build(ui, app);
}

fn current_language(settings: &config::Settings) -> String {
    settings.language.clone().unwrap_or_else(system_language)
}

fn system_language() -> String {
    let value = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()))
        .or_else(windows_locale)
        .unwrap_or_default();
    language_of(&value)
}

/// Windows does not set `LANG`: its regional format, such as "fr-FR".
#[cfg(windows)]
fn windows_locale() -> Option<String> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(r"Control Panel\International", KEY_READ)
        .ok()?
        .get_value::<String, _>("LocaleName")
        .ok()
}

#[cfg(not(windows))]
fn windows_locale() -> Option<String> {
    None
}

/// The app's language for a locale: "fr_FR.UTF-8" (Linux) or "fr-FR" (Windows).
fn language_of(locale: &str) -> String {
    let language = locale
        .split(['.', '@', '_', '-'])
        .next()
        .unwrap_or_default();
    if language.eq_ignore_ascii_case("fr") {
        "fr".into()
    } else {
        "en".into()
    }
}

fn kind_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Skin => "skin",
        Kind::Audio => "audio",
        Kind::Ui => "ui",
        Kind::Qol => "qol",
        Kind::Model => "model",
        Kind::Map => "map",
        Kind::Other => "other",
    }
}

fn kind_from_id(id: &str) -> Option<Kind> {
    Some(match id {
        "skin" => Kind::Skin,
        "audio" => Kind::Audio,
        "ui" => Kind::Ui,
        "qol" => Kind::Qol,
        "model" => Kind::Model,
        "map" => Kind::Map,
        "other" => Kind::Other,
        _ => return None,
    })
}

fn kind_rank(kind: Kind) -> u8 {
    match kind {
        Kind::Skin => 0,
        Kind::Audio => 1,
        Kind::Ui => 2,
        Kind::Qol => 3,
        Kind::Model => 4,
        Kind::Map => 5,
        _ => 6,
    }
}

/// Why the player's games are looked for.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Quiet,
    /// "Sync": say what was found.
    Asked,
    /// Deadlock just closed: say so, or how to get the game that is missing.
    Played,
}

/// The player lets the app ask deadlock-api.com for their games. Switched off
/// while it does, it stops there.
static ONLINE: AtomicBool = AtomicBool::new(false);

/// Copies what Steam has of the player's games, asks the site for the others
/// when the player wants it, and shows them. On its own thread, one look at a
/// time.
fn collect_games(ui: &AppWindow, why: Look) {
    if why == Look::Asked {
        ui.set_games_syncing(true);
    }
    static SEEN: std::sync::Mutex<Option<matches::Seen>> = std::sync::Mutex::new(None);
    // Coming back to the page is no reason to ask the site again.
    static ASKED: AtomicBool = AtomicBool::new(false);
    let weak = ui.as_weak();
    let _ = std::thread::Builder::new().spawn(move || {
        let mut seen = match SEEN.try_lock() {
            Ok(seen) => seen,
            // A look is on its way already.
            Err(std::sync::TryLockError::WouldBlock) if why == Look::Quiet => return,
            Err(_) => SEEN.lock().unwrap_or_else(|e| e.into_inner()),
        };
        let data = config::data_dir();
        let roots = game::steam_roots();
        let had = matches::load(&data).len();
        matches::collect(&roots, &data, seen.get_or_insert_default());
        let show = |games: Vec<matches::Match>| {
            on_ui(&weak, move |ui, app| set_games(ui, app, games));
        };
        let mut trouble = None;
        if ONLINE.load(Ordering::Relaxed)
            && (!ASKED.swap(true, Ordering::Relaxed) || why != Look::Quiet)
            && let Some(account) = matches::accounts(&roots).first()
        {
            show(matches::load(&data));
            trouble = online::sync(online::API, *account, &data, |done, total| {
                if done == 0 {
                    show(matches::load(&data));
                }
                on_ui(&weak, move |ui, _| {
                    ui.set_games_step(done as i32);
                    ui.set_games_steps(total as i32);
                });
                ONLINE.load(Ordering::Relaxed)
            })
            .err();
            log::line(&format!("games from the site: {trouble:?}"));
        }
        let games = matches::load(&data);
        let new = games.len().saturating_sub(had);
        if new > 0 {
            log::line(&format!("games: {new} new"));
        }
        on_ui(&weak, move |ui, app| {
            set_games(ui, app, games);
            ui.set_games_steps(0);
            app.games_new += new;
            match why {
                Look::Quiet => {}
                Look::Asked => {
                    ui.set_games_syncing(false);
                    ui.set_games_synced(new as i32);
                    if let Some(trouble) = trouble {
                        match trouble {
                            online::Trouble::Busy => app.say_error("games-busy", ""),
                            online::Trouble::Nothing => app.say_error("games-nobody", ""),
                            online::Trouble::Failed(_) => app.say_error("games-offline", ""),
                        }
                        show_notice(ui, app);
                    }
                }
                // An error on screen matters more.
                Look::Played if app.notice.as_ref().is_some_and(|n| n.error) => {}
                Look::Played => {
                    if app.games_new > 0 {
                        app.say_code("games-kept", app.games_new.to_string());
                    } else {
                        app.say_code("games-missing", "");
                        app.notice_action = Some(NoticeAction::SyncGames);
                    }
                    show_notice(ui, app);
                }
            }
        });
    });
}

fn set_games(ui: &AppWindow, app: &mut App, games: Vec<matches::Match>) {
    // Same games: the open one and the list's place stay.
    if app.games == games {
        return;
    }
    // Only their details came in: the open one is still at its place.
    let ids = |all: &[matches::Match]| all.iter().map(|m| m.id).collect::<Vec<_>>();
    let open = ui.get_game_open() && ids(&app.games) == ids(&games);
    app.games = games;
    show_games(ui, app);
    ui.set_game_open(open);
}

fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

/// A hero's shown name; the number of one the app does not know yet.
fn game_hero_name(id: u32) -> String {
    match matches::hero(id) {
        "" => format!("#{id}"),
        hero => hero_label(hero).to_string(),
    }
}

fn game_row(app: &App, m: &matches::Match) -> GameRow {
    let hero = matches::hero(m.hero);
    let date = store::day(i64::from(m.start));
    let mut parts = date.split('-').skip(1);
    GameRow {
        hero: game_hero_name(m.hero).into(),
        face: app.portraits.borrow_mut().face(app.game.as_ref(), hero),
        result: m.won.map_or(-1, i32::from),
        mode: match (m.mode, m.match_mode) {
            (4, _) => "brawl",
            (_, 3) => "bots",
            (_, 2) => "private",
            (_, 4) => "ranked",
            (0 | 1, _) => "",
            _ => "other",
        }
        .into(),
        kills: m.kills as i32,
        deaths: m.deaths as i32,
        assists: m.assists as i32,
        souls: grouped(m.souls).into(),
        minutes: (m.duration / 60) as i32,
        month: parts.next().unwrap_or_default().into(),
        day: parts.next().unwrap_or_default().into(),
        partial: m.partial,
    }
}

fn show_games(ui: &AppWindow, app: &App) {
    // shortcut: every row is drawn, so the list stops at the latest 200; a
    // ListView when players want to go further back.
    const LISTED: usize = 200;
    let latest = app.games.iter().take(LISTED);
    let rows: Vec<GameRow> = latest.map(|m| game_row(app, m)).collect();
    let results: Vec<bool> = app
        .games
        .iter()
        .filter(|m| m.real())
        .filter_map(|m| m.won)
        .collect();
    let won = results.iter().filter(|w| **w).count();
    ui.set_games_totals(GameTotals {
        games: app.games.len() as i32,
        win_rate: if results.is_empty() {
            -1
        } else {
            (won as f32 * 100.0 / results.len() as f32).round() as i32
        },
        missing: ui.get_games_totals().missing,
    });
    let heroes: Vec<GameHero> = matches::heroes(&app.games)
        .into_iter()
        .map(|h| GameHero {
            name: game_hero_name(h.hero).into(),
            face: app
                .portraits
                .borrow_mut()
                .face(app.game.as_ref(), matches::hero(h.hero)),
            games: h.games as i32,
            win_rate: h.win_rate.map_or(-1, |r| r as i32),
            kda: format!("{:.0} / {:.0} / {:.0}", h.kills, h.deaths, h.assists).into(),
        })
        .collect();
    ui.set_games_heroes(ModelRc::new(VecModel::from(heroes)));
    ui.set_games(ModelRc::new(VecModel::from(rows)));
    // The rows moved: an index picked before means another game now.
    ui.set_game_open(false);
}

fn open_game(ui: &AppWindow, app: &App, index: usize) {
    let Some(m) = app.games.get(index) else {
        return;
    };
    let stat = |code: &str, value: String| GameStat {
        code: code.into(),
        value: value.into(),
    };
    let mut stats = vec![
        stat("kda", format!("{} / {} / {}", m.kills, m.deaths, m.assists)),
        stat("souls", grouped(m.souls)),
        stat("souls-minute", grouped(m.souls_per_minute().round() as u32)),
    ];
    if !m.partial {
        stats.extend([
            stat("damage", grouped(m.damage)),
            stat("objectives", grouped(m.objective_damage)),
            stat("healing", grouped(m.healing)),
        ]);
    }
    if let Some(share) = m.accuracy() {
        stats.push(stat("accuracy", format!("{:.0} %", share * 100.0)));
    }
    stats.push(stat("last-hits", format!("{} / {}", m.last_hits, m.denies)));
    let top = m
        .points
        .iter()
        .map(|p| p.souls.max(p.others))
        .max()
        .unwrap_or(0)
        .max(1) as f32;
    let mut before = 0;
    let bars: Vec<GameBar> = m
        .points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            // The last record takes what comes after it too.
            let until = if i + 1 == m.points.len() {
                u32::MAX
            } else {
                p.t
            };
            let deaths = m
                .died
                .iter()
                .filter(|d| (i == 0 || d.t > before) && d.t <= until)
                .count();
            before = p.t;
            GameBar {
                minute: (p.t as f32 / 60.0).round() as i32,
                mine: p.souls as f32 / top,
                others: p.others as f32 / top,
                deaths: deaths as i32,
            }
        })
        .collect();
    let buys: Vec<GameBuy> = m
        .buys
        .iter()
        .filter_map(|b| {
            let (name, picture) = matches::item(b.item)?;
            Some(GameBuy {
                minute: (b.t / 60) as i32,
                name: name.into(),
                picture: app.portraits.borrow_mut().item(app.game.as_ref(), picture),
                sold: b.sold > 0,
            })
        })
        .collect();
    let mut by_hero = std::collections::BTreeMap::<u32, i32>::new();
    for d in m.died.iter().filter(|d| d.killer_hero != 0) {
        *by_hero.entry(d.killer_hero).or_default() += 1;
    }
    let mut by_hero: Vec<(u32, i32)> = by_hero.into_iter().collect();
    by_hero.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let killers: Vec<GameKiller> = by_hero
        .into_iter()
        .map(|(id, count)| {
            let hero = matches::hero(id);
            GameKiller {
                name: game_hero_name(id).into(),
                face: app.portraits.borrow_mut().face(app.game.as_ref(), hero),
                count,
            }
        })
        .collect();
    ui.set_game_killers(ModelRc::new(VecModel::from(killers)));
    let findings: Vec<GameFinding> = matches::findings(m, &app.games)
        .into_iter()
        .map(|f| GameFinding {
            code: f.code.into(),
            good: f.good,
            a: f.a.into(),
            b: f.b.into(),
        })
        .collect();
    let mut totals = ui.get_games_totals();
    totals.missing = matches::missing(m, &app.games) as i32;
    ui.set_games_totals(totals);
    ui.set_game(game_row(app, m));
    ui.set_game_stats(ModelRc::new(VecModel::from(stats)));
    ui.set_game_bars(ModelRc::new(VecModel::from(bars)));
    ui.set_game_buys(ModelRc::new(VecModel::from(buys)));
    ui.set_game_findings(ModelRc::new(VecModel::from(findings)));
    ui.set_game_open(true);
}

fn wire_games(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_set_games_online({
        let state = state.clone();
        let weak = ui.as_weak();
        move |on| {
            let mut app = state.borrow_mut();
            app.settings.online_games = on;
            save_settings(&mut app);
            ONLINE.store(on, Ordering::Relaxed);
            let ui = weak.unwrap();
            ui.set_games_online(on);
            ui.set_games_synced(-1);
            if on {
                collect_games(&ui, Look::Asked);
            }
        }
    });
    ui.on_open_stats_page({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let Some(account) = matches::accounts(&game::steam_roots()).first().copied() else {
                return;
            };
            if let Err(e) = open_url(&online::page(account)) {
                let mut app = state.borrow_mut();
                app.say_error("failed", e.to_string());
                show_notice(&weak.unwrap(), &app);
            }
        }
    });
    ui.on_games_refresh({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                collect_games(&ui, Look::Quiet);
            }
        }
    });
    ui.on_games_sync({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                collect_games(&ui, Look::Asked);
            }
        }
    });
    ui.on_open_game({
        let state = state.clone();
        let weak = ui.as_weak();
        move |index| {
            if let (Some(ui), Ok(index)) = (weak.upgrade(), usize::try_from(index)) {
                open_game(&ui, &state.borrow(), index);
            }
        }
    });
}

fn hero_label(hero: &str) -> String {
    let mut out = String::with_capacity(hero.len());
    for (index, word) in hero
        .split(['_', '-', ' '])
        .filter(|w| !w.is_empty())
        .enumerate()
    {
        if index > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn closing_waits_for_the_copy_once() {
        let mut asked = false;
        assert!(super::close_now(&mut asked, false));
        assert!(!super::close_now(&mut asked, true));
        assert!(asked);
        assert!(super::close_now(&mut asked, true));
    }

    #[test]
    fn a_quick_exit_without_mods_blames_no_mod() {
        assert!(super::suspect_mods(true, false, true));
        assert!(!super::suspect_mods(true, true, true));
    }

    #[test]
    fn home_rows_go_by_urgency_with_their_group_size() {
        use super::health::{Code, Problem};
        let p = |code| Problem {
            code,
            subject: String::new(),
            other: String::new(),
            id: String::new(),
        };
        let found = [
            p(Code::Outdated),
            p(Code::Conflict),
            p(Code::GameUntested),
            p(Code::Damaged),
        ];
        let rows = super::home_rows(&found, 2, 1);
        let got: Vec<(&str, i32, i32)> = rows
            .iter()
            .map(|r| (r.code.as_str(), r.level, r.count))
            .collect();
        assert_eq!(
            got,
            [
                ("damaged", 0, 1),
                ("game-untested", 1, 3),
                ("conflict", 1, 3),
                ("updates-choose", 1, 3),
                ("outdated", 2, 2),
                ("updates-auto", 2, 2),
            ]
        );
        assert!(rows[0].blocking && !rows[1].blocking);
    }

    #[test]
    fn open_url_only_takes_web_and_steam_links() {
        assert!(super::url_allowed("https://gamebanana.com/mods/1"));
        assert!(super::url_allowed("steam://rungameid/1422450"));
        assert!(!super::url_allowed("file:///etc/passwd"));
        assert!(!super::url_allowed("http://example.test"));
        assert!(!super::url_allowed("/home/x/log.txt"));
        assert!(!super::url_allowed("https://a.test/\nb"));
    }

    #[test]
    fn a_home_check_never_replaces_a_play_check() {
        assert!(!super::starts_check(true, false));
        assert!(super::starts_check(true, true));
        assert!(super::starts_check(false, false));
        assert!(super::starts_check(false, true));
    }

    #[test]
    fn a_home_check_dropped_for_play_is_replayed_after() {
        use super::check_decision;
        // Home while a Play check runs: dropped, replay recorded.
        assert_eq!(check_decision(true, false, false), (false, true));
        // The Play check keeps the pending replay while it finishes.
        assert_eq!(check_decision(true, true, true), (true, true));
        assert_eq!(check_decision(false, true, true), (true, true));
        // The replayed Home check starts and clears the flag.
        assert_eq!(check_decision(false, false, true), (true, false));
        // Another dropped Home while the Play check still runs keeps it.
        assert_eq!(check_decision(true, false, true), (false, true));
    }

    use super::*;

    /// Every quoted string that follows `marker` in `text`.
    fn quoted_after(text: &str, marker: &str) -> Vec<String> {
        text.split(marker)
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .map(|s| s.replace("\\\"", "\""))
            .collect()
    }

    #[test]
    fn every_ui_text_has_a_french_translation_and_every_code_a_text() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let po =
            std::fs::read_to_string(root.join("i18n/fr/LC_MESSAGES/cursed-apple-mod.po")).unwrap();
        let ids = quoted_after(&po, "\nmsgid \"");
        let mut slint = String::new();
        for entry in std::fs::read_dir(root.join("ui")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "slint") {
                slint += &std::fs::read_to_string(path).unwrap();
            }
        }
        for text in quoted_after(&slint, "@tr(\"") {
            assert!(ids.contains(&text), "no French for {text:?}");
        }
        let app = std::fs::read_to_string(root.join("ui/app.slint")).unwrap();
        let known = quoted_after(&app, "code == \"");
        let mut rust = String::new();
        for file in [
            "src/main.rs",
            "src/store.rs",
            "src/store/downloads.rs",
            "src/store/page.rs",
            "src/store/sheet.rs",
        ] {
            rust += &std::fs::read_to_string(root.join(file)).unwrap();
        }
        for marker in [
            "say_code(\"",
            "say_error(\"",
            "say_restore(\"",
            "Notice::info(\"",
            "Notice::error(\"",
            "onboarding_status(&ui, \"",
            "onboarding_status(ui, \"",
            "share_status(ui, true, \"",
            "share_status(ui, false, \"",
        ] {
            for code in quoted_after(&rust, marker) {
                assert!(
                    code.is_empty() || known.contains(&code),
                    "code {code:?} has no text in ui/app.slint"
                );
            }
        }
    }

    #[test]
    fn version_and_help_are_plain_cli_answers() {
        let version = cli_text(Some("--version")).unwrap();
        assert_eq!(
            version,
            format!("cursed-apple-mod {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(cli_text(Some("-V")), Some(version));
        let help = cli_text(Some("--help")).unwrap();
        assert!(help.contains("--version"));
        assert!(help.contains("cursed-apple-mod:https://gamebanana.com/mmdl/"));
        assert_eq!(cli_text(Some("-h")), Some(help));
        assert_eq!(cli_text(None), None);
        assert_eq!(
            cli_text(Some("cursed-apple-mod:https://gamebanana.com/mmdl/1,Mod,2")),
            None
        );
    }

    fn installed(id: &str, kind: Kind, hero: Option<&str>, enabled: bool) -> InstalledMod {
        InstalledMod {
            id: id.into(),
            name: id.into(),
            kind,
            hero: hero.map(str::to_string),
            source: library::Source::Local,
            vpks: Vec::new(),
            enabled,
            order: 0,
            image: None,
            sensitive: None,
            off_since: None,
        }
    }

    #[test]
    fn lib_filters() {
        let mods = [
            installed("haze-on", Kind::Skin, Some("haze"), true),
            installed("haze-off", Kind::Audio, Some("haze"), false),
            installed("geist", Kind::Skin, Some("Lady Geist"), true),
            installed("hud", Kind::Ui, None, true),
        ];
        let all: Vec<&InstalledMod> = mods.iter().collect();
        let ids = |hero: &str, kind: &str, status: &str| -> Vec<&str> {
            let view = LibView {
                hero: hero.into(),
                kind: kind.into(),
                status: status.into(),
                query: String::new(),
            };
            lib_rows(&all, &view, |m| m.id == "hud")
                .iter()
                .map(|m| m.id.as_str())
                .collect()
        };
        assert_eq!(ids("", "", "").len(), 4);
        assert_eq!(ids("haze", "", ""), ["haze-on", "haze-off"]);
        assert_eq!(ids("haze", "skin", ""), ["haze-on"]);
        assert_eq!(ids("haze", "", "off"), ["haze-off"]);
        assert_eq!(ids("lady geist", "", "on"), ["geist"]);
        assert_eq!(ids("misc", "", ""), ["hud"]);
        assert_eq!(ids("", "", "check"), ["hud"]);
        assert_eq!(ids("", "skin", "on"), ["haze-on", "geist"]);
    }

    #[test]
    fn search_matches() {
        let mut yamato = installed("gb-1", Kind::Skin, Some("yamato"), true);
        yamato.name = "Yamato remodel".into();
        let mut haze = installed("gb-2", Kind::Skin, Some("haze"), true);
        haze.name = "Red coat".into();
        let mut audio = installed("gb-3", Kind::Audio, Some("haze"), true);
        audio.name = "Combat music".into();
        let mut accent = installed("gb-4", Kind::Model, None, false);
        accent.name = "Modèle exclusif".into();

        assert!(matches(&yamato, "yam"));
        assert!(matches(&haze, "haze"));
        assert!(matches(&audio, "haze"));
        assert!(!matches(&yamato, "haze"));
        assert!(matches(&haze, "skin"));
        assert!(!matches(&haze, "audio"));
        assert!(matches(&audio, "audio"));
        assert!(matches(&accent, "modele"));
        for m in [&yamato, &haze, &audio, &accent] {
            assert!(matches(m, ""));
            assert!(matches(m, "   "));
        }
    }

    #[test]
    fn language_follows_linux_and_windows_locales() {
        for french in ["fr", "fr_FR.UTF-8", "fr-FR", "fr-CA", "FR_be@euro"] {
            assert_eq!(language_of(french), "fr", "{french}");
        }
        for other in ["", "C.UTF-8", "en-US", "de_DE.UTF-8", "fro-FR"] {
            assert_eq!(language_of(other), "en", "{other}");
        }
    }

    #[test]
    fn a_shared_mod_never_brings_every_file_of_its_page() {
        let file = |id| gamebanana::GbFile {
            id,
            name: String::new(),
            size: 0,
            url: String::new(),
            md5: String::new(),
            added: 0,
        };
        let ids = |wanted: &[u64], page: &[gamebanana::GbFile]| -> Vec<u64> {
            shared_files(wanted, page).iter().map(|f| f.id).collect()
        };
        let page = [file(1), file(2), file(3)];
        assert_eq!(ids(&[2], &page), [2]);
        assert_eq!(ids(&[1, 3], &page), [1, 3]);
        // Unknown (taken over from DMM) or replaced since: the player picks.
        assert!(ids(&[], &page).is_empty());
        assert!(ids(&[9], &page).is_empty());
        // Only one: no doubt.
        assert_eq!(ids(&[], &page[..1]), [1]);
        assert_eq!(ids(&[9], &page[..1]), [1]);
    }

    #[test]
    fn import_fps_only_when_present_and_confirmed() {
        let with_fps = cfg::CfgState {
            preset: Some("lean".into()),
            ..Default::default()
        };
        assert!(!import_should_apply_cfg(&cfg::CfgState::default(), true));
        assert!(!import_should_apply_cfg(&with_fps, false));
        assert!(import_should_apply_cfg(&with_fps, true));
    }

    #[test]
    fn empty_shares_are_not_imported_and_refusals_map_to_codes() {
        use share::ParseError::*;
        let mut file = share::ShareFile {
            format: share::FORMAT.into(),
            version: share::VERSION,
            mods: vec![],
            cfg: cfg::CfgState::default(),
        };
        assert!(import_is_empty(&file));
        file.cfg.custom = vec!["fps_max 144".into()];
        assert!(!import_is_empty(&file));
        for (e, code) in [
            (TooBig, "share-too-big"),
            (TooManyMods, "share-too-many-mods"),
            (TooManyFiles, "share-too-many-files"),
            (Newer, "share-too-new"),
            (Invalid("x".into()), "share-invalid"),
        ] {
            assert_eq!(share_refusal(&e), code);
        }
    }

    #[test]
    fn custom_box_is_only_replaced_when_the_saved_lines_change() {
        let mut shown = None;
        let lines = ["fps_max 240".to_string()];
        assert_eq!(
            new_custom_text(&mut shown, &lines).as_deref(),
            Some("fps_max 240")
        );
        // Apply or a failed save: nothing saved changed, typing stays.
        assert_eq!(new_custom_text(&mut shown, &lines), None);
        assert_eq!(new_custom_text(&mut shown, &[]).as_deref(), Some(""));
    }

    #[test]
    fn errors_become_texts_the_player_can_read() {
        assert_eq!(failure_code(game::RUNNING), "game-running");
        assert_eq!(failure_code(library::NO_SLOT), "slots-full");
        assert_eq!(failure_code("Permission denied (os error 13)"), "failed");
    }

    #[test]
    fn import_profile_names() {
        assert_eq!(
            import_profile_name(Path::new("/x/max.cursed"), false),
            "max's setup"
        );
        assert_eq!(
            import_profile_name(Path::new("/x/max.cursed"), true),
            "Config de max"
        );
        assert_eq!(
            import_profile_name(Path::new("/x/fun setup.cursed"), true),
            "Config de fun setup"
        );
        let tmp = tempfile::tempdir().unwrap();
        let mut lib = Library::load(tmp.path()).unwrap();
        let first = lib.unique_name(&import_profile_name(Path::new("/x/max.cursed"), true));
        assert_eq!(first, "Config de max");
        let index = lib.create_profile_with(&first, Vec::new()).unwrap();
        assert_eq!(lib.profiles()[index].name, "Config de max");
        let second = lib.unique_name(&import_profile_name(Path::new("/x/max.cursed"), true));
        assert_eq!(second, "Config de max (2)");
    }

    fn fake_game(tmp: &tempfile::TempDir) -> crate::game::GamePaths {
        let game = crate::game::GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.addons()).unwrap();
        game
    }

    fn vpk_file(dir: &Path, name: &str, body: &[u8]) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, crate::vpk::build(&[("sounds/test.vsnd_c", body)])).unwrap();
        path
    }

    fn write_fixture(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn unreadable_library_with_backup_offers_restore_and_restores_it() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let game = fake_game(&tmp);
        let incoming = tmp.path().join("incoming");
        let source = vpk_file(&incoming, "a.vpk", b"ours");

        let mut lib = Library::load(&data).unwrap();
        let id = lib
            .add("A", Kind::Audio, None, library::Source::Local, vec![source])
            .unwrap();
        lib.set_enabled(&id, true, &game).unwrap();
        lib.save().unwrap();
        assert!(Library::backup_readable(&data));
        let foreign = crate::vpk::build(&[("sounds/foreign.vsnd_c", b"foreign")]);
        std::fs::write(game.addons().join("pak09_dir.vpk"), &foreign).unwrap();
        std::fs::write(data.join("library.json"), b"{broken").unwrap();

        let mut notice = None;
        let loaded = load_launch_library(&data, &mut notice);
        assert!(loaded.offer_backup);
        assert!(!loaded.rebuilt);
        assert!(loaded.lib.mods.is_empty());
        assert_eq!(
            notice.as_ref().map(|n| (n.code, n.error)),
            Some(("library-reset", true))
        );
        assert_eq!(
            std::fs::read(data.join("library.json")).unwrap(),
            b"{broken"
        );
        assert!(Library::backup_readable(&data));

        // Closing at the panel and launching again keeps offering the choice.
        let mut notice = None;
        let again = load_launch_library(&data, &mut notice);
        assert!(again.offer_backup);
        assert!(again.lib.mods.is_empty());
        assert_eq!(
            std::fs::read(data.join("library.json")).unwrap(),
            b"{broken"
        );

        let mut restored = restore_backup_library(&data).unwrap();
        assert_eq!(restored.mods.len(), 1);
        assert_eq!(restored.mods[0].id, id);
        assert!(restored.mods[0].enabled);
        let pending = settle_chosen_library(&mut restored, Some(&game), Ok(())).unwrap();
        assert!(!pending);
        assert!(restored.synced(&game));
        assert_eq!(
            std::fs::read(game.addons().join("pak09_dir.vpk")).unwrap(),
            foreign
        );
        let saved = Library::load(&data).unwrap();
        assert_eq!(saved.mods.len(), 1);
        assert!(saved.mods[0].enabled);
        assert!(Library::backup_readable(&data));
    }

    #[test]
    fn missing_library_with_a_previous_copy_still_offers_recovery() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let incoming = tmp.path().join("incoming");

        // A readable `.bak` with no current `library.json` is not a first run.
        let mut lib = Library::load(&data).unwrap();
        let id = lib
            .add(
                "A",
                Kind::Audio,
                None,
                library::Source::Local,
                vec![vpk_file(&incoming, "a.vpk", b"ours")],
            )
            .unwrap();
        lib.save().unwrap();
        assert!(Library::backup_readable(&data));
        std::fs::remove_file(data.join("library.json")).unwrap();
        let mut notice = None;
        let loaded = load_launch_library(&data, &mut notice);
        assert!(loaded.offer_backup);
        assert!(loaded.lib.mods.is_empty());
        assert_eq!(notice.as_ref().map(|n| n.code), Some("library-reset"));

        // A file quarantined by an older build is also not a first run.
        let data2 = tmp.path().join("data2");
        std::fs::create_dir_all(&data2).unwrap();
        std::fs::write(data2.join("library.json.corrupt-1"), b"{broken").unwrap();
        let mut notice = None;
        let loaded = load_launch_library(&data2, &mut notice);
        assert!(!loaded.offer_backup);
        assert!(loaded.rebuilt);
        assert!(loaded.lib.mods.is_empty());
        assert_eq!(notice.as_ref().map(|n| n.code), Some("library-reset"));
        assert!(data.join("store").join(&id).is_dir());
    }

    #[test]
    fn reinstalling_after_start_empty_preserves_the_old_store_files() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let game = fake_game(&tmp);
        let incoming = tmp.path().join("incoming");
        let source = |file_ids: Vec<u64>, version: i64| library::Source::GameBanana {
            mod_id: 42,
            file_ids,
            version,
        };

        let mut lib = Library::load(&data).unwrap();
        let id = lib
            .add(
                "A",
                Kind::Audio,
                None,
                source(vec![1], 1),
                vec![vpk_file(&incoming, "a.vpk", b"old")],
            )
            .unwrap();
        assert_eq!(id, "gb-42");
        let old_bytes = std::fs::read(data.join("store/gb-42/a.vpk")).unwrap();

        let mut empty = start_empty_library_at(&data).unwrap();
        assert!(empty.mods.is_empty());
        assert!(data.join("store/gb-42/a.vpk").is_file());

        let again = empty
            .add(
                "A2",
                Kind::Audio,
                None,
                source(vec![2], 2),
                vec![vpk_file(&incoming, "b.vpk", b"new")],
            )
            .unwrap();
        assert_eq!(again, "gb-42");
        assert_eq!(
            std::fs::read(data.join("store/gb-42/b.vpk")).unwrap(),
            crate::vpk::build(&[("sounds/test.vsnd_c", b"new")])
        );
        let trash = empty.trash();
        assert_eq!(trash.len(), 1);
        assert_eq!(trash[0].id, "gb-42");
        assert_eq!(
            std::fs::read(data.join("trash/gb-42/a.vpk")).unwrap(),
            old_bytes
        );
        let refused = empty.restore("gb-42", &game).unwrap_err();
        assert_eq!(refused.kind(), std::io::ErrorKind::AlreadyExists);
    }

    #[test]
    fn unreadable_library_without_backup_rebuilds_from_store_and_cleans_old_paks() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let game = fake_game(&tmp);
        let incoming = tmp.path().join("incoming");
        let source = vpk_file(&incoming, "a.vpk", b"ours");

        let mut lib = Library::load(&data).unwrap();
        let id = lib
            .add("A", Kind::Audio, None, library::Source::Local, vec![source])
            .unwrap();
        lib.set_enabled(&id, true, &game).unwrap();
        let stored = lib.mods[0].vpks[0].stored.clone();
        let stored_bytes = std::fs::read(&stored).unwrap();
        std::fs::write(data.join("library.json.bak"), b"bad backup").unwrap();
        let foreign = crate::vpk::build(&[("sounds/foreign.vsnd_c", b"foreign")]);
        std::fs::write(game.addons().join("pak09_dir.vpk"), &foreign).unwrap();
        std::fs::write(game.addons().join("pak02_dir.vpk"), &stored_bytes).unwrap();
        std::fs::write(data.join("library.json"), b"{broken").unwrap();

        let mut notice = None;
        let loaded = load_launch_library(&data, &mut notice);
        assert!(!loaded.offer_backup);
        assert!(loaded.rebuilt);
        assert_eq!(loaded.lib.mods.len(), 1);
        assert_eq!(loaded.lib.mods[0].id, id);
        assert!(!loaded.lib.mods[0].enabled);
        assert_eq!(notice.as_ref().map(|n| n.code), Some("library-reset"));

        let mut lib = loaded.lib;
        let pending = settle_chosen_library(&mut lib, Some(&game), Ok(())).unwrap();
        assert!(!pending);
        assert!(!game.addons().join("pak01_dir.vpk").exists());
        assert!(!game.addons().join("pak02_dir.vpk").exists());
        assert_eq!(
            std::fs::read(game.addons().join("pak09_dir.vpk")).unwrap(),
            foreign
        );
        assert_eq!(std::fs::read(&stored).unwrap(), stored_bytes);
        let saved = Library::load(&data).unwrap();
        assert_eq!(saved.mods.len(), 1);
        assert!(!saved.mods[0].enabled);
    }

    #[test]
    fn starting_empty_keeps_store_files_and_takes_old_paks_out() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let game = fake_game(&tmp);
        let incoming = tmp.path().join("incoming");
        let source = vpk_file(&incoming, "a.vpk", b"ours");

        let mut lib = Library::load(&data).unwrap();
        let id = lib
            .add("A", Kind::Audio, None, library::Source::Local, vec![source])
            .unwrap();
        lib.set_enabled(&id, true, &game).unwrap();
        let trashed = lib
            .add(
                "B",
                Kind::Audio,
                None,
                library::Source::Local,
                vec![vpk_file(&incoming, "b.vpk", b"trash")],
            )
            .unwrap();
        lib.remove(&trashed, &game).unwrap();
        lib.save().unwrap();

        let stored = data.join("store").join(&id).join("a.vpk");
        let stored_bytes = std::fs::read(&stored).unwrap();
        let foreign = crate::vpk::build(&[("sounds/foreign.vsnd_c", b"foreign")]);
        std::fs::write(game.addons().join("pak09_dir.vpk"), &foreign).unwrap();
        std::fs::write(data.join("library.json"), b"{broken").unwrap();

        let mut notice = None;
        let loaded = load_launch_library(&data, &mut notice);
        assert!(loaded.offer_backup);
        let mut empty = start_empty_library_at(&data).unwrap();
        assert!(empty.mods.is_empty());
        assert!(stored.is_file());
        assert!(data.join("trash").join(&trashed).is_dir());
        let pending = settle_chosen_library(&mut empty, Some(&game), Ok(())).unwrap();
        assert!(!pending);
        assert!(!game.addons().join("pak01_dir.vpk").exists());
        assert_eq!(
            std::fs::read(game.addons().join("pak09_dir.vpk")).unwrap(),
            foreign
        );
        assert_eq!(std::fs::read(&stored).unwrap(), stored_bytes);
        assert!(Library::backup_readable(&data));
        assert!(Library::load(&data).unwrap().mods.is_empty());
    }

    #[test]
    fn chosen_library_cleanup_waits_for_a_busy_game() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let game = fake_game(&tmp);
        let stored = vpk_file(&data.join("store").join("local-1"), "a.vpk", b"ours");
        let bytes = std::fs::read(&stored).unwrap();
        std::fs::write(game.addons().join("pak01_dir.vpk"), &bytes).unwrap();
        let foreign = crate::vpk::build(&[("sounds/foreign.vsnd_c", b"foreign")]);
        std::fs::write(game.addons().join("pak09_dir.vpk"), &foreign).unwrap();
        let mut lib = Library::new(&data);

        let busy = Err(std::io::Error::new(
            std::io::ErrorKind::ResourceBusy,
            "game running",
        ));
        assert!(settle_chosen_library(&mut lib, Some(&game), busy).unwrap());
        assert!(game.addons().join("pak01_dir.vpk").exists());

        let failed = settle_chosen_library(
            &mut lib,
            Some(&game),
            Err(std::io::Error::other("cannot check")),
        );
        assert!(failed.is_err());
        assert!(game.addons().join("pak01_dir.vpk").exists());

        assert!(!settle_chosen_library(&mut lib, Some(&game), Ok(())).unwrap());
        assert!(!game.addons().join("pak01_dir.vpk").exists());
        assert_eq!(
            std::fs::read(game.addons().join("pak09_dir.vpk")).unwrap(),
            foreign
        );
        assert!(!settle_chosen_library(&mut lib, None, Ok(())).unwrap());
    }

    #[test]
    fn launch_sweep_removes_only_our_leftovers() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = tmp.path().join("cache");
        let data = tmp.path().join("data");
        let exe = tmp.path().join("bin").join("cursed-apple-mod");

        let mut ours = Vec::new();
        for (path, bytes) in [
            (cache.join("downloads/123-0/vpks/a.vpk"), &b"download"[..]),
            (cache.join("import/42/vpks/b.vpk"), &b"import"[..]),
            (cache.join("import/My Mod.vpk"), &b"local import"[..]),
            (cache.join("configs/123.7z"), &b"config"[..]),
            (cache.join("configs/456.part"), &b"part"[..]),
            (data.join("library.json.tmp"), &b"index"[..]),
            (data.join("settings.json.tmp"), &b"settings"[..]),
            (cache.join("news.json.tmp"), &b"news"[..]),
            (data.join("store/local-1.add.json.tmp"), &b"journal"[..]),
            (data.join("store/local-1.update.json.tmp"), &b"journal"[..]),
            (data.join("trash/local-1/entry.json.tmp"), &b"entry"[..]),
            (data.join("trash/local-1/.removing.tmp"), &b"marker"[..]),
            (data.join("trash/local-1/.restoring.tmp"), &b"marker"[..]),
            (
                PathBuf::from(format!("{}.new", exe.display())),
                &b"update"[..],
            ),
            (
                PathBuf::from(format!("{}.new.part", exe.display())),
                &b"update part"[..],
            ),
        ] {
            write_fixture(&path, bytes);
            ours.push(path);
        }
        let mut keep = Vec::new();
        for (path, bytes) in [
            (cache.join("downloads/notes.txt"), &b"notes"[..]),
            (cache.join("downloads/not-digits-0/keep"), &b"foreign"[..]),
            (cache.join("import/readme.txt"), &b"notes"[..]),
            (cache.join("configs/notes.txt"), &b"notes"[..]),
            (data.join("store/local-1.add.json"), &b"real journal"[..]),
            (data.join("store/keep.txt"), &b"keep"[..]),
            (data.join("trash/local-1/entry.json"), &b"entry"[..]),
            (data.join("trash/local-1/a.vpk"), &b"payload"[..]),
            (exe.clone(), &b"binary"[..]),
            (
                PathBuf::from(format!("{}.bak", exe.display())),
                &b"old binary"[..],
            ),
        ] {
            write_fixture(&path, bytes);
            keep.push(path);
        }

        sweep_launch_leftovers(&cache, &data, Some(&exe));
        for path in &ours {
            assert!(!path.exists(), "leftover kept: {}", path.display());
        }
        for path in &keep {
            assert!(path.exists(), "foreign file removed: {}", path.display());
        }
        assert!(!cache.join("downloads/123-0").exists());
        assert!(!cache.join("import/42").exists());
    }

    #[test]
    fn game_leftover_sweep_only_removes_our_tmp_names() {
        let tmp = tempfile::tempdir().unwrap();
        let game = fake_game(&tmp);
        let mut ours = Vec::new();
        for path in [
            game.root.join("gameinfo.gi.tmp"),
            game.root.join("gameinfo.gi.cursed-backup.tmp"),
            game.root.join("gameinfo.gi.cursed-backup-build.tmp"),
            game.addons().join("pak01_dir.vpk.tmp"),
        ] {
            write_fixture(&path, b"tmp");
            ours.push(path);
        }
        let mut keep = Vec::new();
        for path in [
            game.root.join("gameinfo.gi"),
            game.root.join("gameinfo.gi.bak"),
            game.addons().join("pak01_dir.vpk"),
            game.addons().join("pak1_dir.vpk.tmp"),
            game.addons().join("pakXX_dir.vpk.tmp"),
            game.addons().join("notes.tmp"),
        ] {
            write_fixture(&path, b"keep");
            keep.push(path);
        }

        sweep_game_leftovers(&game);
        for path in ours {
            assert!(!path.exists(), "leftover kept: {}", path.display());
        }
        for path in keep {
            assert!(path.exists(), "foreign file removed: {}", path.display());
        }
    }

    #[test]
    fn broken_library_panel_offers_both_choices() {
        let app = include_str!("../ui/app.slint");
        assert!(app.contains("if root.library-broken"));
        assert!(app.contains("@tr(\"Start empty\")"));
        assert!(app.contains("@tr(\"Restore my last list\")"));
        assert!(app.contains("root.start-empty-library();"));
        assert!(app.contains("root.restore-library();"));
    }

    /// Real network and game file, read only: every published config parses.
    #[test]
    #[ignore = "needs network and a Deadlock install"]
    fn every_community_config_downloads() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let tmp = tempfile::tempdir().unwrap();
        for (id, ..) in crate::cfg::COMMUNITY {
            let found = super::fetch_community(id, &game, tmp.path());
            let count = found.map(|c| c.entries.len());
            println!("{id}: {count:?}");
            assert!(count.is_ok_and(|n| n > 5), "{id}");
        }
    }
}

#[cfg(test)]
mod ui_tests;
