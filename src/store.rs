//! Store screen: GameBanana browsing, mod detail and the install pipeline.
//!
//! Network and disk work runs on plain threads; results come back to the UI
//! thread through `crate::on_ui`, which hands over the window and the app state.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::classify::{self, Kind};
use crate::gamebanana::{self, GbFile, ModProfile, ModSummary, Sort};
use crate::library::Source;
use crate::{App, AppWindow, Category, DownloadRow, FileRow, StoreCard, images, on_ui};

const SKINS: &str = "Skins";
const DETAIL_IMAGES: usize = 8;
/// Thumbnails fetched at the same time.
const THUMB_WORKERS: usize = 6;

#[derive(Default)]
pub struct StoreState {
    sort: i32,
    category: u64,
    hero: usize,
    query: String,
    page: u32,
    /// The audio section (GameBanana "Sounds").
    audio: bool,
    hide_installed: bool,
    /// Cards that keep a thumbnail: those on screen plus one row above and
    /// below, as the grid reports them (`from..to`, card indices).
    view: (usize, usize),
    /// Bumped when the list restarts, so late results are dropped.
    generation: u64,
    /// Same for the mod page being read.
    detail: u64,
    categories: Vec<(u64, String)>,
    skins_id: Option<u64>,
    heroes: Vec<(u64, String)>,
    /// A hero asked for by the library before the hero list arrived.
    wanted_hero: Option<String>,
    summaries: Vec<ModSummary>,
    profile: Option<ModProfile>,
    checked: Vec<bool>,
    downloads: Vec<DownloadRow>,
    /// A 1-click link waiting for its mod page: `(mod id, file id)`.
    one_click: Option<(u64, u64)>,
    /// Stop flags of the running downloads, by row name.
    cancels: HashMap<String, Arc<AtomicBool>>,
    /// GameBanana mod ids whose installed files left the mod page, with the
    /// page profile fetched for them.
    pub updates: HashMap<u64, (ModProfile, UpdateNeed)>,
    /// Mods waiting for their turn (one after another for "Update all").
    queue: VecDeque<(ModProfile, Vec<GbFile>)>,
    /// Downloads currently running on background threads.
    active_downloads: usize,
    /// Sound preview being played, and the watch for its end.
    player: Option<std::process::Child>,
    watch: slint::Timer,
}

impl StoreState {
    pub fn stop_audio(&mut self) {
        self.watch.stop();
        if let Some(mut child) = self.player.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn wire(ui: &AppWindow, state: &Rc<RefCell<App>>) {
    ui.on_store_search({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |query| {
            let mut app = state.borrow_mut();
            app.store.query = query.trim().to_string();
            reload(&weak.unwrap(), &mut app);
        }
    });
    ui.on_store_set_sort({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |sort| {
            let ui = weak.unwrap();
            let mut app = state.borrow_mut();
            app.store.sort = sort;
            app.store.query.clear();
            ui.set_store_query("".into());
            reload(&ui, &mut app);
        }
    });
    ui.on_store_set_category({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |id| {
            let mut app = state.borrow_mut();
            app.store.category = id.max(0) as u64;
            app.store.hero = 0;
            reload(&weak.unwrap(), &mut app);
        }
    });
    ui.on_store_set_kind({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |kind| {
            let mut app = state.borrow_mut();
            let s = &mut app.store;
            s.audio = kind == "audio";
            s.category = s
                .categories
                .iter()
                .filter(|(_, name)| {
                    !s.audio && !kind.is_empty() && category_kind(name) == kind.as_str()
                })
                // Skins before Animations, QoL before Gameplay.
                .max_by_key(|(_, name)| [SKINS, "Quality of Life/Fixes"].contains(&name.as_str()))
                .map_or(0, |(id, _)| *id);
            s.hero = 0;
            reload(&weak.unwrap(), &mut app);
        }
    });
    ui.on_store_set_hide({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |hide| {
            let mut app = state.borrow_mut();
            app.store.hide_installed = hide;
            reload(&weak.unwrap(), &mut app);
        }
    });
    ui.on_store_clear_filters({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || {
            let ui = weak.unwrap();
            let mut app = state.borrow_mut();
            app.store.query.clear();
            app.store.hero = 0;
            app.store.hide_installed = false;
            ui.set_store_query("".into());
            reload(&ui, &mut app);
        }
    });
    ui.on_store_set_hero({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |index| {
            let mut app = state.borrow_mut();
            app.store.hero = index.max(0) as usize;
            reload(&weak.unwrap(), &mut app);
        }
    });
    ui.on_store_find_hero({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |key| {
            // "" is every hero, "misc" no hero: the store stays as it was.
            if key.is_empty() || key == "misc" {
                return;
            }
            show_hero_skins(&weak.unwrap(), &mut state.borrow_mut(), &key);
        }
    });
    ui.on_store_retry({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || {
            let ui = weak.unwrap();
            if !ui.get_store_loading() {
                ui.set_store_ended(false);
                fetch(&ui, &mut state.borrow_mut());
            }
        }
    });
    ui.on_store_load_more({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || {
            let ui = weak.unwrap();
            if !ui.get_store_loading() {
                fetch(&ui, &mut state.borrow_mut());
            }
        }
    });
    ui.on_store_view({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |from, to| {
            let mut app = state.borrow_mut();
            let view = (from.max(0) as usize, to.max(0) as usize);
            // Both ends often move at once and report the same view twice:
            // loading it again would fetch the same thumbnails twice.
            if view == app.store.view {
                return;
            }
            app.store.view = view;
            show_thumbs(&weak.unwrap(), &app);
        }
    });
    ui.on_store_zoom({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |index| zoom(&weak.unwrap(), &state.borrow(), index.max(0) as usize)
    });
    ui.on_store_open({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |id| open(&weak.unwrap(), &mut state.borrow_mut(), id as u64)
    });
    ui.on_store_close_detail({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || {
            let mut app = state.borrow_mut();
            app.store.detail += 1;
            app.store.profile = None;
            app.store.stop_audio();
            let ui = weak.unwrap();
            ui.set_detail_playing(false);
            ui.set_detail_open(false);
            // Free the decoded preview images and the backdrop.
            ui.set_detail_images(ModelRc::default());
            ui.set_detail_big(Default::default());
            ui.set_sheet_backdrop(Default::default());
            crate::sheet_mod(&ui, &app, None);
        }
    });
    ui.on_store_web({
        let state = state.clone();
        move || {
            if let Some(p) = &state.borrow().store.profile {
                let _ = crate::open_url(&format!("https://gamebanana.com/mods/{}", p.summary.id));
            }
        }
    });
    ui.on_store_listen({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || listen(&weak.unwrap(), &mut state.borrow_mut())
    });
    ui.on_store_toggle_file({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |index| {
            let mut app = state.borrow_mut();
            if let Some(checked) = app.store.checked.get_mut(index as usize) {
                *checked = !*checked;
            }
            show_files(&weak.unwrap(), &app);
        }
    });
    ui.on_store_install({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || install(&weak.unwrap(), &mut state.borrow_mut())
    });
    ui.on_store_cancel({
        let (state, weak) = (state.clone(), ui.as_weak());
        move |name| {
            let mut app = state.borrow_mut();
            // The thread stops at its next chunk; the row goes now.
            if let Some(flag) = app.store.cancels.remove(name.as_str()) {
                flag.store(true, Ordering::Relaxed);
            }
            // A mod still waiting in the "Update all" queue leaves it too.
            app.store
                .queue
                .retain(|(p, _)| p.summary.name.as_str() != name.as_str());
            app.store.downloads.retain(|d| d.name != name);
            show_downloads(&weak.unwrap(), &app);
        }
    });
    ui.on_update_all({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || update_all(&weak.unwrap(), &mut state.borrow_mut())
    });
}

/// First load: categories, hero list, first page, and the update check.
pub fn start(ui: &AppWindow, app: &mut App) {
    reload(ui, app);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Ok(categories) = gamebanana::categories() else {
            return;
        };
        let skins_id = categories
            .iter()
            .find(|(_, n)| n == SKINS)
            .map(|(id, _)| *id);
        let heroes = skins_id
            .and_then(|id| gamebanana::subcategories(id).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, name)| !crate::classify::lab_hero(name))
            .collect();
        on_ui(&weak, move |ui, app| {
            app.store.categories = categories;
            app.store.skins_id = skins_id;
            app.store.heroes = heroes;
            show_filters(ui, app);
            if let Some(key) = app.store.wanted_hero.take() {
                show_hero_skins(ui, app, &key);
            }
        });
    });
    check_updates(ui, app);
}

/// Our type of mod for a GameBanana category; unknown ones are "other".
pub(crate) fn category_kind(name: &str) -> &'static str {
    classify::kind_from_category(name).map_or("other", crate::kind_id)
}

/// The type the store shows: "" for everything, else a kind id.
fn current_kind(s: &StoreState) -> &'static str {
    if s.audio {
        return "audio";
    }
    s.categories
        .iter()
        .find(|(id, _)| *id == s.category)
        .map_or("", |(_, name)| category_kind(name))
}

fn show_filters(ui: &AppWindow, app: &App) {
    let s = &app.store;
    let kind = current_kind(s);
    // A type spread over several GameBanana categories picks one of them.
    let subs: Vec<Category> = s
        .categories
        .iter()
        .filter(|(_, name)| !kind.is_empty() && category_kind(name) == kind)
        .map(|(id, name)| Category {
            id: *id as i32,
            name: short_category(name).into(),
        })
        .collect();
    let subs = if subs.len() > 1 { subs } else { Vec::new() };
    ui.set_store_categories(ModelRc::new(VecModel::from(subs)));
    let scale = ui.window().scale_factor();
    let mini = (34.0 * scale).round() as u32;
    let heroes: Vec<crate::HeroTile> = if s.skins_id.is_some() && s.skins_id == Some(s.category) {
        s.heroes
            .iter()
            .map(|(_, name)| crate::HeroTile {
                key: name.as_str().into(),
                name: name.as_str().into(),
                mini: app
                    .portraits
                    .borrow_mut()
                    .sized(app.game.as_ref(), name, mini, mini),
                kinds: ModelRc::default(),
            })
            .collect()
    } else {
        Vec::new()
    };
    ui.set_store_heroes(ModelRc::new(VecModel::from(heroes)));
    ui.set_store_kind(kind.into());
    ui.set_store_category(s.category as i32);
    ui.set_store_hero(s.hero as i32);
    ui.set_store_sort(s.sort);
    ui.set_store_hide_installed(s.hide_installed);
}

/// The Skins section filtered on one hero (a library hero key). Waits for the
/// hero list when it has not arrived yet.
fn show_hero_skins(ui: &AppWindow, app: &mut App, key: &str) {
    let Some(skins) = app.store.skins_id else {
        app.store.wanted_hero = Some(key.to_string());
        return;
    };
    let s = &mut app.store;
    s.audio = false;
    s.category = skins;
    s.hero = hero_position(&s.heroes, key).map_or(0, |i| i + 1);
    // "All the skins of this hero": the ones already installed included.
    s.hide_installed = false;
    s.query.clear();
    ui.set_store_query("".into());
    reload(ui, app);
}

/// Where a library hero key sits in GameBanana's hero list, codenames and
/// spelling aside (`mo_krill` is "Mo & Krill").
fn hero_position(heroes: &[(u64, String)], key: &str) -> Option<usize> {
    let wanted = classify::canonical_hero(key);
    heroes.iter().position(|(_, name)| match wanted {
        Some(hero) => classify::canonical_hero(name) == Some(hero),
        None => crate::assets::hero_key(name) == crate::assets::hero_key(key),
    })
}

/// Start the list over (filters or search changed).
fn reload(ui: &AppWindow, app: &mut App) {
    // Any filter the user picks wins over a hero still waiting for its list.
    app.store.wanted_hero = None;
    app.store.generation += 1;
    app.store.page = 0;
    // The view stays: the grid reports it again whenever it moves.
    app.store.summaries.clear();
    show_filters(ui, app);
    ui.set_store_cards(ModelRc::default());
    ui.set_store_total(0);
    ui.set_store_progress("…".into());
    ui.set_store_ended(false);
    fetch(ui, app);
}

/// Append the next batch of results.
fn fetch(ui: &AppWindow, app: &mut App) {
    let generation = app.store.generation;
    ui.set_store_loading(true);
    ui.set_store_error("".into());

    let s = &app.store;
    let query = s.query.clone();
    let page = s.page + 1;
    let audio = s.audio;
    let sort = match s.sort {
        1 => Sort::Latest,
        2 => Sort::Updated,
        _ => Sort::Popular,
    };
    let category = match (s.hero, s.skins_id == Some(s.category)) {
        (h, true) if h > 0 => s.heroes.get(h - 1).map(|(id, _)| *id),
        _ => (s.category != 0).then_some(s.category),
    };
    let weak = ui.as_weak();

    std::thread::spawn(move || {
        let result = if query.is_empty() {
            gamebanana::list(page, sort, category, audio)
        } else {
            gamebanana::search(&query, page, sort, category, audio)
        };
        on_ui(&weak, move |ui, app| {
            if app.store.generation != generation {
                return;
            }
            ui.set_store_loading(false);
            match result {
                Ok((found, total)) => {
                    ui.set_store_total(total.min(i32::MAX as u64) as i32);
                    let ended = found.is_empty();
                    // Popularity shifts between pages: skip what we have.
                    let mut have: HashSet<u64> = app.store.summaries.iter().map(|s| s.id).collect();
                    if app.store.hide_installed {
                        have.extend(installed_ids(app));
                    }
                    let new: Vec<ModSummary> = found
                        .into_iter()
                        .filter(|s| !have.contains(&s.id))
                        .collect();
                    ui.set_store_ended(ended || new.is_empty() && !app.store.hide_installed);
                    app.store.page = page;
                    app.store.summaries.extend(new);
                    show_cards(ui, app);
                    show_thumbs(ui, app);
                }
                Err(e) => {
                    // Stop asking until "Retry" or the filters change.
                    ui.set_store_ended(true);
                    crate::log::line(&format!("store: GameBanana: {e}"));
                    ui.set_store_error("offline".into());
                }
            }
        });
    });
}

/// Which cards keep a decoded thumbnail: the grid's view, within the list.
fn thumb_range((from, to): (usize, usize), len: usize) -> std::ops::Range<usize> {
    from.min(len)..to.min(len)
}

/// Drop thumbnails far from the screen and load the missing nearby ones, so
/// scrolling a long list does not grow memory.
fn show_thumbs(ui: &AppWindow, app: &App) {
    let cards = ui.get_store_cards();
    let keep = thumb_range(app.store.view, cards.row_count());
    let mut missing = Vec::new();
    for index in 0..cards.row_count() {
        let Some(mut card) = cards.row_data(index) else {
            continue;
        };
        let loaded = card.thumb.size().width > 0;
        if loaded && !keep.contains(&index) {
            card.thumb = Default::default();
            cards.set_row_data(index, card);
        } else if !loaded
            && keep.contains(&index)
            && let Some(url) = app.store.summaries.get(index).and_then(|s| s.thumb.clone())
        {
            missing.push((index, card.id, url));
        }
    }
    if missing.is_empty() {
        return;
    }
    // A few at a time: one by one, a page of thumbnails took ~8 s.
    let queue = Arc::new(std::sync::Mutex::new(missing.into_iter()));
    for _ in 0..THUMB_WORKERS {
        let (queue, weak) = (queue.clone(), ui.as_weak());
        std::thread::spawn(move || {
            loop {
                let next = queue.lock().ok().and_then(|mut q| q.next());
                let Some((index, id, url)) = next else { break };
                let Ok(pixels) = images::thumb(&url) else {
                    continue;
                };
                on_ui(&weak, move |ui, app| {
                    let cards = ui.get_store_cards();
                    if thumb_range(app.store.view, cards.row_count()).contains(&index)
                        && let Some(mut card) = cards.row_data(index)
                        && card.id == id
                    {
                        card.thumb = slint::Image::from_rgba8(pixels);
                        cards.set_row_data(index, card);
                    }
                });
            }
        });
    }
}

/// Load one preview at full size for the enlarged view.
fn zoom(ui: &AppWindow, app: &App, index: usize) {
    ui.set_detail_big(Default::default());
    let Some(url) = app
        .store
        .profile
        .as_ref()
        .and_then(|p| p.images.get(index).cloned())
    else {
        return;
    };
    let detail = app.store.detail;
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Ok(pixels) = images::full(&url) else {
            return;
        };
        on_ui(&weak, move |ui, app| {
            if app.store.detail == detail {
                ui.set_detail_big(slint::Image::from_rgba8(pixels));
            }
        });
    });
}

fn installed_ids(app: &App) -> HashSet<u64> {
    app.lib
        .mods
        .iter()
        .filter_map(|m| match m.source {
            Source::GameBanana { mod_id, .. } => Some(mod_id),
            Source::Local => None,
        })
        .collect()
}

/// Rebuild the card model, keeping thumbnails already loaded.
fn show_cards(ui: &AppWindow, app: &App) {
    let installed = installed_ids(app);
    let old = ui.get_store_cards();
    let cards: Vec<StoreCard> = app
        .store
        .summaries
        .iter()
        .enumerate()
        .map(|(i, s)| StoreCard {
            id: s.id as i32,
            name: s.name.as_str().into(),
            thumb: old
                .row_data(i)
                .filter(|c| c.id == s.id as i32)
                .map(|c| c.thumb)
                .unwrap_or_default(),
            category: s.category.as_str().into(),
            author: s.author.as_str().into(),
            stat: count(if s.downloads > 0 {
                s.downloads
            } else {
                s.likes
            })
            .into(),
            stat_downloads: s.downloads > 0,
            installed: installed.contains(&s.id),
            audio: s.id >= gamebanana::SOUND_BASE,
            kind: if s.id >= gamebanana::SOUND_BASE {
                "audio"
            } else {
                category_kind(&s.category)
            }
            .into(),
        })
        .collect();
    // Same list grown by a page: change rows in place, so the tiles already
    // shown keep their pictures instead of all fading in again.
    let same = old.row_count() <= cards.len()
        && (0..old.row_count()).all(|i| old.row_data(i).is_some_and(|c| c.id == cards[i].id));
    match old.as_any().downcast_ref::<VecModel<StoreCard>>() {
        Some(model) if same => {
            for (i, card) in cards.into_iter().enumerate() {
                if i < model.row_count() {
                    if model.row_data(i).as_ref() != Some(&card) {
                        model.set_row_data(i, card);
                    }
                } else {
                    model.push(card);
                }
            }
        }
        _ => ui.set_store_cards(ModelRc::new(VecModel::from(cards))),
    }
    let total = ui.get_store_total().max(0) as usize;
    let listed = app.store.summaries.len();
    ui.set_store_progress(if total > 0 {
        format!("{} / {}", grouped(listed.min(total)), grouped(total)).into()
    } else {
        Default::default()
    });
}

/// `7831` → `7 831` (thin space), readable in both languages.
fn grouped(n: usize) -> String {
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

/// Play or stop the preview clip of the sound mod on screen.
fn listen(ui: &AppWindow, app: &mut App) {
    if ui.get_detail_playing() {
        app.store.stop_audio();
        ui.set_detail_playing(false);
        return;
    }
    let Some(url) = app.store.profile.as_ref().and_then(|p| p.audio.clone()) else {
        return;
    };
    ui.set_detail_playing(true);
    let detail = app.store.detail;
    let cache = app.cache.join("previews");
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let file = images::cached_file(&url, &cache);
        on_ui(&weak, move |ui, app| {
            if app.store.detail != detail || !ui.get_detail_playing() {
                return;
            }
            app.store.stop_audio();
            app.store.player = file.ok().and_then(|f| crate::audio::play(&f));
            if app.store.player.is_none() {
                ui.set_detail_playing(false);
                app.say_error("preview-failed", "");
                crate::show_notice(ui, app);
                return;
            }
            // Put the button back when the clip is over.
            let weak = ui.as_weak();
            app.store.watch.start(
                slint::TimerMode::Repeated,
                std::time::Duration::from_millis(400),
                move || {
                    on_ui(&weak, |ui, app| {
                        let playing = app
                            .store
                            .player
                            .as_mut()
                            .is_some_and(|c| matches!(c.try_wait(), Ok(None)));
                        if !playing {
                            app.store.stop_audio();
                            ui.set_detail_playing(false);
                        }
                    });
                },
            );
        });
    });
}

/// Index of the file a 1-click link chose for `mod_id`, once its page loads.
/// The pending link is consumed either way so it never applies to another mod.
fn one_click_file(
    one_click: &mut Option<(u64, u64)>,
    mod_id: u64,
    files: &[GbFile],
) -> Option<usize> {
    one_click
        .take()
        .filter(|(id, _)| *id == mod_id)
        .and_then(|(_, file)| files.iter().position(|f| f.id == file))
}

/// Open a mod's page from a 1-click link and tick the linked file.
pub fn one_click(ui: &AppWindow, app: &mut App, mod_id: u64, file_id: u64) {
    crate::log::line(&format!("1-click: mod {mod_id}, file {file_id}"));
    ui.set_page(2);
    app.store.one_click = Some((mod_id, file_id));
    open(ui, app, mod_id);
}

/// Blur the window as it is now, before the sheet covers it.
pub fn sheet_backdrop(ui: &AppWindow) {
    ui.set_detail_offline(false);
    if !ui.get_detail_open() {
        ui.set_sheet_backdrop(images::blurred_snapshot(ui.window()).unwrap_or_default());
        ui.set_sheet_backdrop_width(
            ui.window()
                .size()
                .to_logical(ui.window().scale_factor())
                .width,
        );
    }
}

pub fn open(ui: &AppWindow, app: &mut App, id: u64) {
    sheet_backdrop(ui);
    app.store.detail += 1;
    let detail = app.store.detail;
    app.store.profile = None;
    app.store.checked.clear();
    ui.set_detail_progress(-1.0);
    let summary = app.store.summaries.iter().find(|s| s.id == id);
    let known = summary.is_some();
    ui.set_detail_name(summary.map(|s| s.name.as_str()).unwrap_or_default().into());
    ui.set_detail_author(
        summary
            .map(|s| s.author.as_str())
            .unwrap_or_default()
            .into(),
    );
    ui.set_detail_category(summary.map(category_line).unwrap_or_default().into());
    ui.set_detail_text("".into());
    ui.set_detail_images(ModelRc::default());
    ui.set_detail_big(Default::default());
    ui.set_detail_files(ModelRc::default());
    app.store.stop_audio();
    ui.set_detail_playing(false);
    ui.set_detail_audio(false);
    ui.set_detail_updatable(app.store.updates.contains_key(&id));
    ui.set_detail_installed(installed_ids(app).contains(&id));
    ui.set_detail_loading(true);
    ui.set_detail_downloads("".into());
    ui.set_detail_likes("".into());
    ui.set_detail_updated("".into());
    ui.set_detail_web(true);
    let installed = app.lib.mods.iter().find(
        |m| matches!(m.source, crate::library::Source::GameBanana { mod_id, .. } if mod_id == id),
    );
    // An installed mod keeps its name and picture from the library.
    let library_picture = installed.and_then(|m| m.image.clone());
    if !known && let Some(m) = installed {
        ui.set_detail_name(m.name.as_str().into());
    }
    crate::sheet_mod(ui, app, installed);
    ui.set_detail_open(true);

    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let profile = match gamebanana::profile(id) {
            Ok(p) => p,
            Err(e) => {
                crate::log::line(&format!("mod {id}: GameBanana: {e}"));
                return on_ui(&weak, move |ui, app| {
                    if app.store.detail == detail {
                        ui.set_detail_loading(false);
                        ui.set_detail_offline(true);
                        let picture = library_picture
                            .and_then(|url| app.pictures.borrow().get(&url).cloned());
                        if let Some(picture) = picture {
                            ui.set_detail_images(ModelRc::new(VecModel::from(vec![picture])));
                        }
                    }
                });
            }
        };
        let urls: Vec<String> = profile.images.iter().take(DETAIL_IMAGES).cloned().collect();
        on_ui(&weak, move |ui, app| {
            if app.store.detail != detail {
                return;
            }
            ui.set_detail_name(profile.summary.name.as_str().into());
            ui.set_detail_author(profile.summary.author.as_str().into());
            ui.set_detail_category(category_line(&profile.summary).into());
            ui.set_detail_text(profile.text.as_str().into());
            ui.set_detail_loading(false);
            let s = &profile.summary;
            ui.set_detail_downloads(
                if s.downloads > 0 {
                    count(s.downloads)
                } else {
                    String::new()
                }
                .into(),
            );
            ui.set_detail_likes(
                if s.likes > 0 {
                    count(s.likes)
                } else {
                    String::new()
                }
                .into(),
            );
            ui.set_detail_updated(
                if s.updated > 0 {
                    day(s.updated)
                } else {
                    String::new()
                }
                .into(),
            );
            // Nothing pre-checked when there is a choice to make.
            app.store.checked = vec![profile.files.len() == 1; profile.files.len()];
            // A 1-click link ticks the file it chose; the player still
            // presses Install on the sheet.
            if let Some(index) =
                one_click_file(&mut app.store.one_click, profile.summary.id, &profile.files)
            {
                app.store.checked = (0..profile.files.len()).map(|i| i == index).collect();
            }
            ui.set_detail_audio(profile.audio.is_some());
            app.store.profile = Some(profile);
            show_files(ui, app);
            show_downloads(ui, app);
            ui.set_detail_images(ModelRc::new(VecModel::<slint::Image>::default()));
            zoom(ui, app, 0);
        });
        for url in urls {
            let Ok(pixels) = images::thumb(&url) else {
                continue;
            };
            on_ui(&weak, move |ui, app| {
                if app.store.detail != detail {
                    return;
                }
                let model = ui.get_detail_images();
                if let Some(vec) = model.as_any().downcast_ref::<VecModel<slint::Image>>() {
                    vec.push(slint::Image::from_rgba8(pixels));
                }
            });
        }
    });
}

fn category_line(s: &ModSummary) -> String {
    let mut line = s.category.to_uppercase();
    if !s.subcategory.is_empty() && s.subcategory != s.category {
        line.push_str(" · ");
        line.push_str(&s.subcategory.to_uppercase());
    }
    line
}

fn show_files(ui: &AppWindow, app: &App) {
    let Some(profile) = &app.store.profile else {
        return;
    };
    let rows: Vec<FileRow> = profile
        .files
        .iter()
        .zip(&app.store.checked)
        .map(|(f, checked)| FileRow {
            id: f.id as i32,
            name: readable_name(&f.name).into(),
            size_kb: f.size as f32 / 1024.0,
            checked: *checked,
        })
        .collect();
    ui.set_detail_files(crate::fill(ui.get_detail_files(), rows));
}

/// A file name a player can read: no extension, no trailing hash, spaces.
pub fn readable_name(file: &str) -> String {
    let stem = Path::new(file)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| file.to_string());
    let stem = match stem.rsplit_once('_') {
        Some((head, tail))
            if (5..=8).contains(&tail.len()) && tail.chars().all(|c| c.is_ascii_hexdigit()) =>
        {
            head.to_string()
        }
        _ => stem,
    };
    let plain = stem.replace(['_', '-'], " ");
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn install(ui: &AppWindow, app: &mut App) {
    let Some(profile) = app.store.profile.clone() else {
        return;
    };
    let files: Vec<GbFile> = profile
        .files
        .iter()
        .zip(&app.store.checked)
        .filter(|(_, c)| **c)
        .map(|(f, _)| f.clone())
        .collect();
    if files.is_empty() {
        app.say_error("pick-files", "");
        return crate::show_notice(ui, app);
    }
    if app.game.is_none() {
        app.say_error("no-game", "");
        return crate::show_notice(ui, app);
    }
    let update = app.store.updates.contains_key(&profile.summary.id);
    if installed_ids(app).contains(&profile.summary.id) && !update {
        return;
    }
    ui.set_detail_installed(true);
    ui.set_detail_updatable(false);
    start_download(ui, app, profile, files);
}

/// Why a download cannot start right now.
#[derive(Debug, PartialEq, Eq)]
enum DownloadRefusal {
    NoGame,
    GameRunning,
}

/// Refusal reason for `profile` before starting a download. `game_running` is
/// only called when the answer can matter (no game or a non-installed mod
/// never starts the game check).
fn download_refusal(
    has_game: bool,
    installed: bool,
    closed_checked: bool,
    game_running: impl FnOnce() -> bool,
) -> Option<DownloadRefusal> {
    if !has_game {
        return Some(DownloadRefusal::NoGame);
    }
    if !closed_checked && installed && game_running() {
        return Some(DownloadRefusal::GameRunning);
    }
    None
}

/// Download and install `files` of `profile` (new install or update).
fn start_download(ui: &AppWindow, app: &mut App, profile: ModProfile, files: Vec<GbFile>) {
    start_download_inner(ui, app, profile, files, false);
}

/// Returns false when the download was refused before starting.
fn start_download_inner(
    ui: &AppWindow,
    app: &mut App,
    profile: ModProfile,
    files: Vec<GbFile>,
    closed_checked: bool,
) -> bool {
    let installed = installed_ids(app).contains(&profile.summary.id);
    match download_refusal(
        app.game.is_some(),
        installed,
        closed_checked,
        crate::game::running,
    ) {
        Some(DownloadRefusal::NoGame) => {
            app.say_error("no-game", "");
            crate::show_notice(ui, app);
            return false;
        }
        // Replacing a mod's files needs Deadlock closed: say so before a long
        // download rather than after it.
        Some(DownloadRefusal::GameRunning) => {
            app.say_code("game-running", "");
            crate::show_notice(ui, app);
            return false;
        }
        None => {}
    }
    app.store.active_downloads += 1;
    let key = profile.summary.name.clone();
    match app
        .store
        .downloads
        .iter_mut()
        .find(|d| d.name == key.as_str())
    {
        Some(row) => {
            row.done = 0.0;
            row.error = "".into();
        }
        None => app.store.downloads.push(DownloadRow {
            name: key.as_str().into(),
            done: 0.0,
            error: "".into(),
        }),
    }
    let cancel = Arc::new(AtomicBool::new(false));
    app.store.cancels.insert(key.clone(), cancel.clone());
    show_downloads(ui, app);

    // One folder per attempt: a cancelled run still cleaning up must not
    // delete the files of a new run of the same mod.
    static ATTEMPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let work = app.cache.join("downloads").join(format!(
        "{}-{}",
        profile.summary.id,
        ATTEMPT.fetch_add(1, Ordering::Relaxed)
    ));
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let mut last = -1i32;
        let result = fetch_and_extract(&profile, &files, &work, &mut |done| {
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            let percent = (done * 100.0) as i32;
            if percent == last {
                return true;
            }
            last = percent;
            let key = key.clone();
            on_ui(&weak, move |ui, app| {
                if let Some(row) = app
                    .store
                    .downloads
                    .iter_mut()
                    .find(|d| d.name == key.as_str())
                {
                    row.done = done;
                }
                show_downloads(ui, app);
            });
            true
        });
        on_ui(&weak, move |ui, app| {
            // Stopped (possibly while extracting): nothing is installed.
            if cancel.load(Ordering::Relaxed) {
                let _ = fs::remove_dir_all(&work);
                app.store.active_downloads = app.store.active_downloads.saturating_sub(1);
                ui.set_detail_installed(installed_ids(app).contains(&profile.summary.id));
                show_cards(ui, app);
                pump_queue(ui, app);
                return;
            }
            app.store.cancels.remove(&key);
            // The library moves the VPKs out of `work`: clean up only after.
            let outcome =
                result.and_then(|prepared| add_to_library(app, &profile, &files, prepared));
            let _ = fs::remove_dir_all(&work);
            match outcome {
                Ok(()) => app.store.downloads.retain(|d| d.name != key.as_str()),
                Err(e) => {
                    crate::log::line(&format!("download failed: {key}: {e}"));
                    if let Some(row) = app
                        .store
                        .downloads
                        .iter_mut()
                        .find(|d| d.name == key.as_str())
                    {
                        row.error = e.into();
                    }
                    ui.set_detail_installed(false);
                }
            }
            app.store.active_downloads = app.store.active_downloads.saturating_sub(1);
            show_downloads(ui, app);
            show_cards(ui, app);
            crate::refresh_library(ui, app);
            crate::show_notice(ui, app);
            pump_queue(ui, app);
        });
    });
    true
}

/// Start the next queued download once no download is running.
fn pump_queue(ui: &AppWindow, app: &mut App) {
    pump_queue_inner(ui, app, false);
}

fn pump_queue_inner(ui: &AppWindow, app: &mut App, closed_checked: bool) {
    if app.store.active_downloads > 0 {
        return;
    }
    if let Some((profile, files)) = app.store.queue.pop_front() {
        let name = profile.summary.name.clone();
        let started = start_download_inner(ui, app, profile, files, closed_checked);
        // Refused before starting (game running, no game): clear the rest of
        // the queue and the 0 % rows made for it, nothing will run them.
        if !started {
            let mut names = vec![name];
            names.extend(app.store.queue.iter().map(|(p, _)| p.summary.name.clone()));
            app.store.queue.clear();
            app.store
                .downloads
                .retain(|d| !names.iter().any(|name| name == d.name.as_str()));
            show_downloads(ui, app);
        }
    }
}

/// Update one installed mod whose new file is known (single-file mod page).
pub fn update_one(ui: &AppWindow, app: &mut App, mod_id: u64) {
    let Some((profile, need)) = app.store.updates.get(&mod_id).cloned() else {
        return;
    };
    match need {
        UpdateNeed::Auto(file) => start_download(ui, app, profile, vec![file]),
        UpdateNeed::Choose => open(ui, app, mod_id),
    }
}

/// Queue every automatic update, one after another; "choose" mods are left
/// for the player to pick on their page.
pub fn update_all(ui: &AppWindow, app: &mut App) {
    if app.game.is_none() {
        app.say_error("no-game", "");
        return crate::show_notice(ui, app);
    }
    if crate::game::running() {
        app.say_code("game-running", "");
        return crate::show_notice(ui, app);
    }
    let mods: Vec<u64> = app
        .lib
        .mods
        .iter()
        .filter_map(|m| match m.source {
            Source::GameBanana { mod_id, .. } => Some(mod_id),
            Source::Local => None,
        })
        .collect();
    for mod_id in mods {
        let Some((profile, need)) = app.store.updates.get(&mod_id).cloned() else {
            continue;
        };
        let UpdateNeed::Auto(file) = need else {
            continue;
        };
        let queued = app.store.queue.iter().any(|(p, _)| p.summary.id == mod_id);
        let running = app
            .store
            .cancels
            .contains_key(profile.summary.name.as_str());
        if !queued && !running {
            let key = profile.summary.name.clone();
            match app
                .store
                .downloads
                .iter_mut()
                .find(|d| d.name == key.as_str())
            {
                Some(row) => {
                    row.done = 0.0;
                    row.error = "".into();
                }
                None => app.store.downloads.push(DownloadRow {
                    name: key.as_str().into(),
                    done: 0.0,
                    error: "".into(),
                }),
            }
            app.store.queue.push_back((profile, vec![file]));
        }
    }
    show_downloads(ui, app);
    // The game check above covers the first download of this action.
    pump_queue_inner(ui, app, true);
}

pub(crate) struct Prepared {
    pub(crate) vpks: Vec<PathBuf>,
    pub(crate) kind: Kind,
    pub(crate) hero: Option<String>,
}

/// Download every chosen file and pull the VPKs out. Runs off the UI thread.
pub(crate) fn fetch_and_extract(
    profile: &ModProfile,
    files: &[GbFile],
    work: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<Prepared, String> {
    let _ = fs::remove_dir_all(work);
    let vpk_dir = work.join("vpks");
    fs::create_dir_all(&vpk_dir).map_err(|e| e.to_string())?;
    let total: u64 = files.iter().map(|f| f.size.max(1)).sum();
    let mut before = 0u64;
    let mut vpks = Vec::new();
    for file in files {
        let archive = work.join(format!("{}.download", file.id));
        gamebanana::download(file, &archive, &mut |got, _| {
            progress((before + got) as f32 / total as f32)
        })
        .map_err(|e| format!("{}: {e}", file.name))?;
        before += file.size.max(1);
        let found = crate::archive::extract_vpks(&archive, &vpk_dir)
            .map_err(|e| format!("{}: {e}", file.name))?;
        let _ = fs::remove_file(&archive);
        vpks.extend(found);
    }
    let paths: Vec<String> = vpks
        .iter()
        .filter_map(|p| crate::vpk::list_paths(p).ok())
        .flatten()
        .collect();
    let kind = if profile.summary.id >= gamebanana::SOUND_BASE {
        Kind::Audio
    } else {
        classify::kind_from_category(&profile.summary.category)
            .unwrap_or_else(|| classify::kind_from_paths(&paths))
    };
    // Internal hero folder names first, so they match skins found by path.
    let hero = classify::hero_from_paths(&paths).or_else(|| {
        (kind == Kind::Skin
            && profile.summary.category == SKINS
            && !profile.summary.subcategory.is_empty())
        .then(|| profile.summary.subcategory.to_lowercase())
    });
    // A hero's model is a skin: it must follow the one-skin-per-hero rule.
    let kind = if kind == Kind::Model && hero.is_some() {
        Kind::Skin
    } else {
        kind
    };
    Ok(Prepared { vpks, kind, hero })
}

fn add_to_library(
    app: &mut App,
    profile: &ModProfile,
    files: &[GbFile],
    p: Prepared,
) -> Result<(), String> {
    let game = app
        .game
        .clone()
        .ok_or("Set the Deadlock folder in Settings first.")?;
    let installed = format!("gb-{}", profile.summary.id);
    if app.lib.mods.iter().any(|m| m.id == installed) {
        let file_ids = files.iter().map(|f| f.id).collect();
        let version = files.iter().map(|f| f.added).max().unwrap_or(0);
        app.lib
            .update(&installed, p.vpks, file_ids, version, &game)
            .map_err(|e| e.to_string())?;
        app.store.updates.remove(&profile.summary.id);
        app.say_code("updated", profile.summary.name.clone());
        return Ok(());
    }
    let source = Source::GameBanana {
        mod_id: profile.summary.id,
        file_ids: files.iter().map(|f| f.id).collect(),
        version: files.iter().map(|f| f.added).max().unwrap_or(0),
    };
    let id = app
        .lib
        .add(
            &profile.summary.name,
            p.kind,
            p.hero.as_deref(),
            source,
            p.vpks,
        )
        .map_err(|e| e.to_string())?;
    let picture = profile.images.first().cloned().unwrap_or_default();
    let _ = app.lib.set_image(&id, picture);
    if let Err(e) = app.lib.set_enabled(&id, true, &game) {
        app.say_error("enable-failed", e.to_string());
    } else {
        app.say_code("installed", profile.summary.name.clone());
    }
    Ok(())
}

fn show_downloads(ui: &AppWindow, app: &App) {
    ui.set_downloads(ModelRc::new(VecModel::from(app.store.downloads.clone())));
    // The open sheet's Install button shows its own mod's progress.
    let progress = app
        .store
        .profile
        .as_ref()
        .and_then(|p| {
            app.store
                .downloads
                .iter()
                .find(|d| d.name == p.summary.name.as_str())
        })
        .filter(|d| d.error.is_empty())
        .map_or(-1.0, |d| d.done);
    ui.set_detail_progress(progress);
}

/// Mods checked at the same time.
const CHECK_WORKERS: usize = 4;

/// Ask `profile` for each mod and keep those that need an update. The count
/// is the mods whose page could not be read. Mods with no file ids (taken
/// over from DMM) are left out before any request.
fn check_mods(
    mods: &[(u64, Vec<u64>)],
    profile: impl Fn(u64) -> Option<ModProfile> + Sync,
) -> (HashMap<u64, (ModProfile, UpdateNeed)>, usize) {
    let todo: Vec<&(u64, Vec<u64>)> = mods.iter().filter(|(_, f)| !f.is_empty()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new((HashMap::new(), 0));
    std::thread::scope(|s| {
        for _ in 0..CHECK_WORKERS.min(todo.len()) {
            s.spawn(|| {
                while let Some((id, files)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let found = profile(*id).map(|p| {
                        let need = update_need(files, &p.files);
                        need.map(|n| (p, n))
                    });
                    let mut out = out.lock().unwrap();
                    match found {
                        None => out.1 += 1,
                        Some(Some(hit)) => {
                            out.0.insert(*id, hit);
                        }
                        Some(None) => {}
                    }
                }
            });
        }
    });
    out.into_inner().unwrap()
}

/// Once per launch: flag GameBanana mods whose newest file is newer than ours,
/// and open the update prompt when there are some.
fn check_updates(ui: &AppWindow, app: &App) {
    let mods: Vec<(u64, Vec<u64>)> = app
        .lib
        .mods
        .iter()
        .filter_map(|m| match &m.source {
            Source::GameBanana {
                mod_id, file_ids, ..
            } if !file_ids.is_empty() => Some((*mod_id, file_ids.clone())),
            _ => None,
        })
        .collect();
    if mods.is_empty() {
        return;
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let (updates, failed) = check_mods(&mods, |id| gamebanana::profile(id).ok());
        on_ui(&weak, move |ui, app| {
            let any = !updates.is_empty();
            app.store.updates = updates;
            crate::refresh_library(ui, app);
            if any {
                ui.set_updates_open(true);
            }
            if failed == mods.len() {
                if app.notice.is_none() {
                    // Not an error to dismiss: it goes by itself.
                    app.say_code("updates-unchecked", "");
                    crate::show_notice(ui, app);
                }
            } else if failed > 0 {
                crate::log::line(&format!("update check: {failed} mod(s) could not be read"));
            }
        });
    });
}

/// What updating a mod takes.
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateNeed {
    /// The page has a single file: take it.
    Auto(GbFile),
    /// Several files: the player picks.
    Choose,
}

/// A mod needs an update only when a file we installed left its page:
/// authors often add variants next to the one the player picked. Mods taken
/// over from DMM have no file ids and are never flagged.
pub fn update_need(installed: &[u64], page: &[GbFile]) -> Option<UpdateNeed> {
    if installed.is_empty() || page.is_empty() {
        return None;
    }
    if installed.iter().all(|id| page.iter().any(|f| f.id == *id)) {
        return None;
    }
    Some(match page {
        [only] => UpdateNeed::Auto(only.clone()),
        _ => UpdateNeed::Choose,
    })
}

/// Chip labels: GameBanana's root names are long for a single row.
fn short_category(name: &str) -> &str {
    match name {
        "Gameplay Modifications" => "Gameplay",
        "Model Replacement" => "Models",
        "Other/Misc" => "Other",
        "Quality of Life/Fixes" => "QoL",
        _ => name,
    }
}

fn count(n: u64) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.1}k", n as f64 / 1e3),
        _ => format!("{:.1}M", n as f64 / 1e6),
    }
}

/// A Unix time as a calendar day, `2026-12-15`.
pub(crate) fn day(unix: i64) -> String {
    // Days to civil date (Howard Hinnant's algorithm).
    let z = unix.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_one_click_link_ticks_its_file_without_installing() {
        use super::one_click_file;
        use crate::gamebanana::GbFile;
        let file = |id| GbFile {
            id,
            name: String::new(),
            size: 0,
            url: String::new(),
            md5: String::new(),
            added: 0,
        };
        let files = [file(10), file(20)];
        let mut pending = Some((7, 20));
        assert_eq!(one_click_file(&mut pending, 7, &files), Some(1));
        assert_eq!(pending, None);
        let mut pending = Some((8, 20));
        assert_eq!(one_click_file(&mut pending, 7, &files), None);
        assert_eq!(pending, None);
        let mut pending = Some((7, 30));
        assert_eq!(one_click_file(&mut pending, 7, &files), None);
    }

    #[test]
    fn update_need_rules() {
        use super::{UpdateNeed, update_need};
        let file = |id| crate::gamebanana::GbFile {
            id,
            name: String::new(),
            size: 0,
            url: String::new(),
            md5: String::new(),
            added: id as i64,
        };
        let page = [file(1), file(2)];
        assert_eq!(update_need(&[], &page), None);
        assert_eq!(update_need(&[1], &page), None);
        assert_eq!(update_need(&[1], &[]), None);
        assert_eq!(
            update_need(&[9], &[file(3)]),
            Some(UpdateNeed::Auto(file(3)))
        );
        assert_eq!(update_need(&[9], &page), Some(UpdateNeed::Choose));
    }

    #[test]
    fn check_mods_counts_failures() {
        use super::{UpdateNeed, check_mods};
        use crate::gamebanana::{GbFile, ModProfile, ModSummary};
        let file = |id| GbFile {
            id,
            name: String::new(),
            size: 0,
            url: String::new(),
            md5: String::new(),
            added: id as i64,
        };
        let profile = |files: Vec<GbFile>| ModProfile {
            summary: ModSummary {
                id: 0,
                name: String::new(),
                thumb: None,
                category: String::new(),
                subcategory: String::new(),
                downloads: 0,
                likes: 0,
                updated: 0,
                author: String::new(),
            },
            text: String::new(),
            images: Vec::new(),
            files,
            audio: None,
        };
        let mods = [(1, vec![9]), (2, vec![9]), (3, vec![9])];
        let (found, failed) = check_mods(&mods, |id| match id {
            1 => Some(profile(vec![file(10)])),
            2 => Some(profile(vec![file(10), file(11)])),
            _ => None,
        });
        assert_eq!(failed, 1);
        assert_eq!(found.len(), 2);
        assert!(matches!(found[&1].1, UpdateNeed::Auto(_)));
        assert_eq!(found[&2].1, UpdateNeed::Choose);

        let (found, failed) = check_mods(&mods, |_| None);
        assert!(found.is_empty());
        assert_eq!(failed, mods.len());

        let (found, failed) = check_mods(&[], |_| None);
        assert!(found.is_empty());
        assert_eq!(failed, 0);
    }

    #[test]
    fn days_from_unix_time() {
        assert_eq!(super::day(0), "1970-01-01");
        assert_eq!(super::day(1_765_756_800), "2025-12-15");
        assert_eq!(super::day(951_782_400), "2000-02-29");
    }
    use super::*;

    #[test]
    fn queued_download_refusal_rules() {
        assert_eq!(
            download_refusal(false, true, false, || -> bool {
                panic!("no game must not check the game process")
            }),
            Some(DownloadRefusal::NoGame)
        );
        assert_eq!(
            download_refusal(true, true, false, || true),
            Some(DownloadRefusal::GameRunning)
        );
        assert_eq!(download_refusal(true, true, false, || false), None);
        // A new install may download while the game runs: placement fails later.
        assert_eq!(download_refusal(true, false, false, || true), None);
        // An explicit game check already covers the first download.
        assert_eq!(download_refusal(true, true, true, || true), None);
    }

    #[test]
    fn grouped_counts() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(160), "160");
        assert_eq!(grouped(7831), "7\u{202f}831");
        assert_eq!(grouped(1234567), "1\u{202f}234\u{202f}567");
    }

    /// Real network: smallest file of a popular HUD mod, through to `addons/`.
    #[test]
    #[ignore = "needs network"]
    fn installs_a_real_mod() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Deadlock");
        fs::create_dir_all(root.join("game/citadel/addons")).unwrap();
        fs::copy(
            "tests/fixtures/gameinfo.gi",
            root.join("game/citadel/gameinfo.gi"),
        )
        .unwrap();
        let game = crate::game::validate(&root).unwrap();

        let list = gamebanana::list(1, Sort::Popular, Some(31713), false)
            .unwrap()
            .0;
        let profile = list
            .iter()
            .filter_map(|s| gamebanana::profile(s.id).ok())
            .find(|p| p.files.iter().any(|f| f.size < 20_000_000))
            .expect("no small HUD mod on page 1");
        let file = profile.files.iter().min_by_key(|f| f.size).unwrap().clone();
        let mut calls = 0;
        let prepared = fetch_and_extract(
            &profile,
            std::slice::from_ref(&file),
            &tmp.path().join("work"),
            &mut |_| {
                calls += 1;
                true
            },
        )
        .unwrap();
        assert!(calls > 0 && !prepared.vpks.is_empty());
        println!(
            "{} → {:?} {:?}",
            profile.summary.name, prepared.kind, prepared.hero
        );

        let mut lib = crate::library::Library::new(&tmp.path().join("data"));
        let source = Source::GameBanana {
            mod_id: profile.summary.id,
            file_ids: vec![file.id],
            version: file.added,
        };
        let id = lib
            .add(
                &profile.summary.name,
                prepared.kind,
                prepared.hero.as_deref(),
                source,
                prepared.vpks,
            )
            .unwrap();
        lib.set_enabled(&id, true, &game).unwrap();
        assert!(game.addons().join("pak01_dir.vpk").exists());
    }

    #[test]
    fn thumbnails_kept_near_the_screen_only() {
        assert_eq!(thumb_range((0, 70), 500), 0..70);
        assert_eq!(thumb_range((80, 160), 500), 80..160);
        assert_eq!(thumb_range((60, 120), 40), 40..40);
        assert_eq!(thumb_range((20, 120), 50), 20..50);
    }

    #[test]
    fn library_hero_found_in_gamebanana_list() {
        let heroes: Vec<(u64, String)> = ["Abrams", "Mo & Krill", "Lady Geist", "Newhero"]
            .iter()
            .enumerate()
            .map(|(i, n)| (i as u64, n.to_string()))
            .collect();
        assert_eq!(hero_position(&heroes, "mo & krill"), Some(1));
        assert_eq!(hero_position(&heroes, "lady geist"), Some(2));
        assert_eq!(hero_position(&heroes, "atlas"), Some(0));
        assert_eq!(hero_position(&heroes, "newhero"), Some(3));
        assert_eq!(hero_position(&heroes, "wraith"), None);
    }

    #[test]
    #[ignore = "needs network"]
    fn installs_a_real_sound() {
        let list = gamebanana::list(1, Sort::Popular, None, true).unwrap().0;
        assert!(list.iter().all(|s| s.id >= gamebanana::SOUND_BASE));
        let profile = list
            .iter()
            .filter_map(|s| gamebanana::profile(s.id).ok())
            .find(|p| p.files.iter().any(|f| f.size < 20_000_000))
            .expect("no small sound mod");
        let file = profile.files.iter().min_by_key(|f| f.size).unwrap().clone();
        let tmp = tempfile::tempdir().unwrap();
        let files = std::slice::from_ref(&file);
        let prepared = fetch_and_extract(&profile, files, tmp.path(), &mut |_| true).unwrap();
        assert_eq!(prepared.kind, Kind::Audio);
        assert!(!prepared.vpks.is_empty());
        assert!(
            !gamebanana::search("haze", 1, Sort::Popular, None, true)
                .unwrap()
                .0
                .is_empty()
        );
    }

    #[test]
    #[ignore = "needs network and ffprobe"]
    fn a_real_preview_is_a_playable_file() {
        let list = gamebanana::list(1, Sort::Popular, None, true).unwrap().0;
        let url = list
            .iter()
            .filter_map(|s| gamebanana::profile(s.id).ok())
            .find_map(|p| p.audio)
            .expect("no preview");
        let tmp = tempfile::tempdir().unwrap();
        let file = images::cached_file(&url, tmp.path()).unwrap();
        let probe = std::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type",
                "-of",
                "csv=p=0",
            ])
            .arg(&file)
            .output()
            .unwrap();
        assert!(
            String::from_utf8_lossy(&probe.stdout).contains("audio"),
            "{file:?}"
        );
    }

    #[test]
    fn formats_counts() {
        assert_eq!(count(999), "999");
        assert_eq!(count(12_345), "12.3k");
    }

    #[test]
    fn readable_names() {
        assert_eq!(readable_name("yamato_red_d0d08.rar"), "yamato red");
        assert_eq!(
            readable_name("yamato_remodel_base_corlor.zip"),
            "yamato remodel base corlor"
        );
        assert_eq!(readable_name("Haze-Skin_v2.7z"), "Haze Skin v2");
        assert_eq!(readable_name("mod.vpk"), "mod");
    }
}
