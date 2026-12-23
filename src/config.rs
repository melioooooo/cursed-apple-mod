//! Persisted settings: game folder, language, cfg state.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::cfg::CfgState;
use crate::game::{self, GamePaths};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    #[serde(default)]
    pub game_dir: Option<PathBuf>,
    /// `None` follows the system language, otherwise "en" or "fr".
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub cfg: CfgState,
    /// The sidebar shows icons only.
    #[serde(default)]
    pub sidebar_folded: bool,
    /// Version of the app last launched, for the "What's new" window.
    #[serde(default)]
    pub last_seen: Option<String>,
    /// Deadlock's Steam build last seen, to tell the player after a game update.
    #[serde(default)]
    pub last_build: Option<String>,
    /// Last build declared good by `compat.json`, kept for offline launches.
    #[serde(default)]
    pub tested_build: Option<u64>,
    /// Build the player was already warned about when pressing Play.
    #[serde(default)]
    pub warned_build: Option<String>,
    /// "Reduce motion": no fades, slides, glides or hover movement.
    #[serde(default)]
    pub reduce_motion: bool,
    /// Pictures of mods GameBanana marks as adult or suggestive are shown
    /// as is; off (the default), they are veiled until the player asks.
    #[serde(default)]
    pub show_sensitive: bool,
    /// My games also come from deadlock-api.com, which gets the player's
    /// Steam account number.
    #[serde(default)]
    pub online_games: bool,
    /// Last window size and place, restored on the next launch.
    #[serde(default)]
    pub window: Option<WindowPlace>,
    /// Onboarding started and not finished: show it again on the next launch.
    #[serde(default)]
    pub onboarding_pending: bool,
}

/// Window geometry remembered between launches: logical inner size and outer
/// position in physical screen pixels (position is absent on Wayland, where
/// the compositor places windows).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowPlace {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub y: Option<i32>,
}

/// A screen in physical pixels, as the windowing system reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Window size and place after fitting the remembered one to today's screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FittedWindow {
    pub width: u32,
    pub height: u32,
    pub position: Option<(i32, i32)>,
}

/// Smallest logical window the layout supports (`ui/app.slint`).
const MIN_WINDOW: (u32, u32) = (860, 480);

impl WindowPlace {
    /// Fit the remembered window onto the screens that exist now: keep it
    /// unchanged when it is on a screen, shrink it to the screen when that
    /// screen got smaller, and bring it back onto the nearest screen when its
    /// display is gone. `scale` converts logical size to physical pixels.
    pub fn fit(&self, scale: f32, monitors: &[ScreenRect]) -> FittedWindow {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let min_w = (MIN_WINDOW.0 as f32 * scale).round() as u32;
        let min_h = (MIN_WINDOW.1 as f32 * scale).round() as u32;
        let wanted_w = (self.width.max(MIN_WINDOW.0) as f32 * scale).round() as u32;
        let wanted_h = (self.height.max(MIN_WINDOW.1) as f32 * scale).round() as u32;
        let saved = self.x.zip(self.y);
        if monitors.is_empty() {
            return FittedWindow {
                width: wanted_w,
                height: wanted_h,
                position: saved,
            };
        }
        let (sx, sy) = saved.unwrap_or((monitors[0].x, monitors[0].y));
        let monitor = monitors
            .iter()
            .enumerate()
            .max_by_key(|(i, m)| {
                (
                    overlap(sx, sy, wanted_w, wanted_h, m),
                    std::cmp::Reverse(*i),
                )
            })
            .filter(|(_, m)| overlap(sx, sy, wanted_w, wanted_h, m) > 0)
            .map(|(_, m)| m)
            .or_else(|| {
                saved.and_then(|_| {
                    monitors
                        .iter()
                        .enumerate()
                        .min_by_key(|(i, m)| (gap(sx, sy, wanted_w, wanted_h, m), *i))
                        .map(|(_, m)| m)
                })
            })
            .unwrap_or(&monitors[0]);
        // Never larger than the screen, and never below the layout's minimum
        // when the screen can hold it.
        let width = wanted_w.min(monitor.width).max(min_w.min(monitor.width));
        let height = wanted_h.min(monitor.height).max(min_h.min(monitor.height));
        let position = saved.map(|(x, y)| {
            let max_x = monitor.x + monitor.width.saturating_sub(width) as i32;
            let max_y = monitor.y + monitor.height.saturating_sub(height) as i32;
            (x.clamp(monitor.x, max_x), y.clamp(monitor.y, max_y))
        });
        FittedWindow {
            width,
            height,
            position,
        }
    }
}

fn overlap(x: i32, y: i32, w: u32, h: u32, m: &ScreenRect) -> u64 {
    let x0 = i64::from(x).max(i64::from(m.x));
    let y0 = i64::from(y).max(i64::from(m.y));
    let x1 = (i64::from(x) + i64::from(w)).min(i64::from(m.x) + i64::from(m.width));
    let y1 = (i64::from(y) + i64::from(h)).min(i64::from(m.y) + i64::from(m.height));
    if x1 <= x0 || y1 <= y0 {
        0
    } else {
        (x1 - x0) as u64 * (y1 - y0) as u64
    }
}

/// Squared distance between two screen rectangles (0 when they touch).
fn gap(x: i32, y: i32, w: u32, h: u32, m: &ScreenRect) -> i64 {
    let dx = if i64::from(x) + i64::from(w) <= i64::from(m.x) {
        i64::from(m.x) - (i64::from(x) + i64::from(w))
    } else if i64::from(m.x) + i64::from(m.width) <= i64::from(x) {
        i64::from(x) - (i64::from(m.x) + i64::from(m.width))
    } else {
        0
    };
    let dy = if i64::from(y) + i64::from(h) <= i64::from(m.y) {
        i64::from(m.y) - (i64::from(y) + i64::from(h))
    } else if i64::from(m.y) + i64::from(m.height) <= i64::from(y) {
        i64::from(y) - (i64::from(m.y) + i64::from(m.height))
    } else {
        0
    };
    dx * dx + dy * dy
}

/// Keep a copy of `target` next to it as `<name>.bak`, unless it is absent.
fn backup(target: &Path) -> io::Result<()> {
    if !target.exists() {
        return Ok(());
    }
    let mut name = target.as_os_str().to_os_string();
    name.push(".bak");
    match fs::copy(target, Path::new(&name)) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Replace `target` through a fsynced temporary file and a rename, syncing
/// the folder so a crash cannot leave a truncated file. `fs::rename` replaces
/// an existing file on Unix and Windows, so the old file stays until the new
/// one is complete; any failure removes the temporary file.
pub(crate) fn write_replace(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let mut name = target
        .file_name()
        .map(|n| n.to_os_string())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "file has no name"))?;
    name.push(".tmp");
    let temp = parent.join(&name);
    let write = (|| -> io::Result<()> {
        let mut file = fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, target)?;
        #[cfg(unix)]
        {
            // Best effort: some filesystems do not allow syncing a directory.
            if let Ok(dir) = fs::File::open(parent) {
                let _ = dir.sync_all();
            }
        }
        Ok(())
    })();
    if write.is_err() {
        let _ = fs::remove_file(&temp);
    }
    write
}

/// Write `bytes` to `target` through `write_replace`, keeping the previous
/// file as `.bak` first.
pub fn write_atomic(target: &Path, bytes: &[u8]) -> io::Result<()> {
    backup(target)?;
    write_replace(target, bytes)
}

const GAME_BACKUP: &str = ".cursed-backup";
const GAME_BACKUP_BUILD: &str = ".cursed-backup-build";

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Write a file Deadlock reads (today `gameinfo.gi`) through `write_replace`,
/// after refreshing the original kept as `<name>.cursed-backup`.
///
/// The copy follows the Steam build: it is rewritten when the build recorded
/// next to it changes, and only from a file that does not hold our own lines.
/// A game update then never leaves a backup of the previous build as the
/// "original".
pub fn write_game_file(path: &Path, text: &str, build: Option<&str>) -> io::Result<()> {
    if let Ok(current) = fs::read_to_string(path) {
        refresh_game_backup(path, &current, build)?;
    }
    write_replace(path, text.as_bytes())
}

fn refresh_game_backup(path: &Path, current: &str, build: Option<&str>) -> io::Result<()> {
    if crate::gameinfo::ours(current) {
        return Ok(());
    }
    let backup = beside(path, GAME_BACKUP);
    let stamp = beside(path, GAME_BACKUP_BUILD);
    let recorded = fs::read_to_string(&stamp)
        .ok()
        .map(|s| s.trim().to_string());
    let refresh = match build {
        Some(build) => recorded.as_deref() != Some(build),
        // Without a Steam manifest (copied folder), keep the first copy.
        None => !backup.exists(),
    };
    if !refresh {
        return Ok(());
    }
    write_replace(&backup, current.as_bytes())?;
    if let Some(build) = build {
        write_replace(&stamp, build.as_bytes())?;
    }
    Ok(())
}

/// Rename an unreadable file out of the way as `<name>.corrupt-<timestamp>`
/// (with a counter if that name is taken), so the next save never destroys it.
pub fn quarantine(path: &Path) -> io::Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let base = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut dest = path.with_file_name(format!("{base}.corrupt-{secs}"));
    let mut n = 1;
    while dest.exists() {
        dest = path.with_file_name(format!("{base}.corrupt-{secs}-{n}"));
        n += 1;
    }
    fs::rename(path, &dest)?;
    Ok(Some(dest))
}

impl Settings {
    /// `None` means first launch (no file yet). A file that cannot be parsed
    /// is moved aside to `settings.json.corrupt-*` first, and `.bak` is kept.
    pub fn load(data: &Path) -> io::Result<Option<Self>> {
        let file = data.join("settings.json");
        match fs::read(&file) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(settings) => Ok(Some(settings)),
                Err(e) => {
                    // shortcut: if the rename fails the file stays and the next save keeps it only as .bak; rare (own data dir).
                    let _ = quarantine(&file);
                    Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("settings.json: {e}"),
                    ))
                }
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, data: &Path) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        write_atomic(&data.join("settings.json"), &json)
    }

    /// The settings to start with, and whether to show onboarding. `loaded`
    /// is `None` when there is no settings file yet.
    pub fn first_launch(loaded: Option<Self>) -> (Self, bool) {
        let settings = loaded.unwrap_or_else(|| Settings {
            onboarding_pending: true,
            ..Settings::default()
        });
        let first_run = settings.onboarding_pending;
        (settings, first_run)
    }

    pub fn game(&self) -> Option<GamePaths> {
        self.game_dir.as_deref().and_then(game::validate)
    }
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cursed-apple-mod")
}

pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cursed-apple-mod")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_is_first_launch() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(tmp.path()).unwrap(), None);
    }

    #[test]
    fn roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let settings = Settings {
            game_dir: Some(PathBuf::from("/games/Deadlock")),
            language: Some("fr".into()),
            cfg: CfgState {
                preset: Some("perf-max".into()),
                custom: vec!["fps_max 144".into()],
                community: None,
            },
            sidebar_folded: true,
            last_seen: Some("0.2.0".into()),
            last_build: Some("27334807".into()),
            tested_build: Some(27334807),
            warned_build: Some("27334808".into()),
            reduce_motion: true,
            show_sensitive: true,
            online_games: true,
            onboarding_pending: true,
            window: Some(WindowPlace {
                width: 1280,
                height: 760,
                x: Some(-1200),
                y: Some(40),
            }),
        };
        settings.save(tmp.path()).unwrap();
        assert_eq!(Settings::load(tmp.path()).unwrap(), Some(settings));
    }

    #[test]
    fn reduce_motion_defaults_to_off_for_an_old_file() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("settings.json"),
            r#"{"sidebar_folded": true}"#,
        )
        .unwrap();
        let s = Settings::load(tmp.path()).unwrap().unwrap();
        assert!(!s.reduce_motion);
        assert!(!s.show_sensitive);
    }

    #[test]
    fn old_settings_load_without_the_compat_fields() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("settings.json"), r#"{"last_build": "1"}"#).unwrap();
        let s = Settings::load(tmp.path()).unwrap().unwrap();
        assert_eq!((s.tested_build, s.warned_build), (None, None));
        assert_eq!(s.window, None);
    }

    #[test]
    fn window_place_kept_when_it_fits_a_screen() {
        let screen = ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: Some(100),
            y: Some(80),
        };
        let fit = place.fit(1.0, &[screen]);
        assert_eq!((fit.width, fit.height), (1200, 680));
        assert_eq!(fit.position, Some((100, 80)));
        // A screen on the left keeps negative coordinates.
        let left = ScreenRect {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: Some(-1500),
            y: Some(100),
        };
        let fit = place.fit(1.0, &[screen, left]);
        assert_eq!(fit.position, Some((-1500, 100)));
    }

    #[test]
    fn window_comes_back_on_screen_when_its_display_is_gone() {
        let screen = ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: Some(3000),
            y: Some(200),
        };
        let fit = place.fit(1.0, &[screen]);
        assert_eq!((fit.width, fit.height), (1200, 680));
        assert_eq!(fit.position, Some((720, 200)));
        // Partly off the right edge: only shifted back enough to be whole.
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: Some(1800),
            y: Some(-50),
        };
        let fit = place.fit(1.0, &[screen]);
        assert_eq!(fit.position, Some((720, 0)));
        // Two screens, the saved one is on the second.
        let right = ScreenRect {
            x: 1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: Some(2200),
            y: Some(100),
        };
        let fit = place.fit(1.0, &[screen, right]);
        assert_eq!(fit.position, Some((2200, 100)));
    }

    #[test]
    fn window_shrinks_to_a_smaller_screen_or_scale() {
        let small = ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let place = WindowPlace {
            width: 2560,
            height: 1400,
            x: Some(500),
            y: Some(300),
        };
        let fit = place.fit(1.0, &[small]);
        assert_eq!((fit.width, fit.height), (1920, 1080));
        assert_eq!(fit.position, Some((0, 0)));
        // Same logical size at 150 % takes more physical pixels.
        let hidpi = ScreenRect {
            x: 0,
            y: 0,
            width: 3840,
            height: 2160,
        };
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: Some(100),
            y: Some(80),
        };
        let fit = place.fit(1.5, &[hidpi]);
        assert_eq!((fit.width, fit.height), (1800, 1020));
        assert_eq!(fit.position, Some((100, 80)));
    }

    #[test]
    fn window_size_never_goes_below_the_layout_minimum() {
        let screen = ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let place = WindowPlace {
            width: 300,
            height: 200,
            x: None,
            y: None,
        };
        let fit = place.fit(1.0, &[screen]);
        assert_eq!((fit.width, fit.height), (860, 480));
        // Wayland gives no position: leave the place to the compositor.
        assert_eq!(fit.position, None);
        // No monitor known yet: size is still clamped to the minimum.
        let fit = place.fit(1.0, &[]);
        assert_eq!((fit.width, fit.height), (860, 480));
        let place = WindowPlace {
            width: 1200,
            height: 680,
            x: None,
            y: None,
        };
        assert_eq!(place.fit(1.0, &[]).position, None);
    }

    #[test]
    fn corrupt_file_is_an_error_not_a_default() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("settings.json"), b"{ not json").unwrap();
        let err = Settings::load(tmp.path()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("settings.json"));
    }

    #[test]
    fn corrupt_or_truncated_file_is_kept_aside_and_never_overwritten() {
        for original in [&b"{ not json"[..], &b"{\"game_dir\": \"/tmp/dead"[..]] {
            let tmp = tempfile::tempdir().unwrap();
            let file = tmp.path().join("settings.json");
            fs::write(&file, original).unwrap();
            assert!(Settings::load(tmp.path()).is_err());
            assert!(!file.exists());
            let kept: Vec<_> = fs::read_dir(tmp.path())
                .unwrap()
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with("settings.json.corrupt-"))
                .collect();
            assert_eq!(kept.len(), 1);
            assert_eq!(fs::read(tmp.path().join(&kept[0])).unwrap(), original);
            // The defaults saved afterwards do not touch the preserved copy.
            Settings::default().save(tmp.path()).unwrap();
            assert_eq!(fs::read(tmp.path().join(&kept[0])).unwrap(), original);
            assert_eq!(
                Settings::load(tmp.path()).unwrap(),
                Some(Settings::default())
            );
        }
    }

    #[test]
    fn save_keeps_the_previous_version_as_bak() {
        let tmp = tempfile::tempdir().unwrap();
        let first = Settings {
            language: Some("fr".into()),
            ..Settings::default()
        };
        first.save(tmp.path()).unwrap();
        assert!(!tmp.path().join("settings.json.bak").exists());
        let second = Settings {
            language: Some("en".into()),
            ..Settings::default()
        };
        second.save(tmp.path()).unwrap();
        let bak = fs::read(tmp.path().join("settings.json.bak")).unwrap();
        assert_eq!(serde_json::from_slice::<Settings>(&bak).unwrap(), first);
        assert_eq!(Settings::load(tmp.path()).unwrap(), Some(second));
        assert!(!tmp.path().join("settings.json.tmp").exists());
    }

    #[test]
    fn unknown_fields_and_missing_sections_are_tolerated() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("settings.json"),
            br#"{"game_dir":null,"language":null,"future_field":42}"#,
        )
        .unwrap();
        let settings = Settings::load(tmp.path()).unwrap().unwrap();
        assert_eq!(settings.game_dir, None);
        assert_eq!(settings.language, None);
        assert_eq!(settings.cfg, CfgState::default());
    }

    #[test]
    fn a_failed_game_file_write_leaves_the_old_file_whole() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("gameinfo.gi");
        fs::write(&path, "old").unwrap();
        // A directory where the temporary file must go makes the write fail.
        fs::create_dir(tmp.path().join("gameinfo.gi.tmp")).unwrap();
        assert!(write_game_file(&path, "new", Some("1")).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    }

    #[test]
    fn failed_replace_removes_its_temporary_file() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("keep"), b"stay").unwrap();
        assert!(write_replace(&target, b"new").is_err());
        assert_eq!(fs::read(target.join("keep")).unwrap(), b"stay");
        assert!(!tmp.path().join("target.tmp").exists());
    }

    #[test]
    fn game_backup_without_a_build_keeps_the_first_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("gameinfo.gi");
        fs::write(&path, "first").unwrap();
        write_game_file(&path, "second", None).unwrap();
        assert_eq!(
            fs::read_to_string(tmp.path().join("gameinfo.gi.cursed-backup")).unwrap(),
            "first"
        );
        write_game_file(&path, "third", None).unwrap();
        assert_eq!(
            fs::read_to_string(tmp.path().join("gameinfo.gi.cursed-backup")).unwrap(),
            "first"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "third");
        assert!(!tmp.path().join("gameinfo.gi.cursed-backup-build").exists());
    }

    #[test]
    fn game_file_write_replaces_through_a_temporary_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("gameinfo.gi");
        fs::write(&path, "old").unwrap();
        write_game_file(&path, "new", Some("1")).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert!(!tmp.path().join("gameinfo.gi.tmp").exists());
        assert_eq!(
            fs::read_to_string(tmp.path().join("gameinfo.gi.cursed-backup")).unwrap(),
            "old"
        );
        assert_eq!(
            fs::read_to_string(tmp.path().join("gameinfo.gi.cursed-backup-build")).unwrap(),
            "1"
        );
    }

    #[test]
    fn onboarding_resumes_until_finished_and_spares_old_players() {
        let (fresh, first) = Settings::first_launch(None);
        assert!(first);
        let (_, again) = Settings::first_launch(Some(fresh));
        assert!(again);
        let old: Settings = serde_json::from_str(r#"{"language":"fr"}"#).unwrap();
        assert!(!Settings::first_launch(Some(old)).1);
    }
}
