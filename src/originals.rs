//! Which mods a Deadlock update touches. A mod replaces files of the game:
//! their checksums are kept the first time a version of the mod is seen, then
//! compared each time the game's pak changes.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::game::GamePaths;
use crate::health::{Stamp, stamp};
use crate::library::{InstalledMod, Library};
use crate::vpk;

const FILE: &str = "originals.json";

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Originals {
    /// The game's pak when it was last read.
    pak: Stamp,
    /// By library id.
    mods: BTreeMap<String, Known>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Known {
    /// The mod's source and version: an updated mod starts over.
    version: String,
    /// The pak the first checksums come from.
    from: Stamp,
    /// The game's own files this mod replaces.
    files: BTreeMap<String, u32>,
    /// Those that are no longer the same: their new checksum, `None` when
    /// the game no longer has the file.
    changed: BTreeMap<String, Option<u32>>,
}

impl Originals {
    fn load(data: &Path) -> Self {
        std::fs::read(data.join(FILE))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, data: &Path) {
        let saved = serde_json::to_vec(self)
            .map_err(std::io::Error::other)
            .and_then(|b| crate::config::write_replace(&data.join(FILE), &b));
        if let Err(e) = saved {
            crate::log::line(&format!("{FILE}: {e}"));
        }
    }

    /// The last game update changed files this mod replaces.
    pub fn touched(&self, id: &str) -> bool {
        self.mods.get(id).is_some_and(|k| !k.changed.is_empty())
    }

    /// Seen before the last game update: `touched` says all there is to say.
    pub fn knows(&self, id: &str) -> bool {
        self.mods.get(id).is_some_and(|k| k.from != self.pak)
    }
}

fn version(m: &InstalledMod) -> String {
    format!("{:?}", m.source)
}

/// What is known, brought up to date. Reads the game's list of files only
/// when the game or a mod changed.
pub fn refresh(game: &GamePaths, lib: &Library) -> Originals {
    let old = Originals::load(lib.data());
    // Steam is in the middle of an update: wait for its last file.
    if crate::game::steam_state(game).is_some_and(|s| !s.ready) {
        return old;
    }
    let Some(pak) = stamp(&game.pak01()) else {
        return old;
    };
    let same = old.pak == pak
        && old.mods.len() == lib.mods.len()
        && lib
            .mods
            .iter()
            .all(|m| old.mods.get(&m.id).is_some_and(|k| k.version == version(m)));
    if same {
        return old;
    }
    let files =
        |m: &InstalledMod| -> Vec<String> { m.vpks.iter().flat_map(|v| v.files.clone()).collect() };
    let wanted: HashSet<String> = lib.mods.iter().flat_map(files).collect();
    let folders: HashSet<&str> = wanted
        .iter()
        .filter_map(|f| Some(f.rsplit_once('/')?.0))
        .collect();
    let Ok((entries, _)) = vpk::read_dir_where(&game.pak01(), |dir| folders.contains(dir)) else {
        return old;
    };
    let now: HashMap<String, u32> = entries
        .into_iter()
        .filter(|e| wanted.contains(&e.path))
        .map(|e| (e.path, e.crc))
        .collect();
    let mods = lib.mods.iter().map(|m| {
        let known = match old.mods.get(&m.id).filter(|k| k.version == version(m)) {
            Some(k) => Known {
                changed: k
                    .files
                    .iter()
                    .map(|(f, crc)| (f, crc, now.get(f).copied()))
                    .filter(|(_, crc, new)| *new != Some(**crc))
                    .map(|(f, _, new)| (f.clone(), new))
                    .collect(),
                ..k.clone()
            },
            None => Known {
                version: version(m),
                from: pak,
                files: files(m)
                    .into_iter()
                    .filter_map(|f| now.get(&f).map(|crc| (f, *crc)))
                    .collect(),
                changed: BTreeMap::new(),
            },
        };
        (m.id.clone(), known)
    });
    let new = Originals {
        pak,
        mods: mods.collect(),
    };
    new.save(lib.data());
    new
}

/// What the last check found, without reading the game.
pub fn last(lib: &Library) -> Originals {
    Originals::load(lib.data())
}

/// The player saw these mods work: the game's new files are the ones to
/// compare with from now on.
pub fn accept(lib: &Library) {
    let mut all = Originals::load(lib.data());
    for known in all.mods.values_mut() {
        for (file, crc) in std::mem::take(&mut known.changed) {
            match crc {
                Some(crc) => known.files.insert(file, crc),
                None => known.files.remove(&file),
            };
        }
    }
    all.save(lib.data());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::Kind;
    use crate::library::Source;

    #[test]
    fn only_the_mods_an_update_touches_are_named() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.citadel()).unwrap();
        // The length changes too: the pak's stamp cannot be the same.
        let update = |files: &[(&str, &[u8])]| {
            std::fs::write(game.pak01(), vpk::build(files)).unwrap();
        };
        update(&[("sounds/a.vsnd_c", b"1"), ("sounds/b.vsnd_c", b"1")]);
        let mut lib = Library::load(&tmp.path().join("data")).unwrap();
        let mut add = |name: &str| {
            let file = tmp.path().join(format!("{name}.vpk"));
            let (own, extra) = (
                format!("sounds/{name}.vsnd_c"),
                format!("sounds/{name}2.vsnd_c"),
            );
            std::fs::write(&file, vpk::build(&[(&own, b"m"), (&extra, b"m")])).unwrap();
            lib.add(name, Kind::Audio, None, Source::Local, vec![file])
                .unwrap()
        };
        let (a, b) = (add("a"), add("b"));
        let first = refresh(&game, &lib);
        assert!(!first.touched(&a) && !first.knows(&a));
        assert_eq!(first, refresh(&game, &lib));

        // Valve changes one file, and adds one nobody replaces.
        update(&[
            ("sounds/a.vsnd_c", b"22"),
            ("sounds/b.vsnd_c", b"1"),
            ("sounds/c.vsnd_c", b"1"),
        ]);
        let after = refresh(&game, &lib);
        assert!(after.touched(&a) && !after.touched(&b));
        assert!(after.knows(&a) && after.knows(&b));
        assert_eq!(last(&lib), after);

        // "They work": quiet until that file changes again, or goes away.
        accept(&lib);
        let settled = refresh(&game, &lib);
        assert!(!settled.touched(&a) && settled.knows(&a));
        update(&[("sounds/b.vsnd_c", b"1")]);
        assert!(refresh(&game, &lib).touched(&a));
        accept(&lib);
        assert!(!refresh(&game, &lib).touched(&a));

        // A mod installed after an update is not known to be older than it.
        let game_files = lib.data().to_path_buf();
        lib.remove(&a, &game).unwrap();
        assert!(!refresh(&game, &lib).knows(&a));
        assert!(game_files.join(FILE).is_file());
    }
}
