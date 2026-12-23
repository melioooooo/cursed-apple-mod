//! Store page: browsing GameBanana cards, filters, search and thumbnails.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::classify;
use crate::gamebanana::{self, ModSummary, Sort};
use crate::library::Source;
use crate::{App, AppWindow, Category, StoreCard, StoreSection, images, on_ui};

use super::downloads::{check_updates, show_downloads, update_all};
use super::sheet::{install, listen, open, show_files, show_images, veiled, zoom};
use super::{LIST_LIFE, List, SKINS, StoreState, THUMB_WORKERS};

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
            load_categories(&weak.unwrap(), &mut app);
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
            load_categories(&ui, &mut state.borrow_mut());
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
        move |from, to, cols| {
            let mut app = state.borrow_mut();
            let view = (from.max(0) as usize, to.max(0) as usize);
            let cols = cols.max(1) as usize;
            // Both ends often move at once and report the same view twice:
            // loading it again would fetch the same thumbnails twice.
            if view == app.store.view && cols == app.store.cols {
                return;
            }
            app.store.view = view;
            let ui = weak.unwrap();
            if cols != app.store.cols {
                app.store.cols = cols;
                show_cards(&ui, &app);
            }
            show_thumbs(&ui, &app);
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
            ui.set_detail_veiled(false);
            ui.set_sheet_backdrop(Default::default());
            crate::sheet_mod(&ui, &app, None);
        }
    });
    ui.on_store_reveal({
        let (state, weak) = (state.clone(), ui.as_weak());
        move || {
            let ui = weak.unwrap();
            let mut app = state.borrow_mut();
            let Some(id) = app.store.profile.as_ref().map(|p| p.summary.id) else {
                return;
            };
            app.store.revealed.insert(id);
            show_images(&ui, &app);
            // Its tile on the counter shows the real picture too.
            refresh_veils(&ui, &app);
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
        move |id| {
            let mut app = state.borrow_mut();
            app.store.cancel(id as u64);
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
    load_categories(ui, app);
    check_updates(ui, app);
}

/// Category and hero lists. A launch offline leaves them empty: asked again
/// on retry, on a type tab and on a hero.
fn load_categories(ui: &AppWindow, app: &mut App) {
    if !app.store.claim_categories() {
        return;
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Ok(categories) = gamebanana::categories() else {
            return on_ui(&weak, |_, app| app.store.categories_loading = false);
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
            app.store.categories_loading = false;
            app.store.categories = categories;
            app.store.skins_id = skins_id;
            app.store.heroes = heroes;
            show_filters(ui, app);
            if let Some(key) = app.store.wanted_hero.take() {
                show_hero_skins(ui, app, &key);
            }
        });
    });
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
        // Loaded without a skins category: asking again would never end.
        if app.store.categories.is_empty() {
            load_categories(ui, app);
        }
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
    app.store.summaries.clear();
    app.store.lists.retain(|_, l| l.since.elapsed() < LIST_LIFE);
    show_filters(ui, app);
    ui.set_store_cards(ModelRc::default());
    ui.set_store_sections(ModelRc::default());
    ui.set_store_total(0);
    ui.set_store_progress("…".into());
    ui.set_store_ended(false);
    let Some(list) = app.store.lists.get(&app.store.list_key()) else {
        return fetch(ui, app);
    };
    let found = list.found.clone();
    // A request for the list just left no longer counts.
    ui.set_store_loading(false);
    ui.set_store_error("".into());
    // The grid goes back to the top, and reports its view if that moves it.
    let (from, to) = app.store.view;
    app.store.view = (0, to.saturating_sub(from));
    show_more(ui, app, found);
}

/// Put `new` mods of the current list on the counter.
fn show_more(ui: &AppWindow, app: &mut App, mut new: Vec<ModSummary>) {
    if app.store.hide_installed {
        let installed = installed_ids(app);
        new.retain(|s| !installed.contains(&s.id));
    }
    app.store.summaries.extend(new);
    if let Some(list) = app.store.lists.get(&app.store.list_key()) {
        ui.set_store_total(list.total.min(i32::MAX as u64) as i32);
        ui.set_store_ended(list.ended);
    }
    show_cards(ui, app);
    show_thumbs(ui, app);
    // Every mod of the page is installed and hidden: the grid
    // asks for more only once it holds a card.
    if app.store.summaries.is_empty() && !ui.get_store_ended() {
        fetch(ui, app);
    }
}

/// Append the next batch of results.
fn fetch(ui: &AppWindow, app: &mut App) {
    let generation = app.store.generation;
    ui.set_store_loading(true);
    ui.set_store_error("".into());

    let key = app.store.list_key();
    let page = app.store.lists.get(&key).map_or(0, |l| l.page) + 1;
    let weak = ui.as_weak();

    std::thread::spawn(move || {
        let (query, sort, category, audio) = &key;
        let (category, audio) = (*category, *audio);
        let sort = match sort {
            1 => Sort::Latest,
            2 => Sort::Updated,
            _ => Sort::Popular,
        };
        let result = if query.is_empty() {
            gamebanana::list(page, sort, category, audio)
        } else {
            gamebanana::search(query, page, sort, category, audio)
        };
        on_ui(&weak, move |ui, app| {
            if app.store.generation != generation {
                return;
            }
            ui.set_store_loading(false);
            match result {
                Ok((found, total)) => {
                    let list = app.store.lists.entry(key).or_insert_with(List::new);
                    let new = list.add(found, total);
                    show_more(ui, app, new);
                }
                Err(e) => {
                    // Stop asking until "Retry" or the filters change.
                    ui.set_store_ended(true);
                    // No page at all: no count is coming.
                    if page == 1 {
                        ui.set_store_progress("".into());
                    }
                    crate::log::line(&format!("store: GameBanana: {e}"));
                    ui.set_store_error("offline".into());
                }
            }
        });
    });
}

/// Drop thumbnails far from the screen and load the missing nearby ones, so
/// scrolling a long list does not grow memory.
fn show_thumbs(ui: &AppWindow, app: &App) {
    let cards = ui.get_store_cards();
    // The view counts grid places (`slot`), not cards.
    let keep = app.store.view.0..app.store.view.1;
    let mut missing = Vec::new();
    for index in 0..cards.row_count() {
        let Some(mut card) = cards.row_data(index) else {
            continue;
        };
        let loaded = card.thumb.size().width > 0;
        let near = keep.contains(&(card.slot.max(0) as usize));
        if loaded && !near {
            card.thumb = Default::default();
            cards.set_row_data(index, card);
        } else if !loaded
            && near
            && let Some(url) = app.store.summaries.get(index).and_then(|s| s.thumb.clone())
        {
            // Already on its way: a view change must not ask again.
            if app
                .store
                .loading
                .borrow_mut()
                .insert((card.id, card.veiled))
            {
                missing.push((card.id, card.veiled, url));
            }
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
                let Some((id, veiled, url)) = next else {
                    break;
                };
                let pixels = images::thumb(&url)
                    .ok()
                    .map(|p| if veiled { images::veil(&p) } else { p });
                on_ui(&weak, move |ui, app| {
                    app.store.loading.borrow_mut().remove(&(id, veiled));
                    let Some(pixels) = pixels else { return };
                    let thumb = slint::Image::from_rgba8(pixels);
                    let cards = ui.get_store_cards();
                    // By id: the cards may have been laid out again meanwhile.
                    for (index, mut card) in cards.iter().enumerate() {
                        if card.id == id
                            && card.veiled == veiled
                            && (app.store.view.0..app.store.view.1)
                                .contains(&(card.slot.max(0) as usize))
                        {
                            card.thumb = thumb.clone();
                            cards.set_row_data(index, card);
                        }
                    }
                });
            }
        });
    }
}

pub(super) fn installed_ids(app: &App) -> HashSet<u64> {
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
pub(crate) fn show_cards(ui: &AppWindow, app: &App) {
    let installed = installed_ids(app);
    let old = ui.get_store_cards();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    // GameBanana's search follows its own order, not ours: no bands then.
    let banded = app.store.query.is_empty() || app.store.category != 0;
    let tiers: Vec<u8> = app
        .store
        .summaries
        .iter()
        .map(|s| {
            if banded {
                tier(app.store.sort, s, now)
            } else {
                0
            }
        })
        .collect();
    let (places, mut sections) = place(&tiers, app.store.cols.max(1));
    if !banded {
        sections.clear();
    }
    let cards: Vec<StoreCard> = app
        .store
        .summaries
        .iter()
        .enumerate()
        .map(|(i, s)| StoreCard {
            slot: places[i].0 as i32,
            sec: places[i].1 as i32,
            id: s.id as i32,
            name: s.name.as_str().into(),
            veiled: veiled(app, s),
            // A picture loaded veiled is not kept once the veil is lifted, nor the reverse.
            thumb: old
                .row_data(i)
                .filter(|c| c.id == s.id as i32 && c.veiled == veiled(app, s))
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
            update: installed.contains(&s.id) && app.store.updates.contains_key(&s.id),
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
    let last = places.last().map_or(0, |p| p.0 + 1);
    let sections: Vec<StoreSection> = sections
        .iter()
        .enumerate()
        .map(|(i, &(tier, slot))| StoreSection {
            sort: app.store.sort,
            tier: i32::from(tier),
            slot: slot as i32,
            end: sections.get(i + 1).map_or(last, |next| next.1) as i32,
        })
        .collect();
    if ui.get_store_sections().iter().ne(sections.iter().cloned()) {
        ui.set_store_sections(ModelRc::new(VecModel::from(sections)));
    }
    let total = ui.get_store_total().max(0) as usize;
    let listed = app.store.summaries.len();
    ui.set_store_progress(if total > 0 {
        format!("{} / {}", grouped(listed.min(total)), grouped(total)).into()
    } else {
        Default::default()
    });
}

/// Which band of the counter a mod sits in, by the sort the list follows:
/// downloads (1M+, 100k+, 10k+, 1k+, fewer) or age (week, month, year, older).
fn tier(sort: i32, s: &ModSummary, now: i64) -> u8 {
    if sort == 0 {
        return match s.downloads {
            1_000_000.. => 0,
            100_000.. => 1,
            10_000.. => 2,
            1_000.. => 3,
            _ => 4,
        };
    }
    let when = if sort == 1 && s.added > 0 {
        s.added
    } else {
        s.updated
    };
    match (now - when) / 86_400 {
        ..7 => 0,
        7..31 => 1,
        31..365 => 2,
        _ => 3,
    }
}

/// Grid places for cards in list order: a new tier starts a new section on
/// a fresh row. Gives each card's `(slot, section)` and each section's
/// `(tier, first slot)`; slot = row * cols + column.
/// Each card's `(slot, section)` and each section's `(tier, first slot)`.
type Placed = (Vec<(usize, usize)>, Vec<(u8, usize)>);

fn place(tiers: &[u8], cols: usize) -> Placed {
    let mut places = Vec::with_capacity(tiers.len());
    let mut sections: Vec<(u8, usize)> = Vec::new();
    let mut slot = 0usize;
    for &t in tiers {
        if sections.last().is_none_or(|&(last, _)| last != t) {
            slot = slot.div_ceil(cols) * cols;
            sections.push((t, slot));
        }
        places.push((slot, sections.len() - 1));
        slot += 1;
    }
    (places, sections)
}

/// After the veil setting changes or a mod is revealed: tiles whose veil
/// changed drop their picture and load it again the right way.
pub(crate) fn refresh_veils(ui: &AppWindow, app: &App) {
    crate::reload_pictures(ui, app);
    show_cards(ui, app);
    show_thumbs(ui, app);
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

pub(super) fn count(n: u64) -> String {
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
    use super::*;

    #[test]
    fn days_from_unix_time() {
        assert_eq!(super::day(0), "1970-01-01");
        assert_eq!(super::day(1_765_756_800), "2025-12-15");
        assert_eq!(super::day(951_782_400), "2000-02-29");
    }

    #[test]
    fn grouped_counts() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(160), "160");
        assert_eq!(grouped(7831), "7\u{202f}831");
        assert_eq!(grouped(1234567), "1\u{202f}234\u{202f}567");
    }

    #[test]
    fn each_tier_starts_its_own_row() {
        let (places, sections) = place(&[0, 0, 0, 0, 0, 1, 1, 3], 4);
        let slots: Vec<usize> = places.iter().map(|p| p.0).collect();
        assert_eq!(slots, [0, 1, 2, 3, 4, 8, 9, 12]);
        assert_eq!(places[7].1, 2);
        assert_eq!(sections, [(0, 0), (1, 8), (3, 12)]);
        // A full row needs no padding.
        assert_eq!(place(&[0, 0, 1], 2).1, [(0, 0), (1, 2)]);
        assert_eq!(place(&[], 3), (vec![], vec![]));
    }

    #[test]
    fn tiers_follow_the_sort() {
        let now = 400 * 86_400;
        let m = |downloads, added, updated| ModSummary {
            id: 1,
            name: String::new(),
            thumb: None,
            category: String::new(),
            subcategory: String::new(),
            downloads,
            likes: 0,
            updated,
            added,
            author: String::new(),
            sensitive: false,
        };
        assert_eq!(tier(0, &m(1_200_000, 0, 0), now), 0);
        assert_eq!(tier(0, &m(12_000, 0, 0), now), 2);
        assert_eq!(tier(0, &m(999, 0, 0), now), 4);
        // Newest goes by the day it was posted, Updated by its last update.
        let old_but_fresh = m(0, now - 100 * 86_400, now - 86_400);
        assert_eq!(tier(1, &old_but_fresh, now), 2);
        assert_eq!(tier(2, &old_but_fresh, now), 0);
        assert_eq!(tier(2, &m(0, 0, now - 20 * 86_400), now), 1);
        assert_eq!(tier(2, &m(0, 0, 0), now), 3);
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
    fn formats_counts() {
        assert_eq!(count(999), "999");
        assert_eq!(count(12_345), "12.3k");
    }
}
