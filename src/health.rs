//! Pre-launch checks and their repairs. Nothing here deletes a user's file:
//! a broken mod is only switched off.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::cfg::{self, CfgState};
use crate::classify::Kind;
use crate::game::GamePaths;
use crate::library::{InstalledMod, Library, Source};
use crate::{gameinfo, originals, vpk};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    /// A mod's stored file is gone or does not match its checksums.
    Damaged,
    /// The addons folder does not hold what the library says is enabled.
    OutOfSync,
    NotMounted,
    DmmOverlay,
    FpsMissing,
    // Warnings: they never block the Play button.
    DmmActive,
    Conflict,
    Outdated,
    /// A game update changed files that enabled mods replace.
    Touched,
    /// A pak we did not place sits in a lower slot and overrides a mod.
    Hidden,
    /// A mod holds no file the game reads (wrong folder inside the VPK).
    Unloadable,
    /// A recolor whose original mod is not installed: nothing uses its textures.
    NeedsBase,
    /// `gameinfo.gi` is missing or laid out in a way we cannot patch (a game
    /// update changed it): mods are not loaded and Repair cannot help.
    GameinfoUnknown,
    /// Steam is downloading or applying a Deadlock update: it will rewrite
    /// `gameinfo.gi` when it finishes.
    SteamUpdating,
    /// Deadlock closed soon after Play with mods on: maybe one makes it crash.
    QuickExit,
    /// Deadlock is newer than the last build `compat.json` declares checked.
    GameUntested,
}

impl Code {
    pub fn blocking(self) -> bool {
        !matches!(
            self,
            Code::DmmActive
                | Code::Conflict
                | Code::Outdated
                | Code::Touched
                | Code::Hidden
                | Code::Unloadable
                | Code::NeedsBase
                | Code::GameinfoUnknown
                | Code::SteamUpdating
                | Code::QuickExit
                | Code::GameUntested
        )
    }

    /// How the home page ranks it: 0 to fix before playing (Repair does it),
    /// 1 worth checking (playing works, a mod may not show), 2 for information.
    pub fn level(self) -> i32 {
        if self.blocking() {
            0
        } else if matches!(self, Code::Outdated | Code::SteamUpdating) {
            2
        } else {
            1
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Code::Damaged => "damaged",
            Code::OutOfSync => "out-of-sync",
            Code::NotMounted => "not-mounted",
            Code::DmmOverlay => "dmm-overlay",
            Code::FpsMissing => "fps-missing",
            Code::DmmActive => "dmm-active",
            Code::Conflict => "conflict",
            Code::Outdated => "outdated",
            Code::Touched => "touched",
            Code::Hidden => "hidden",
            Code::Unloadable => "unloadable",
            Code::NeedsBase => "needs-base",
            Code::GameinfoUnknown => "gameinfo-unknown",
            Code::SteamUpdating => "steam-updating",
            Code::QuickExit => "quick-exit",
            Code::GameUntested => "game-untested",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub code: Code,
    /// Mod name(s) concerned, empty when it is about the game folder; for
    /// `Outdated`, how many mods.
    pub subject: String,
    /// For `Conflict`, the mod that loses to `subject`.
    pub other: String,
    /// Library id, for `Damaged`.
    pub id: String,
}

fn problem(code: Code, subject: impl Into<String>) -> Problem {
    Problem {
        code,
        subject: subject.into(),
        other: String::new(),
        id: String::new(),
    }
}

/// Reads every enabled mod: run it off the UI thread.
pub fn check(game: &GamePaths, lib: &Library, state: &CfgState) -> Vec<Problem> {
    let mut found = Vec::new();
    let cache_file = lib.data().join(VERIFIED);
    let mut cache: HashMap<PathBuf, Stamp> = std::fs::read(&cache_file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let before = cache.clone();
    for m in lib.mods.iter().filter(|m| m.enabled) {
        if !m.vpks.iter().all(|v| verified(&v.stored, &mut cache)) {
            found.push(Problem {
                id: m.id.clone(),
                ..problem(Code::Damaged, &m.name)
            });
        }
    }
    if cache != before {
        let _ = std::fs::write(&cache_file, serde_json::to_vec(&cache).unwrap_or_default());
    }
    if !lib.synced(game) {
        found.push(problem(Code::OutOfSync, ""));
    }
    if crate::game::steam_state(game).is_some_and(|s| !s.ready) {
        found.push(problem(Code::SteamUpdating, ""));
    }
    let text = std::fs::read_to_string(game.gameinfo());
    if text.as_deref().map_or(true, |t| {
        gameinfo::ensure_addons(t).is_none() && !gameinfo::mounts_addons(t)
    }) {
        found.push(problem(Code::GameinfoUnknown, ""));
    }
    if let Ok(text) = text {
        if gameinfo::ensure_addons(&text).is_some() {
            found.push(problem(Code::NotMounted, ""));
        } else if gameinfo::patched(game, &text) != text {
            found.push(problem(Code::DmmOverlay, ""));
        }
        if *state != CfgState::default()
            && cfg::apply_convars(&text, &cfg::entries(state)).is_some_and(|t| t != text)
        {
            found.push(problem(Code::FpsMissing, ""));
        }
    }
    if game.addons().join(".dmm.json").exists() {
        found.push(problem(Code::DmmActive, ""));
    }
    let name = |id: &str| {
        lib.mods
            .iter()
            .find(|m| m.id == id)
            .map_or(id, |m| m.name.as_str())
            .to_string()
    };
    let mut pairs = Vec::new();
    for conflict in lib.conflicts().iter().filter(|c| !c.chosen) {
        for loser in &conflict.losers {
            let pair = (name(&conflict.winner), name(loser));
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    found.extend(pairs.into_iter().map(|(winner, loser)| Problem {
        other: loser.to_string(),
        ..problem(Code::Conflict, winner)
    }));
    found.extend(
        hidden(game, lib)
            .into_iter()
            .map(|s| problem(Code::Hidden, s)),
    );
    for m in lib.mods.iter().filter(|m| m.enabled) {
        if !m.vpks.iter().flat_map(|v| &v.files).any(|f| loadable(f)) {
            found.push(problem(Code::Unloadable, &m.name));
        }
    }
    found.extend(
        needs_base(game, lib)
            .into_iter()
            .map(|n| problem(Code::NeedsBase, n)),
    );
    let originals = originals::refresh(game, lib);
    let touched: Vec<&str> = lib
        .mods
        .iter()
        .filter(|m| m.enabled && originals.touched(&m.id))
        .map(|m| m.name.as_str())
        .collect();
    if !touched.is_empty() {
        found.push(problem(Code::Touched, some_names(&touched)));
    }
    // By date only: for the mods whose files could not be compared.
    let mut old = outdated(game, lib);
    old.retain(|m| !originals.knows(&m.id));
    if !old.is_empty() {
        found.push(problem(Code::Outdated, old.len().to_string()));
    }
    found
}

/// "a, b, c…": a few names say enough.
fn some_names(names: &[&str]) -> String {
    const SHOWN: usize = 5;
    let more = if names.len() > SHOWN { "…" } else { "" };
    names[..names.len().min(SHOWN)].join(", ") + more
}

/// Checked files, so a check only reads the ones that changed since.
const VERIFIED: &str = "verified.json";

/// Size and modification time (ns) of a file that passed `vpk::verify`.
pub type Stamp = (u64, u128);

pub fn stamp(path: &Path) -> Option<Stamp> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((meta.len(), modified.as_nanos()))
}

/// shortcut: a file corrupted without its size or date changing passes;
/// the checksums are read again whenever either changes.
fn verified(path: &Path, cache: &mut HashMap<PathBuf, Stamp>) -> bool {
    let Some(now) = stamp(path) else {
        cache.remove(path);
        return false;
    };
    if cache.get(path) == Some(&now) {
        return true;
    }
    let ok = vpk::verify(path).unwrap_or(false);
    if ok {
        cache.insert(path.to_path_buf(), now);
    } else {
        cache.remove(path);
    }
    ok
}

/// The game reads `models/...`, `sounds/...`; a file at the VPK root or
/// packed under `citadel/` or `game/` is never loaded.
fn loadable(file: &str) -> bool {
    file.contains('/') && !file.starts_with("citadel/") && !file.starts_with("game/")
}

/// Enabled mods made only of model textures that neither the game nor any
/// other enabled mod has: recolors of a mod that is not installed.
fn needs_base(game: &GamePaths, lib: &Library) -> Vec<String> {
    let enabled: Vec<_> = lib.mods.iter().filter(|m| m.enabled).collect();
    let recolors: Vec<_> = enabled
        .iter()
        .filter(|m| {
            let files: Vec<_> = m
                .vpks
                .iter()
                .flat_map(|v| &v.files)
                .filter(|f| loadable(f))
                .collect();
            !model_textures(m).is_empty() && files.iter().all(|f| f.ends_with(".vtex_c"))
        })
        .collect();
    if recolors.is_empty() {
        return Vec::new();
    }
    // Only the models folders: the game's pak holds 158k files.
    let Ok((entries, _)) = vpk::read_dir_where(&game.pak01(), |dir| dir.starts_with("models/"))
    else {
        return Vec::new();
    };
    let game_files: std::collections::HashSet<String> =
        entries.into_iter().map(|e| e.path).collect();
    recolors
        .into_iter()
        .filter(|m| {
            !model_textures(m).iter().any(|t| {
                game_files.contains(*t)
                    || enabled
                        .iter()
                        .any(|o| o.id != m.id && o.vpks.iter().any(|v| v.files.contains(t)))
            })
        })
        .map(|m| m.name.clone())
        .collect()
}

fn model_textures(m: &crate::library::InstalledMod) -> Vec<&String> {
    m.vpks
        .iter()
        .flat_map(|v| &v.files)
        .filter(|f| f.starts_with("models/") && f.ends_with(".vtex_c"))
        .collect()
}

/// "Mod (pakNN)" for each enabled mod whose files are also in a pak we did
/// not place, in a lower slot: the game loads that pak's copy instead.
fn hidden(game: &GamePaths, lib: &Library) -> Vec<String> {
    let placed = lib.placed();
    let mut out = Vec::new();
    for nn in (1..*placed.keys().max().unwrap_or(&0)).filter(|nn| !placed.contains_key(nn)) {
        let Ok(foreign) = vpk::list_paths(&game.addons().join(format!("pak{nn:02}_dir.vpk")))
        else {
            continue;
        };
        for m in lib.mods.iter().filter(|m| m.enabled) {
            let ours_after = placed
                .iter()
                .any(|(slot, from)| *slot > nn && m.vpks.iter().any(|v| &v.stored == from));
            let overlap = m
                .vpks
                .iter()
                .flat_map(|v| &v.files)
                .any(|f| f.contains('/') && foreign.contains(f));
            let entry = format!("{} (pak{nn:02})", m.name);
            if ours_after && overlap && !out.contains(&entry) {
                out.push(entry);
            }
        }
    }
    out
}

/// Enabled GameBanana mods whose files predate the last game update.
fn outdated<'a>(game: &GamePaths, lib: &'a Library) -> Vec<&'a InstalledMod> {
    let Some(updated) = std::fs::metadata(game.pak01())
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
    else {
        return Vec::new();
    };
    lib.mods
        .iter()
        .filter(|m| m.enabled)
        .filter(|m| {
            matches!(m.source, Source::GameBanana { version, .. }
                if version > 0 && (version as u64) < updated.as_secs())
        })
        .collect()
}

/// The enabled mods, the likeliest to break the game first: older than the
/// last game update, replacing files it changed, changing the interface,
/// sharing files with another one.
/// Then by load order.
pub fn suspects(game: &GamePaths, lib: &Library) -> Vec<String> {
    let old: Vec<&str> = outdated(game, lib).iter().map(|m| m.id.as_str()).collect();
    let shared = lib.conflicts();
    let originals = originals::last(lib);
    let signs = |m: &InstalledMod| {
        usize::from(old.contains(&m.id.as_str()))
            + usize::from(originals.touched(&m.id))
            + usize::from(matches!(m.kind, Kind::Ui | Kind::Qol))
            + usize::from(
                shared
                    .iter()
                    .any(|c| c.winner == m.id || c.losers.contains(&m.id)),
            )
    };
    let mut enabled: Vec<&InstalledMod> = lib.mods.iter().filter(|m| m.enabled).collect();
    enabled.sort_by_cached_key(|m| (std::cmp::Reverse(signs(m)), m.order));
    enabled.into_iter().map(|m| m.id.clone()).collect()
}

/// Fix everything blocking: switch off damaged mods, rebuild the addons
/// folder and gameinfo.gi, rewrite the FPS settings.
pub fn repair(
    game: &GamePaths,
    lib: &mut Library,
    state: &CfgState,
    found: &[Problem],
) -> io::Result<()> {
    crate::game::ensure_closed()?;
    let mut disabled = false;
    for p in found.iter().filter(|p| p.code == Code::Damaged) {
        lib.disable(&p.id);
        disabled = true;
    }
    if disabled {
        lib.save()?;
    }
    lib.sync_checked(game)?;
    if *state != CfgState::default() {
        cfg::write_checked(game, state)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GI: &str = "\"GameInfo\"\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\tcitadel\n\t\t}\n\t}\n\tConVars\n\t{\n\t}\n}\n";

    #[test]
    fn untested_game_never_blocks() {
        assert!(!Code::GameUntested.blocking());
        assert_eq!(Code::GameUntested.id(), "game-untested");
    }

    #[test]
    fn levels_follow_what_the_player_must_do() {
        assert_eq!(Code::Damaged.level(), 0);
        assert_eq!(Code::Conflict.level(), 1);
        assert_eq!(Code::GameUntested.level(), 1);
        assert_eq!(Code::Outdated.level(), 2);
        assert_eq!(Code::SteamUpdating.level(), 2);
    }

    #[test]
    fn finds_then_repairs_without_deleting() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.addons()).unwrap();
        std::fs::write(game.gameinfo(), GI).unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        let mut add = |name: &str| {
            let file = tmp.path().join(format!("{name}.vpk"));
            let content = format!("content of {name}");
            let bytes = vpk::build(&[(&format!("sounds/{name}.vsnd_c"), content.as_bytes())]);
            std::fs::write(&file, bytes).unwrap();
            let id = lib
                .add(name, Kind::Audio, None, Source::Local, vec![file])
                .unwrap();
            lib.set_enabled(&id, true, &game).unwrap();
        };
        add("good");
        add("broken");
        let state = CfgState {
            preset: Some("balanced".into()),
            custom: vec![],
            community: None,
        };
        cfg::write(&game, &state).unwrap();
        assert_eq!(check(&game, &lib, &state), vec![]);

        // A game update rewrites gameinfo.gi, a mod file gets corrupted.
        std::fs::write(game.gameinfo(), GI).unwrap();
        let stored = lib.mods[1].vpks[0].stored.clone();
        let mut bytes = std::fs::read(&stored).unwrap();
        *bytes.last_mut().unwrap() ^= 0xFF;
        std::fs::write(&stored, bytes).unwrap();

        let found = check(&game, &lib, &state);
        let codes: Vec<Code> = found.iter().map(|p| p.code).collect();
        assert_eq!(codes, [Code::Damaged, Code::NotMounted, Code::FpsMissing]);

        repair(&game, &mut lib, &state, &found).unwrap();
        assert_eq!(check(&game, &lib, &state), vec![]);
        assert!(!lib.mods[1].enabled);
        assert!(stored.exists(), "repair never deletes the mod");

        std::fs::remove_file(game.addons().join("pak01_dir.vpk")).unwrap();
        assert_eq!(check(&game, &lib, &state)[0].code, Code::OutOfSync);
    }

    #[test]
    fn suspects_come_the_likeliest_first() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.addons()).unwrap();
        // The game was updated just now: a mod dated 1970 is older.
        std::fs::write(game.pak01(), b"pak").unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        let mut add = |name: &str, kind, path: &str, source| {
            let file = tmp.path().join(format!("{name}.vpk"));
            std::fs::write(&file, vpk::build(&[(path, name.as_bytes())])).unwrap();
            lib.add(name, kind, None, source, vec![file]).unwrap()
        };
        let old = Source::GameBanana {
            mod_id: 1,
            file_ids: vec![1],
            version: 1,
        };
        let ids = [
            add("plain", Kind::Audio, "sounds/a.vsnd_c", Source::Local),
            add("off", Kind::Ui, "panorama/off.vxml_c", Source::Local),
            add("twin", Kind::Audio, "sounds/b.vsnd_c", Source::Local),
            add("hud", Kind::Ui, "panorama/a.vxml_c", Source::Local),
            add("old twin", Kind::Audio, "sounds/b.vsnd_c", old),
        ];
        for id in ids.iter().filter(|id| **id != ids[1]) {
            lib.set_enabled(id, true, &game).unwrap();
        }
        let names: Vec<&str> = suspects(&game, &lib)
            .iter()
            .map(|id| lib.mods.iter().find(|m| m.id == *id).unwrap().name.as_str())
            .collect();
        assert_eq!(names, ["old twin", "twin", "hud", "plain"]);
    }

    #[test]
    fn finds_hidden_and_unloadable_mods() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.addons()).unwrap();
        std::fs::write(game.gameinfo(), GI).unwrap();
        // Another program's pak sits in slot 1 before we sync.
        let foreign = vpk::build(&[("sounds/a.vsnd_c", b"theirs")]);
        std::fs::write(game.addons().join("pak01_dir.vpk"), foreign).unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        let mut add = |name: &str, path: &str| {
            let file = tmp.path().join(format!("{name}.vpk"));
            std::fs::write(&file, vpk::build(&[(path, b"ours")])).unwrap();
            let id = lib
                .add(name, Kind::Audio, None, Source::Local, vec![file])
                .unwrap();
            lib.set_enabled(&id, true, &game).unwrap();
        };
        add("shadowed", "sounds/a.vsnd_c");
        add("misfolded", "citadel/sounds/b.vsnd_c");

        let found = check(&game, &lib, &CfgState::default());
        assert_eq!(
            found,
            vec![
                problem(Code::Hidden, "shadowed (pak01)"),
                problem(Code::Unloadable, "misfolded"),
            ]
        );
        assert!(found.iter().all(|p| !p.code.blocking()));
    }

    #[test]
    fn finds_recolors_without_their_base_mod() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.addons()).unwrap();
        std::fs::write(game.gameinfo(), GI).unwrap();
        let game_pak = vpk::build(&[("models/heroes/mina/skin_png_1.vtex_c", b"game")]);
        std::fs::write(game.pak01(), game_pak).unwrap();
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        let mut add = |name: &str, files: &[(&str, &[u8])]| {
            let file = tmp.path().join(format!("{name}.vpk"));
            std::fs::write(&file, vpk::build(files)).unwrap();
            let id = lib
                .add(name, Kind::Skin, None, Source::Local, vec![file])
                .unwrap();
            lib.set_enabled(&id, true, &game).unwrap();
            id
        };
        // Retextures the game's own model: fine.
        add(
            "portrait",
            &[("models/heroes/mina/skin_png_1.vtex_c", b"new")],
        );
        let recolor = add(
            "recolor",
            &[("models/heroes/mina/slavic_png_2.vtex_c", b"pink")],
        );
        let codes = |lib: &Library| -> Vec<Problem> {
            check(&game, lib, &CfgState::default())
                .into_iter()
                .filter(|p| p.code == Code::NeedsBase)
                .collect()
        };
        assert_eq!(codes(&lib), vec![problem(Code::NeedsBase, "recolor")]);

        let base = tmp.path().join("base.vpk");
        let files: [(&str, &[u8]); 2] = [
            ("models/heroes/mina/slavic.vmat_c", b"mat"),
            ("models/heroes/mina/slavic_png_2.vtex_c", b"orig"),
        ];
        std::fs::write(&base, vpk::build(&files)).unwrap();
        let id = lib
            .add("base", Kind::Other, None, Source::Local, vec![base])
            .unwrap();
        lib.set_enabled(&id, true, &game).unwrap();
        assert_eq!(codes(&lib), vec![]);
        assert!(lib.mods.iter().any(|m| m.id == recolor));
    }

    /// Read only: what the checks say about this machine's real setup.
    #[test]
    #[ignore = "needs a Deadlock install and a library"]
    fn real() {
        let data = crate::config::data_dir();
        let game = crate::game::discover().expect("Deadlock install not found");
        let lib = Library::load(&data).unwrap();
        let state = crate::config::Settings::load(&data)
            .unwrap()
            .unwrap_or_default()
            .cfg;
        let start = std::time::Instant::now();
        for p in check(&game, &lib, &state) {
            println!("{:?} {}", p.code, p.subject);
        }
        println!("checked {} mods in {:?}", lib.mods.len(), start.elapsed());
    }
}
