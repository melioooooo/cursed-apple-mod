//! Pre-launch checks and their repairs. Nothing here deletes a user's file:
//! a broken mod is only switched off.

use std::io;
use std::time::UNIX_EPOCH;

use crate::cfg::{self, CfgState};
use crate::game::GamePaths;
use crate::library::{Library, Source};
use crate::{gameinfo, vpk};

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
}

impl Code {
    pub fn blocking(self) -> bool {
        !matches!(self, Code::DmmActive | Code::Conflict | Code::Outdated)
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub code: Code,
    /// Mod name(s) concerned, empty when it is about the game folder.
    pub subject: String,
    /// Library id, for `Damaged`.
    pub id: String,
}

fn problem(code: Code, subject: impl Into<String>) -> Problem {
    Problem {
        code,
        subject: subject.into(),
        id: String::new(),
    }
}

/// Reads every enabled mod: run it off the UI thread.
pub fn check(game: &GamePaths, lib: &Library, state: &CfgState) -> Vec<Problem> {
    let mut found = Vec::new();
    for m in lib.mods.iter().filter(|m| m.enabled) {
        if !m
            .vpks
            .iter()
            .all(|v| vpk::verify(&v.stored).unwrap_or(false))
        {
            found.push(Problem {
                id: m.id.clone(),
                ..problem(Code::Damaged, &m.name)
            });
        }
    }
    if !lib.synced(game) {
        found.push(problem(Code::OutOfSync, ""));
    }
    if let Ok(text) = std::fs::read_to_string(game.gameinfo()) {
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
    let mut pairs: Vec<String> = Vec::new();
    for conflict in lib.conflicts() {
        for loser in &conflict.losers {
            let pair = format!("{} / {}", name(&conflict.winner), name(loser));
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    found.extend(pairs.into_iter().map(|p| problem(Code::Conflict, p)));
    let old = outdated(game, lib);
    if !old.is_empty() {
        found.push(problem(Code::Outdated, old.join(", ")));
    }
    found
}

/// Enabled GameBanana mods whose files predate the last game update.
fn outdated(game: &GamePaths, lib: &Library) -> Vec<String> {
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
        .map(|m| m.name.clone())
        .collect()
}

/// Fix everything blocking: switch off damaged mods, rebuild the addons
/// folder and gameinfo.gi, rewrite the FPS settings.
pub fn repair(
    game: &GamePaths,
    lib: &mut Library,
    state: &CfgState,
    found: &[Problem],
) -> io::Result<()> {
    for p in found.iter().filter(|p| p.code == Code::Damaged) {
        lib.disable(&p.id);
    }
    lib.sync(game)?;
    if *state != CfgState::default() {
        cfg::write(game, state)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::Kind;

    const GI: &str = "\"GameInfo\"\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\tcitadel\n\t\t}\n\t}\n\tConVars\n\t{\n\t}\n}\n";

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
            let bytes = vpk::synthetic(&[(&format!("sounds/{name}.vsnd_c"), content.as_bytes())]);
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
