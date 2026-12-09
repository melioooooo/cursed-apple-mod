slint::include_modules!();

mod archive;
mod assets;
mod cfg;
mod classify;
mod config;
#[allow(dead_code)] // wired into onboarding in Task 14
mod dmm;
mod game;
mod gamebanana;
mod gameinfo;
mod images;
mod library;
#[allow(dead_code)] // wired into the share screen in Task 14
mod share;
mod store;
#[allow(dead_code)] // used by library and archive
mod vpk;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use slint::{ModelRc, VecModel};

use classify::Kind;
use library::{InstalledMod, Library};

struct App {
    data: PathBuf,
    cache: PathBuf,
    settings: config::Settings,
    game: Option<game::GamePaths>,
    lib: Library,
    notice: Option<(String, bool)>,
    store: store::StoreState,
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

fn main() -> Result<(), slint::PlatformError> {
    // Software renderer by default (low RAM); SLINT_BACKEND=winit-femtovg opts into GPU.
    if std::env::var_os("SLINT_BACKEND").is_none() {
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .renderer_name("software".into())
            .select()?;
    }

    let data = config::data_dir();
    let cache = config::cache_dir();

    let mut notice = None;
    let settings = match config::Settings::load(&data) {
        Ok(Some(settings)) => settings,
        Ok(None) => config::Settings::default(),
        Err(e) => {
            notice = Some((
                format!("Settings could not be read, using defaults: {e}"),
                true,
            ));
            config::Settings::default()
        }
    };

    let (game, game_notice) = resolve_game(&settings);
    if game_notice.is_some() {
        notice = game_notice;
    }

    let mut lib = match Library::load(&data) {
        Ok(lib) => lib,
        Err(e) => {
            notice = Some((format!("Library could not be read: {e}"), true));
            Library::new(&data)
        }
    };

    // Deadlock updates and other managers may rewrite gameinfo.gi: repair at
    // every launch, and re-place our paks if a slot was removed.
    if let Some(game) = &game
        && let Err(e) = lib.sync(game)
    {
        notice = Some((format!("Could not update the addons folder: {e}"), true));
    }
    // Same for the FPS convars: a game update drops them from gameinfo.gi.
    if let Some(game) = &game
        && settings.cfg != cfg::CfgState::default()
        && let Err(e) = cfg::write(game, &settings.cfg)
    {
        notice = Some((format!("Could not write the FPS settings: {e}"), true));
    }

    let app = App {
        data,
        cache,
        settings,
        game,
        lib,
        notice,
        store: Default::default(),
    };
    let language = app
        .settings
        .language
        .clone()
        .unwrap_or_else(system_language);
    let _ = slint::select_bundled_translation(&language);

    // Fonts come from the real install even when CURSED_GAME_DIR points at a fake one.
    if let Some(fonts_from) = app
        .game
        .as_ref()
        .filter(|g| !assets::font_files(g).is_empty())
        .cloned()
        .or_else(game::discover)
    {
        assets::register_fonts(&fonts_from);
    }

    let ui = AppWindow::new()?;
    // Dev aid for screenshots: open on a given page (0 Store … 4 Settings).
    if let Some(page) = std::env::var("CURSED_PAGE")
        .ok()
        .and_then(|p| p.parse().ok())
    {
        ui.set_page(page);
    }
    refresh_all(&ui, &app);

    let state = Rc::new(RefCell::new(app));
    STATE.with(|s| s.set(state.clone()).ok());
    wire(&ui, &state);
    store::wire(&ui, &state);
    store::start(&ui, &mut state.borrow_mut());

    ui.run()
}

fn resolve_game(settings: &config::Settings) -> (Option<game::GamePaths>, Option<(String, bool)>) {
    if let Some(dir) = std::env::var_os("CURSED_GAME_DIR") {
        let path = PathBuf::from(dir);
        return match game::validate(&path) {
            Some(found) => (Some(found), None),
            None => (
                None,
                Some((
                    format!(
                        "CURSED_GAME_DIR is not a Deadlock folder: {}",
                        path.display()
                    ),
                    true,
                )),
            ),
        };
    }
    if let Some(found) = settings.game() {
        return (Some(found), None);
    }
    match game::discover() {
        Some(found) => (Some(found), None),
        None => (
            None,
            Some((
                "Deadlock was not found. Set the game folder in Settings.".into(),
                false,
            )),
        ),
    }
}

fn wire(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_toggle({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let mut app = state.borrow_mut();
            app.notice = None;
            let id = id.to_string();
            let Some(game) = app.game.clone() else {
                app.notice = Some(("Set the Deadlock folder in Settings first.".into(), true));
                return show_library(&weak, &app);
            };
            let enabled = app
                .lib
                .mods
                .iter()
                .find(|m| m.id == id)
                .is_some_and(|m| m.enabled);
            if let Err(e) = app.lib.set_enabled(&id, !enabled, &game) {
                app.notice = Some((e.to_string(), true));
            }
            show_library(&weak, &app);
        }
    });

    ui.on_remove({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let mut app = state.borrow_mut();
            app.notice = None;
            let id = id.to_string();
            let Some(game) = app.game.clone() else {
                app.notice = Some(("Set the Deadlock folder in Settings first.".into(), true));
                return show_library(&weak, &app);
            };
            if let Err(e) = app.lib.remove(&id, &game) {
                app.notice = Some((e.to_string(), true));
            }
            show_library(&weak, &app);
        }
    });

    ui.on_set_kind({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id, kind| {
            let mut app = state.borrow_mut();
            app.notice = None;
            let Some(kind) = kind_from_id(&kind) else {
                app.notice = Some(("Unknown mod type.".into(), true));
                return show_library(&weak, &app);
            };
            if let Err(e) = app.lib.set_kind(&id, kind) {
                app.notice = Some((e.to_string(), true));
            }
            show_library(&weak, &app);
        }
    });

    ui.on_select_preset({
        let state = state.clone();
        let weak = ui.as_weak();
        move |id| {
            let mut app = state.borrow_mut();
            app.settings.cfg.preset = if id.is_empty() {
                None
            } else {
                Some(id.to_string())
            };
            if let Some(ui) = weak.upgrade() {
                ui.set_cfg_preset(id);
            }
        }
    });

    ui.on_apply_cfg({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            app.notice = None;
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
            };
            match &app.game {
                Some(game) => match cfg::write(game, &cfg_state) {
                    Ok(_) => {
                        app.settings.cfg = cfg_state;
                        app.notice = Some((
                            "FPS settings written to gameinfo.gi. Active from the next launch."
                                .into(),
                            false,
                        ));
                        save_settings(&mut app);
                    }
                    Err(e) => {
                        app.notice = Some((format!("Could not write gameinfo.gi: {e}"), true))
                    }
                },
                None => {
                    app.notice = Some(("Set the Deadlock folder in Settings first.".into(), true))
                }
            }
            ui.set_custom_text(custom.join("\n").into());
            refresh_cfg(&ui, &app);
            show_notice(&ui, &app);
        }
    });

    ui.on_apply_game_path({
        let state = state.clone();
        let weak = ui.as_weak();
        move |path| {
            let mut app = state.borrow_mut();
            app.notice = None;
            let input = path.trim().to_string();
            let selected = if input.is_empty() {
                game::discover()
            } else {
                game::validate(Path::new(&input))
            };
            match selected {
                Some(found) => switch_game(&mut app, found),
                None if input.is_empty() => {
                    app.notice = Some((
                        "Steam libraries were checked, no Deadlock install found. Set the path manually.".into(),
                        true,
                    ));
                }
                None => {
                    app.notice = Some((
                        format!("No Deadlock install found at {input:?} — try the folder containing game/citadel."),
                        true,
                    ));
                }
            }
            save_settings(&mut app);
            show_settings(&weak, &app);
        }
    });

    ui.on_detect_game({
        let state = state.clone();
        let weak = ui.as_weak();
        move || {
            let mut app = state.borrow_mut();
            app.notice = None;
            match game::discover() {
                Some(found) => switch_game(&mut app, found),
                None => {
                    app.notice = Some((
                        "Steam libraries were checked, no Deadlock install found. Set the path manually.".into(),
                        true,
                    ));
                }
            }
            save_settings(&mut app);
            show_settings(&weak, &app);
        }
    });

    ui.on_set_language({
        let state = state.clone();
        let weak = ui.as_weak();
        move |lang| {
            let mut app = state.borrow_mut();
            app.notice = None;
            let lang = lang.to_string();
            app.settings.language = if lang == "system" {
                None
            } else {
                Some(lang.clone())
            };
            let selected = app
                .settings
                .language
                .clone()
                .unwrap_or_else(system_language);
            let _ = slint::select_bundled_translation(&selected);
            save_settings(&mut app);
            show_settings(&weak, &app);
        }
    });
}

fn switch_game(app: &mut App, found: game::GamePaths) {
    if app.game.as_ref().map(|g| g.root.clone()) != Some(found.root.clone()) {
        // Recorded slots belong to the previous install: never delete files
        // in the new one based on the old map.
        app.lib.clear_slots();
    }
    app.settings.game_dir = Some(found.root.clone());
    app.game = Some(found);
    if let Some(game) = &app.game
        && let Err(e) = app.lib.sync(game)
    {
        app.notice = Some((format!("Could not update the addons folder: {e}"), true));
    }
}

fn save_settings(app: &mut App) {
    if let Err(e) = app.settings.save(&app.data) {
        app.notice = Some((format!("Could not save settings: {e}"), true));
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

fn show_notice(ui: &AppWindow, app: &App) {
    let (text, error) = app.notice.clone().unwrap_or_default();
    ui.set_notice(text.into());
    ui.set_notice_error(error);
}

fn refresh_all(ui: &AppWindow, app: &App) {
    refresh_library(ui, app);
    refresh_cfg(ui, app);
    refresh_settings(ui, app);
    show_notice(ui, app);
}

fn refresh_library(ui: &AppWindow, app: &App) {
    let mut conflict_lines: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let names: BTreeMap<&str, &str> = app
        .lib
        .mods
        .iter()
        .map(|m| (m.id.as_str(), m.name.as_str()))
        .collect();
    for conflict in app.lib.conflicts() {
        let winner = names
            .get(conflict.winner.as_str())
            .copied()
            .unwrap_or(conflict.winner.as_str());
        let losers: Vec<&str> = conflict
            .losers
            .iter()
            .map(|id| names.get(id.as_str()).copied().unwrap_or(id.as_str()))
            .collect();
        conflict_lines
            .entry(conflict.winner.clone())
            .or_default()
            .push(format!("Wins {} over {}", conflict.path, losers.join(", ")));
        for loser in &conflict.losers {
            conflict_lines
                .entry(loser.clone())
                .or_default()
                .push(format!("Overridden by {winner} for {}", conflict.path));
        }
    }

    let mut rows: Vec<ModRow> = Vec::new();
    let mut skins: BTreeMap<String, Vec<&InstalledMod>> = BTreeMap::new();
    let mut others: BTreeMap<u8, Vec<&InstalledMod>> = BTreeMap::new();
    for installed in &app.lib.mods {
        if installed.kind == Kind::Skin {
            skins
                .entry(installed.hero.clone().unwrap_or_default())
                .or_default()
                .push(installed);
        } else {
            others
                .entry(kind_rank(installed.kind))
                .or_default()
                .push(installed);
        }
    }

    for (hero, mut mods) in skins {
        mods.sort_by(|a, b| (a.order, &a.name).cmp(&(b.order, &b.name)));
        let hero = if hero.is_empty() {
            "Other".to_string()
        } else {
            hero_label(&hero)
        };
        rows.push(section_row(format!("SKINS · {hero}").as_str()));
        rows.extend(
            mods.into_iter()
                .map(|m| mod_row(m, &conflict_lines, &app.store.updates)),
        );
    }

    for mut mods in others.into_values() {
        mods.sort_by(|a, b| (a.order, &a.name).cmp(&(b.order, &b.name)));
        rows.push(section_row(kind_title(mods[0].kind)));
        rows.extend(
            mods.into_iter()
                .map(|m| mod_row(m, &conflict_lines, &app.store.updates)),
        );
    }

    ui.set_mods(ModelRc::new(VecModel::from(rows)));
    ui.set_has_game(app.game.is_some());
}

fn section_row(title: &str) -> ModRow {
    ModRow {
        id: "".into(),
        name: title.into(),
        kind: "".into(),
        hero: "".into(),
        enabled: false,
        conflict: "".into(),
        update: false,
    }
}

fn mod_row(
    installed: &InstalledMod,
    conflicts: &BTreeMap<String, Vec<String>>,
    updates: &std::collections::HashSet<u64>,
) -> ModRow {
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
        conflict: conflicts
            .get(&installed.id)
            .map(|lines| lines.join(" · "))
            .unwrap_or_default()
            .into(),
        update: matches!(installed.source, library::Source::GameBanana { mod_id, .. } if updates.contains(&mod_id)),
    }
}

fn refresh_cfg(ui: &AppWindow, app: &App) {
    ui.set_cfg_preset(app.settings.cfg.preset.clone().unwrap_or_default().into());
    ui.set_custom_text(app.settings.cfg.custom.join("\n").into());
    let tiers: Vec<CfgTier> = cfg::TIERS
        .iter()
        .map(|t| CfgTier {
            id: t.id.into(),
            label: t.label.into(),
            detail: t.detail.into(),
            count: cfg::entries(&cfg::CfgState {
                preset: Some(t.id.into()),
                custom: vec![],
            })
            .len() as i32,
        })
        .collect();
    ui.set_cfg_tiers(ModelRc::new(VecModel::from(tiers)));
    let applied = app
        .game
        .as_ref()
        .and_then(|game| std::fs::read_to_string(game.gameinfo()).ok())
        .is_some_and(|text| cfg::installed(&text));
    ui.set_cfg_applied(applied);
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
    ui.set_language(
        app.settings
            .language
            .clone()
            .unwrap_or_else(|| "system".into())
            .into(),
    );
    ui.set_data_path(app.data.display().to_string().into());
    ui.set_cache_path(app.cache.display().to_string().into());
}

fn system_language() -> String {
    let value = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()))
        .unwrap_or_default();
    let language = value
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .split('_')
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
        "map" => Kind::Map,
        "other" => Kind::Other,
        _ => return None,
    })
}

fn kind_rank(kind: Kind) -> u8 {
    match kind {
        Kind::Audio => 1,
        Kind::Ui => 2,
        Kind::Qol => 3,
        Kind::Map => 4,
        _ => 5,
    }
}

fn kind_title(kind: Kind) -> &'static str {
    match kind {
        Kind::Skin => "SKINS",
        Kind::Audio => "AUDIO",
        Kind::Ui => "UI",
        Kind::Qol => "QUALITY OF LIFE",
        Kind::Map => "MAPS",
        _ => "OTHER",
    }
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
