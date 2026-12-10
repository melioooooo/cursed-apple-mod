//! Portable `.cursed` share files: GameBanana mods + cfg, no local files.

use std::io;

use serde::{Deserialize, Serialize};

use crate::cfg::CfgState;
use crate::classify::Kind;
use crate::library::{Library, Source};

pub const FORMAT: &str = "cursed-apple-mod";
pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ShareFile {
    pub format: String,
    pub version: u32,
    pub mods: Vec<SharedMod>,
    pub cfg: CfgState,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SharedMod {
    pub gb_mod_id: u64,
    pub file_ids: Vec<u64>,
    pub name: String,
    pub kind: Kind,
    pub hero: Option<String>,
    pub enabled: bool,
    pub order: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ImportPlan {
    pub download: Vec<SharedMod>,
    pub already: Vec<(String, SharedMod)>,
}

/// Pretty JSON with every GameBanana mod and the cfg state. Local mods
/// cannot travel (their files live in the sender's store) and are counted.
pub fn export(lib: &Library, cfg: &CfgState) -> (String, usize) {
    let mut mods = Vec::new();
    let mut skipped = 0;
    for installed in &lib.mods {
        match &installed.source {
            Source::GameBanana {
                mod_id, file_ids, ..
            } => mods.push(SharedMod {
                gb_mod_id: *mod_id,
                file_ids: file_ids.clone(),
                name: installed.name.clone(),
                kind: installed.kind,
                hero: installed.hero.clone(),
                enabled: installed.enabled,
                order: installed.order,
            }),
            Source::Local => skipped += 1,
        }
    }
    let share = ShareFile {
        format: FORMAT.to_string(),
        version: VERSION,
        mods,
        cfg: cfg.clone(),
    };
    // Serializing a struct of plain data cannot fail.
    let text = serde_json::to_string_pretty(&share).expect("share file is serializable");
    (text, skipped)
}

pub fn parse(text: &str) -> Result<ShareFile, String> {
    let share: ShareFile =
        serde_json::from_str(text).map_err(|e| format!("invalid .cursed file: {e}"))?;
    if share.format != FORMAT {
        return Err(format!(
            "not a Cursed Apple's Mods share file (format: {:?})",
            share.format
        ));
    }
    if share.version > VERSION {
        return Err(format!(
            "this .cursed file needs a newer Cursed Apple's Mods (file version {}, supported {VERSION})",
            share.version
        ));
    }
    Ok(share)
}

/// Split shared mods into those already installed (matched on GameBanana
/// mod id) and those that must be downloaded.
pub fn plan(share: &ShareFile, lib: &Library) -> ImportPlan {
    let mut download = Vec::new();
    let mut already = Vec::new();
    for shared in &share.mods {
        let installed = lib.mods.iter().find(|m| match &m.source {
            Source::GameBanana { mod_id, .. } => *mod_id == shared.gb_mod_id,
            Source::Local => false,
        });
        match installed {
            Some(m) => already.push((m.id.clone(), shared.clone())),
            None => download.push(shared.clone()),
        }
    }
    ImportPlan { download, already }
}

/// Write a share file (no `.cursed` appended if already present).
pub fn write(path: &std::path::Path, lib: &Library, cfg: &CfgState) -> io::Result<usize> {
    let (text, skipped) = export(lib, cfg);
    std::fs::write(path, text)?;
    Ok(skipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    struct Ctx {
        tmp: tempfile::TempDir,
        lib: Library,
    }

    fn setup() -> Ctx {
        let tmp = tempfile::tempdir().unwrap();
        let lib = Library::load(&tmp.path().join("data")).unwrap();
        Ctx { tmp, lib }
    }

    impl Ctx {
        fn vpk(&self, name: &str, file: &str, bytes: &[u8]) -> PathBuf {
            let dir = self
                .tmp
                .path()
                .join("incoming")
                .join(name.replace(".vpk", ""));
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join(name);
            let owner: &[(&str, &[u8])] = &[(file, bytes)];
            fs::write(&path, crate::vpk::synthetic(owner)).unwrap();
            path
        }

        fn gb(&mut self, mod_id: u64, file_ids: &[u64]) -> String {
            let path = self.vpk(
                &format!("{mod_id}.vpk"),
                &format!("materials/{mod_id}.vmat_c"),
                b"x",
            );
            self.lib
                .add(
                    &format!("Mod {mod_id}"),
                    Kind::Skin,
                    Some("haze"),
                    Source::GameBanana {
                        mod_id,
                        file_ids: file_ids.to_vec(),
                        version: 4,
                    },
                    vec![path],
                )
                .unwrap()
        }

        fn local(&mut self) -> String {
            let path = self.vpk("local.vpk", "sounds/x.vsnd_c", b"y");
            self.lib
                .add("Local pack", Kind::Audio, None, Source::Local, vec![path])
                .unwrap()
        }
    }

    fn cfg_state() -> CfgState {
        CfgState {
            preset: Some("perf-max".into()),
            custom: vec!["fps_max 144".into()],
            community: None,
        }
    }

    #[test]
    fn roundtrip() {
        let mut ctx = setup();
        let id = ctx.gb(691764, &[1746166]);
        ctx.lib.mods[0].enabled = true;
        let cfg = cfg_state();

        let (text, skipped) = export(&ctx.lib, &cfg);
        assert_eq!(skipped, 0);
        let parsed = parse(&text).unwrap();

        assert_eq!(parsed.format, FORMAT);
        assert_eq!(parsed.version, VERSION);
        assert_eq!(parsed.mods.len(), 1);
        assert_eq!(parsed.mods[0].gb_mod_id, 691764);
        assert_eq!(parsed.mods[0].file_ids, vec![1746166]);
        assert!(parsed.mods[0].enabled);
        assert_eq!(parsed.mods[0].order, ctx.lib.mods[0].order);
        assert_eq!(parsed.cfg, cfg);
        // The library id is not part of the share format; it is rebuilt on import.
        assert!(!text.contains(&id));
    }

    #[test]
    fn local_mods_counted_not_exported() {
        let mut ctx = setup();
        ctx.gb(1, &[]);
        ctx.local();

        let (text, skipped) = export(&ctx.lib, &CfgState::default());
        assert_eq!(skipped, 1);
        let parsed = parse(&text).unwrap();
        assert_eq!(parsed.mods.len(), 1);
        assert!(!text.contains("local-1"));
        assert!(!text.contains("Local pack"));
    }

    #[test]
    fn rejects_future_version() {
        let text = format!(
            r#"{{"format":"{FORMAT}","version":2,"mods":[],"cfg":{{"preset":null,"custom":[]}}}}"#
        );
        let err = parse(&text).unwrap_err();
        assert!(err.contains("newer"), "{err}");

        let wrong = r#"{"format":"other","version":1,"mods":[],"cfg":{}}"#;
        assert!(
            parse(wrong)
                .unwrap_err()
                .contains("not a Cursed Apple's Mods")
        );

        assert!(parse("{").is_err());
    }

    #[test]
    fn plan_splits_known_and_missing() {
        let mut ctx = setup();
        ctx.gb(42, &[1]);

        let share = ShareFile {
            format: FORMAT.into(),
            version: VERSION,
            mods: vec![
                SharedMod {
                    gb_mod_id: 42,
                    file_ids: vec![1],
                    name: "Mod 42".into(),
                    kind: Kind::Skin,
                    hero: Some("haze".into()),
                    enabled: true,
                    order: 1,
                },
                SharedMod {
                    gb_mod_id: 43,
                    file_ids: vec![2],
                    name: "Mod 43".into(),
                    kind: Kind::Qol,
                    hero: None,
                    enabled: true,
                    order: 2,
                },
            ],
            cfg: CfgState::default(),
        };

        let plan = plan(&share, &ctx.lib);
        assert_eq!(plan.already.len(), 1);
        assert_eq!(plan.already[0].0, "gb-42");
        assert_eq!(plan.already[0].1.gb_mod_id, 42);
        assert_eq!(plan.download.len(), 1);
        assert_eq!(plan.download[0].gb_mod_id, 43);
    }

    #[test]
    fn write_appends_nothing() {
        let mut ctx = setup();
        ctx.gb(7, &[3]);
        let path = ctx.tmp.path().join("share.cursed");
        let skipped = write(&path, &ctx.lib, &CfgState::default()).unwrap();
        assert_eq!(skipped, 0);
        let parsed = parse(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(parsed.mods[0].gb_mod_id, 7);
        assert!(path.extension().unwrap() == "cursed");
    }
}
