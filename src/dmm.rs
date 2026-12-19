//! Take over installs made by Deadlock Mod Manager (`.dmm.json`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::classify::{self, Kind};
use crate::game::GamePaths;
use crate::library::{Library, Source};
use crate::vpk;

const MANIFEST: &str = ".dmm.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DmmMod {
    pub key: String,
    pub enabled: bool,
    pub order: u32,
    /// Absolute paths, enabled (`currentVpks`) or disabled, may not exist.
    pub vpks: Vec<PathBuf>,
}

/// Read `addons/.dmm.json`. Returns `None` when the file is missing or not
/// in the expected shape; individual entries without VPKs are skipped.
pub fn read(addons: &Path) -> Option<Vec<DmmMod>> {
    let text = fs::read_to_string(addons.join(MANIFEST)).ok()?;
    let root: Value = serde_json::from_str(&text).ok()?;
    let mods = root.get("mods")?.as_object()?;

    let mut out = Vec::new();
    for (key, entry) in mods {
        let enabled = entry
            .get("enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let order = entry.get("order").and_then(Value::as_u64).unwrap_or(0) as u32;
        let mut vpks = Vec::new();
        for field in ["currentVpks", "disabledVpks"] {
            let Some(list) = entry.get(field).and_then(Value::as_array) else {
                continue;
            };
            for item in list {
                let Some(raw) = item.as_str() else { continue };
                let resolved = resolve(addons, raw);
                if !vpks.contains(&resolved) {
                    vpks.push(resolved);
                }
            }
        }
        if vpks.is_empty() {
            continue;
        }
        out.push(DmmMod {
            key: key.clone(),
            enabled,
            order,
            vpks,
        });
    }
    Some(out)
}

fn resolve(addons: &Path, raw: &str) -> PathBuf {
    let path = Path::new(raw);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        addons.join(path)
    }
}

/// Adopt every DMM mod whose VPK files still exist: move the files into our
/// store, keep enabled/order, take names from `names` (GameBanana profile;
/// `None` offline) and finally re-sync the addons folder.
pub fn adopt(
    lib: &mut Library,
    game: &GamePaths,
    mods: Vec<DmmMod>,
    names: &dyn Fn(u64) -> Option<(String, String)>,
) -> io::Result<usize> {
    let mut adopted = 0;
    let mut adopted_ids = Vec::new();

    for (index, dmm) in mods.into_iter().enumerate() {
        let files: Vec<PathBuf> = dmm.vpks.iter().filter(|p| p.is_file()).cloned().collect();
        if files.is_empty() {
            continue;
        }

        let gb_id = dmm.key.parse::<u64>().ok();
        if let Some(mod_id) = gb_id
            && lib.mods.iter().any(
                |m| matches!(&m.source, Source::GameBanana { mod_id: id, .. } if *id == mod_id),
            )
        {
            continue;
        }

        let mut paths = Vec::new();
        for file in &files {
            paths.extend(vpk::list_paths(file).unwrap_or_default());
        }

        let (name, kind, hero, source) = match gb_id {
            Some(mod_id) => {
                let (name, category) =
                    names(mod_id).unwrap_or_else(|| (format!("Mod {mod_id}"), String::new()));
                let kind = classify::kind_from_category(&category)
                    .unwrap_or_else(|| classify::kind_from_paths(&paths));
                (
                    name,
                    kind,
                    classify::hero_from_paths(&paths),
                    Source::GameBanana {
                        mod_id,
                        file_ids: Vec::new(),
                        version: files.first().map_or(0, |f| crate::library::file_date(f)),
                    },
                )
            }
            None => {
                let kind = classify::kind_from_paths(&paths);
                (
                    dmm.key.clone(),
                    kind,
                    classify::hero_from_paths(&paths),
                    Source::Local,
                )
            }
        };

        let order = if dmm.order == 0 {
            (index + 1) as u32
        } else {
            dmm.order
        };
        let id = lib.add(&name, kind, hero.as_deref(), source, files)?;
        if let Some(installed) = lib.mods.iter_mut().find(|m| m.id == id) {
            installed.enabled = dmm.enabled;
            installed.order = order;
        }
        adopted_ids.push(id);
        adopted += 1;
    }

    // One enabled skin per hero, lowest order wins (same rule as set_enabled).
    let mut ordered: Vec<usize> = (0..lib.mods.len())
        .filter(|&i| adopted_ids.contains(&lib.mods[i].id))
        .collect();
    ordered.sort_by_key(|&i| lib.mods[i].order);
    let mut seen: Vec<String> = Vec::new();
    for i in ordered {
        let installed = &lib.mods[i];
        if !installed.enabled || installed.kind != Kind::Skin {
            continue;
        }
        let Some(hero) = installed.hero.as_deref() else {
            continue;
        };
        let hero = hero.to_ascii_lowercase();
        if seen.contains(&hero) {
            lib.mods[i].enabled = false;
        } else {
            seen.push(hero);
        }
    }

    let manifest = game.addons().join(MANIFEST);
    if manifest.is_file() {
        let adopted_marker = game.addons().join(".dmm.json.cursed-adopted");
        if adopted_marker.exists() {
            fs::remove_file(&adopted_marker)?;
        }
        fs::rename(&manifest, &adopted_marker)?;
    }

    crate::game::ensure_closed()?;
    lib.save()?;
    lib.sync_checked(game)?;
    Ok(adopted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<DmmMod> {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join(MANIFEST),
            include_str!("../tests/fixtures/dmm.json"),
        )
        .unwrap();
        let mods = read(tmp.path()).unwrap();
        // The fixture must stay in DMM's real shape (version + mods map).
        let root: Value = serde_json::from_str(include_str!("../tests/fixtures/dmm.json")).unwrap();
        assert_eq!(root.get("version").and_then(Value::as_u64), Some(1));
        assert!(root.get("mods").and_then(Value::as_object).is_some());
        assert_eq!(mods.len(), 2);
        assert_eq!(mods[0].key, "691764");
        assert!(mods[0].enabled);
        assert_eq!(mods[0].order, 1);
        assert_eq!(mods[0].vpks[0], tmp.path().join("pak01_dir.vpk"));
        assert_eq!(mods[1].key, "local-abc");
        assert!(!mods[1].enabled);
        assert_eq!(mods[1].vpks[0], tmp.path().join("disabled/pak02_dir.vpk"));
        mods
    }

    #[test]
    fn reads_manifest() {
        assert_eq!(fixture().len(), 2);
        assert!(read(Path::new("/nowhere/at/all")).is_none());
    }

    #[test]
    fn adopt_moves_and_reenables() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        let addons = game.addons();
        fs::create_dir_all(addons.join("disabled")).unwrap();
        let enabled_vpk =
            crate::vpk::synthetic(&[("materials/models/heroes/haze/haze.vmat_c", b"haze")]);
        let disabled_vpk = crate::vpk::synthetic(&[("sounds/hero.vsnd_c", b"sound")]);
        fs::write(addons.join("pak01_dir.vpk"), &enabled_vpk).unwrap();
        fs::write(addons.join("disabled/pak02_dir.vpk"), &disabled_vpk).unwrap();
        fs::write(
            addons.join(MANIFEST),
            include_str!("../tests/fixtures/dmm.json"),
        )
        .unwrap();

        let mods = read(&addons).unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        let names = |id: u64| {
            (id == 691764).then(|| ("Haze black recolor".to_string(), "Skins".to_string()))
        };
        let adopted = adopt(&mut lib, &game, mods, &names).unwrap();
        assert_eq!(adopted, 2);

        // Enabled mod is back in the addons folder, contents intact.
        let placed = fs::read(addons.join("pak01_dir.vpk")).unwrap();
        assert_eq!(placed, enabled_vpk);

        let haze = lib
            .mods
            .iter()
            .find(|m| matches!(&m.source, Source::GameBanana { mod_id: 691764, .. }))
            .expect("GameBanana mod adopted");
        assert_eq!(haze.name, "Haze black recolor");
        assert_eq!(haze.kind, Kind::Skin);
        assert_eq!(haze.hero.as_deref(), Some("haze"));
        assert!(haze.enabled);
        assert_eq!(haze.order, 1);
        assert!(matches!(
            &haze.source,
            Source::GameBanana {
                file_ids,
                version,
                ..
            } if file_ids.is_empty() && *version > 0
        ));

        let local = lib
            .mods
            .iter()
            .find(|m| matches!(m.source, Source::Local))
            .expect("local mod adopted");
        assert_eq!(local.kind, Kind::Audio);
        assert!(!local.enabled);
        assert_eq!(local.order, 2);
        assert!(local.vpks[0].stored.is_file());
        assert_eq!(fs::read(&local.vpks[0].stored).unwrap(), disabled_vpk);

        // Disabled mod is stored only, not placed in addons.
        assert!(!addons.join("pak02_dir.vpk").exists());
        assert_eq!(lib.mods.iter().filter(|m| m.enabled).count(), 1);

        assert!(!addons.join(MANIFEST).exists());
        assert!(addons.join(".dmm.json.cursed-adopted").is_file());
    }

    #[test]
    fn adopt_offline_names() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        let addons = game.addons();
        fs::create_dir_all(&addons).unwrap();
        fs::write(
            addons.join("pak01_dir.vpk"),
            crate::vpk::synthetic(&[("panorama/hud/x.vxml_c", b"hud")]),
        )
        .unwrap();
        fs::write(
            addons.join(MANIFEST),
            include_str!("../tests/fixtures/dmm.json"),
        )
        .unwrap();

        let mods = read(&addons).unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        adopt(&mut lib, &game, mods, &|_| None).unwrap();

        let gb = lib
            .mods
            .iter()
            .find(|m| matches!(m.source, Source::GameBanana { .. }))
            .unwrap();
        assert_eq!(gb.name, "Mod 691764");
        assert_eq!(gb.kind, Kind::Ui);
        assert_eq!(gb.hero, None);
    }

    #[test]
    fn adopt_is_idempotent_and_skips_missing_files() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        let addons = game.addons();
        fs::create_dir_all(&addons).unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();

        // A manifest entry whose files no longer exist is ignored.
        let missing = vec![DmmMod {
            key: "999".into(),
            enabled: true,
            order: 1,
            vpks: vec![addons.join("pak01_dir.vpk")],
        }];
        assert_eq!(adopt(&mut lib, &game, missing, &|_| None).unwrap(), 0);

        // A GameBanana mod already in the library is skipped, not duplicated.
        fs::write(
            addons.join("pak01_dir.vpk"),
            crate::vpk::synthetic(&[("materials/x.vmat_c", b"x")]),
        )
        .unwrap();
        let again = vec![DmmMod {
            key: "691764".into(),
            enabled: true,
            order: 1,
            vpks: vec![addons.join("pak01_dir.vpk")],
        }];
        assert_eq!(adopt(&mut lib, &game, again, &|_| None).unwrap(), 1);

        fs::write(
            addons.join("pak01_dir.vpk"),
            crate::vpk::synthetic(&[("materials/x.vmat_c", b"x")]),
        )
        .unwrap();
        let duplicate = vec![DmmMod {
            key: "691764".into(),
            enabled: true,
            order: 2,
            vpks: vec![addons.join("pak01_dir.vpk")],
        }];
        assert_eq!(adopt(&mut lib, &game, duplicate, &|_| None).unwrap(), 0);
        assert_eq!(
            lib.mods
                .iter()
                .filter(|m| matches!(&m.source, Source::GameBanana { mod_id: 691764, .. }))
                .count(),
            1
        );
    }
}
