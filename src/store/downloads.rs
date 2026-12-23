//! Store downloads and updates: the download queue, install pipeline and
//! once-per-launch update check.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::classify::{self, Kind};
use crate::gamebanana::{self, GbFile, ModProfile};
use crate::library::Source;
use crate::{App, AppWindow, DownloadRow, on_ui};

use super::SKINS;
use super::page::{installed_ids, show_cards};
use super::sheet::open;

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
/// Returns false when it was refused before starting.
pub(super) fn start_download(
    ui: &AppWindow,
    app: &mut App,
    profile: ModProfile,
    files: Vec<GbFile>,
) -> bool {
    start_download_inner(ui, app, profile, files, false)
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
                show_state(ui, app, profile.summary.id);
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
                Ok(()) => {
                    app.store.downloads.retain(|d| d.name != key.as_str());
                    // The open sheet of this mod: its files are now the newest.
                    if ui.get_detail_mod() == format!("gb-{}", profile.summary.id).as_str() {
                        ui.set_detail_check("current".into());
                    }
                }
                Err(e) => {
                    crate::log::line(&format!("download failed: {key}: {e}"));
                    if let Some(row) = app
                        .store
                        .downloads
                        .iter_mut()
                        .find(|d| d.name == key.as_str())
                    {
                        row.error = crate::failure_code(&e).into();
                    }
                }
            }
            show_state(ui, app, profile.summary.id);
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

/// Installed or not, updatable or not, on the sheet if it still shows this mod.
fn show_state(ui: &AppWindow, app: &App, id: u64) {
    if app
        .store
        .profile
        .as_ref()
        .is_some_and(|p| p.summary.id == id)
    {
        ui.set_detail_installed(installed_ids(app).contains(&id));
        ui.set_detail_updatable(app.store.updates.contains_key(&id));
    }
}

/// Whether a mod still has the files a check was made with: one updated
/// meanwhile must not get its "update" badge back.
fn same_files(app: &App, id: u64, asked: &[u64]) -> bool {
    app.lib.mods.iter().any(|m| {
        matches!(&m.source, Source::GameBanana { mod_id, file_ids, .. }
            if *mod_id == id && file_ids == asked)
    })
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
        UpdateNeed::Auto(file) => {
            start_download(ui, app, profile, vec![file]);
        }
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
    let _ = app.lib.set_image(&id, picture, profile.summary.sensitive);
    if let Err(e) = app.lib.set_enabled(&id, true, &game) {
        app.say_error("enable-failed", e.to_string());
    } else {
        app.say_code("installed", profile.summary.name.clone());
    }
    Ok(())
}

pub(super) fn show_downloads(ui: &AppWindow, app: &App) {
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
) -> (HashMap<u64, (ModProfile, UpdateNeed)>, HashSet<u64>) {
    let todo: Vec<&(u64, Vec<u64>)> = mods.iter().filter(|(_, f)| !f.is_empty()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new((HashMap::new(), HashSet::new()));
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
                        None => {
                            out.1.insert(*id);
                        }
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

/// Keep the updates already known for mods whose page could not be read this
/// time; every page that was read is the truth now (including up to date),
/// and entries for mods no longer checked are dropped.
fn merge_updates(
    old: HashMap<u64, (ModProfile, UpdateNeed)>,
    fresh: HashMap<u64, (ModProfile, UpdateNeed)>,
    failed: &HashSet<u64>,
) -> HashMap<u64, (ModProfile, UpdateNeed)> {
    let mut merged = fresh;
    for (id, entry) in old {
        if failed.contains(&id) {
            merged.entry(id).or_insert(entry);
        }
    }
    merged
}

/// Once per launch: flag GameBanana mods whose newest file is newer than ours,
/// and open the update prompt when there are some.
pub(super) fn check_updates(ui: &AppWindow, app: &mut App) {
    run_check_updates(ui, app, false);
}

/// The player asked on My mods: check again and tell them where it stands.
/// Never starts a download; updates found are offered as usual.
pub fn check_updates_now(ui: &AppWindow, app: &mut App) {
    if app.store.updates_checking {
        return;
    }
    app.clear_notice();
    crate::show_notice(ui, app);
    run_check_updates(ui, app, true);
}

fn run_check_updates(ui: &AppWindow, app: &mut App, manual: bool) {
    if app.store.updates_checking {
        return;
    }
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
        if manual {
            app.say_code("updates-none", "");
            crate::show_notice(ui, app);
        }
        return;
    }
    app.store.updates_checking = true;
    ui.set_updates_checking(true);
    let total = mods.len();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let (updates, failed) = check_mods(&mods, |id| gamebanana::profile(id).ok());
        on_ui(&weak, move |ui, app| {
            app.store.updates_checking = false;
            ui.set_updates_checking(false);
            let mut updates = updates;
            for (id, asked) in &mods {
                if !same_files(app, *id, asked) {
                    updates.remove(id);
                }
            }
            let any = !updates.is_empty();
            let old = std::mem::take(&mut app.store.updates);
            app.store.updates = merge_updates(old, updates, &failed);
            crate::refresh_library(ui, app);
            if any {
                ui.set_updates_open(true);
            }
            let failed_count = failed.len();
            if failed_count == total {
                if app.notice.is_none() {
                    // Not an error to dismiss: it goes by itself.
                    app.say_code("updates-unchecked", "");
                    crate::show_notice(ui, app);
                }
            } else if failed_count > 0 {
                crate::log::line(&format!(
                    "update check: {failed_count} mod(s) could not be read"
                ));
                if manual && !any {
                    app.say_code("updates-partial", "");
                    crate::show_notice(ui, app);
                }
            } else if manual && !any {
                app.say_code("updates-current", "");
                crate::show_notice(ui, app);
            }
        });
    });
}

/// The player asked on a mod's sheet: check that one installed mod (its
/// library id). The sheet shows "checking", then "current", "error" or, when
/// an update was found, "" with the Update button.
pub fn check_one(ui: &AppWindow, app: &mut App, id: &str) {
    let Some(Source::GameBanana {
        mod_id, file_ids, ..
    }) = app
        .lib
        .mods
        .iter()
        .find(|m| m.id == id)
        .map(|m| m.source.clone())
    else {
        return;
    };
    if file_ids.is_empty() || ui.get_detail_check() == "checking" {
        return;
    }
    ui.set_detail_check("checking".into());
    let shown = id.to_string();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let asked = [(mod_id, file_ids)];
        let (fresh, failed) = check_mods(&asked, |id| gamebanana::profile(id).ok());
        on_ui(&weak, move |ui, app| {
            let state = if same_files(app, mod_id, &asked[0].1) {
                apply_one(&mut app.store.updates, mod_id, fresh, &failed)
            } else {
                "current"
            };
            crate::refresh_library(ui, app);
            if ui.get_detail_mod() == shown.as_str() {
                ui.set_detail_check(state.into());
                let update = app.store.updates.get(&mod_id);
                ui.set_detail_updatable(update.is_some());
                // Update takes its files from the sheet's page: load it again
                // when it failed, or changed since the sheet opened.
                let shown = app.store.profile.as_ref().map(|p| &p.files);
                if update.is_some_and(|(p, _)| Some(&p.files) != shown) {
                    open(ui, app, mod_id);
                }
            }
        });
    });
}

/// One mod's check into the known updates. A page that could not be read
/// keeps what was known ("error"); "" means an update was found.
fn apply_one(
    updates: &mut HashMap<u64, (ModProfile, UpdateNeed)>,
    id: u64,
    mut fresh: HashMap<u64, (ModProfile, UpdateNeed)>,
    failed: &HashSet<u64>,
) -> &'static str {
    if failed.contains(&id) {
        return "error";
    }
    match fresh.remove(&id) {
        Some(hit) => {
            updates.insert(id, hit);
            ""
        }
        None => {
            updates.remove(&id);
            "current"
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gamebanana::Sort;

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
                added: 0,
                author: String::new(),
                sensitive: false,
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
        assert_eq!(failed.len(), 1);
        assert!(failed.contains(&3));
        assert_eq!(found.len(), 2);
        assert!(matches!(found[&1].1, UpdateNeed::Auto(_)));
        assert_eq!(found[&2].1, UpdateNeed::Choose);

        let (found, failed) = check_mods(&mods, |_| None);
        assert!(found.is_empty());
        assert_eq!(failed.len(), mods.len());

        let (found, failed) = check_mods(&[], |_| None);
        assert!(found.is_empty());
        assert!(failed.is_empty());
    }

    #[test]
    fn one_mod_check_says_where_it_stands() {
        use super::{UpdateNeed, apply_one};
        use crate::gamebanana::{ModProfile, ModSummary};
        let profile = || ModProfile {
            summary: ModSummary {
                id: 1,
                name: String::new(),
                thumb: None,
                category: String::new(),
                subcategory: String::new(),
                downloads: 0,
                likes: 0,
                updated: 0,
                added: 0,
                author: String::new(),
                sensitive: false,
            },
            text: String::new(),
            images: Vec::new(),
            files: Vec::new(),
            audio: None,
        };
        let mut known = HashMap::from([(1, (profile(), UpdateNeed::Choose))]);
        // Unreadable page: the known update stays.
        let state = apply_one(&mut known, 1, HashMap::new(), &HashSet::from([1]));
        assert_eq!(state, "error");
        assert!(known.contains_key(&1));
        // Read, nothing new: up to date, the old entry goes.
        assert_eq!(
            apply_one(&mut known, 1, HashMap::new(), &HashSet::new()),
            "current"
        );
        assert!(known.is_empty());
        // Read, an update: kept, and other mods are not touched.
        known.insert(2, (profile(), UpdateNeed::Choose));
        let fresh = HashMap::from([(1, (profile(), UpdateNeed::Choose))]);
        assert_eq!(apply_one(&mut known, 1, fresh, &HashSet::new()), "");
        assert!(known.contains_key(&1) && known.contains_key(&2));
    }

    #[test]
    fn a_failed_page_keeps_the_update_already_known() {
        use super::{UpdateNeed, merge_updates};
        use crate::gamebanana::{GbFile, ModProfile, ModSummary};
        let profile = |id: u64| ModProfile {
            summary: ModSummary {
                id,
                name: String::new(),
                thumb: None,
                category: String::new(),
                subcategory: String::new(),
                downloads: 0,
                likes: 0,
                updated: 0,
                added: 0,
                author: String::new(),
                sensitive: false,
            },
            text: String::new(),
            images: Vec::new(),
            files: vec![GbFile {
                id: 10,
                name: String::new(),
                size: 0,
                url: String::new(),
                md5: String::new(),
                added: 0,
            }],
            audio: None,
        };
        let old = HashMap::from([
            (1, (profile(1), UpdateNeed::Choose)),
            (2, (profile(2), UpdateNeed::Choose)),
            (3, (profile(3), UpdateNeed::Choose)),
        ]);
        let fresh = HashMap::from([(4, (profile(4), UpdateNeed::Choose))]);
        let merged = merge_updates(old, fresh, &HashSet::from([1]));
        // 1 could not be read: what was known stays.
        assert!(merged.contains_key(&1));
        // 2 was read and has no update now; 3 is not checked anymore.
        assert!(!merged.contains_key(&2));
        assert!(!merged.contains_key(&3));
        // 4 was found by this check.
        assert!(merged.contains_key(&4));
    }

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
}
