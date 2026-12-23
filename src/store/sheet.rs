//! Mod sheet: the detail page, its files, previews and install button.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::gamebanana::{self, GbFile, ModSummary};
use crate::{App, AppWindow, FileRow, images, on_ui};

use super::DETAIL_IMAGES;
use super::downloads::{show_downloads, start_download};
use super::page::{count, day, installed_ids};

/// Load one preview at full size for the enlarged view.
pub(super) fn zoom(ui: &AppWindow, app: &App, index: usize) {
    ui.set_detail_big(Default::default());
    let Some(url) = app
        .store
        .profile
        .as_ref()
        .and_then(|p| p.images.get(index).cloned())
    else {
        return;
    };
    let (detail, veiled) = (app.store.detail, ui.get_detail_veiled());
    // Arrow keys can outrun the network: only the last picture asked for shows.
    static ZOOM: AtomicU64 = AtomicU64::new(0);
    let turn = ZOOM.fetch_add(1, Ordering::Relaxed) + 1;
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Ok(mut pixels) = images::full(&url) else {
            return;
        };
        if veiled {
            pixels = images::veil(&pixels);
        }
        on_ui(&weak, move |ui, app| {
            if app.store.detail == detail
                && ui.get_detail_veiled() == veiled
                && ZOOM.load(Ordering::Relaxed) == turn
            {
                ui.set_detail_big(slint::Image::from_rgba8(pixels));
            }
        });
    });
}

/// Whether a mod's pictures are veiled: GameBanana marks it adult or
/// suggestive, the player keeps the veil on, and did not lift it for this mod.
pub(crate) fn veiled(app: &App, summary: &ModSummary) -> bool {
    summary.sensitive && !app.settings.show_sensitive && !app.store.revealed.contains(&summary.id)
}

/// The same for an installed mod. One whose rating is not known yet is veiled.
pub(crate) fn mod_veiled(app: &App, m: &crate::library::InstalledMod) -> bool {
    match m.source {
        crate::library::Source::GameBanana { mod_id, .. } => {
            m.sensitive != Some(false)
                && !app.settings.show_sensitive
                && !app.store.revealed.contains(&mod_id)
        }
        crate::library::Source::Local => false,
    }
}

/// The previews of the mod on the sheet, veiled or not, the first one big.
pub(super) fn show_images(ui: &AppWindow, app: &App) {
    let Some(profile) = &app.store.profile else {
        return;
    };
    let veiled = veiled(app, &profile.summary);
    ui.set_detail_veiled(veiled);
    ui.set_detail_images(ModelRc::new(VecModel::<slint::Image>::default()));
    zoom(ui, app, 0);
    let urls: Vec<String> = profile.images.iter().take(DETAIL_IMAGES).cloned().collect();
    let detail = app.store.detail;
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for url in urls {
            // One that fails keeps its place, empty: the strip follows `images`.
            let pixels = images::thumb(&url).ok().map(|p| match veiled {
                true => images::veil(&p),
                false => p,
            });
            on_ui(&weak, move |ui, app| {
                // A newer mod, or the veil lifted meanwhile: that load owns the list.
                if app.store.detail != detail || ui.get_detail_veiled() != veiled {
                    return;
                }
                let model = ui.get_detail_images();
                if let Some(vec) = model.as_any().downcast_ref::<VecModel<slint::Image>>() {
                    vec.push(pixels.map(slint::Image::from_rgba8).unwrap_or_default());
                }
            });
        }
    });
}

/// Play or stop the preview clip of the sound mod on screen.
pub(super) fn listen(ui: &AppWindow, app: &mut App) {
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
    ui.set_detail_veiled(false);
    ui.set_detail_files(ModelRc::default());
    ui.set_detail_picked_kb(0.0);
    app.store.stop_audio();
    ui.set_detail_playing(false);
    ui.set_detail_audio(false);
    ui.set_detail_updatable(
        installed_ids(app).contains(&id) && app.store.updates.contains_key(&id),
    );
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
            show_images(ui, app);
        });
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

pub(super) fn show_files(ui: &AppWindow, app: &App) {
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
    let picked: f32 = rows.iter().filter(|r| r.checked).map(|r| r.size_kb).sum();
    ui.set_detail_picked_kb(picked);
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

pub(super) fn install(ui: &AppWindow, app: &mut App) {
    let Some(profile) = app.store.profile.clone() else {
        // Its page did not load: say so rather than ignore the click.
        app.say_error("updates-unchecked", "");
        return crate::show_notice(ui, app);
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
    // An earlier "pick a file" must not stay over the download. An update stays
    // "updatable" until it is in: the button that shows its progress needs it.
    app.clear_notice();
    crate::show_notice(ui, app);
    if start_download(ui, app, profile, files) {
        ui.set_detail_installed(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn readable_names() {
        assert_eq!(readable_name("yamato_red_d0d08.rar"), "yamato red");
        assert_eq!(
            readable_name("yamato_remodel_base_corlor.zip"),
            "yamato remodel base corlor"
        );
        assert_eq!(readable_name("Haze-Skin_v2.7z"), "Haze Skin v2");
        assert_eq!(readable_name("mod.vpk"), "mod");
    }

    #[test]
    #[ignore = "needs network and ffprobe"]
    fn a_real_preview_is_a_playable_file() {
        use crate::gamebanana::{self, Sort};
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
}
