//! Portable `.cursed` share files: GameBanana mods + cfg, no local files.

use std::io;

use serde::{Deserialize, Serialize};

use crate::cfg::CfgState;
use crate::classify::Kind;
use crate::library::{Library, Source};

pub const FORMAT: &str = "cursed-apple-mod";
pub const VERSION: u32 = 1;
/// Largest share file read: a setup is a few kilobytes.
pub const MAX_BYTES: u64 = 1_000_000;
/// Most mods one share file may list.
pub const MAX_MODS: usize = 200;
/// Most files one listed mod may name.
pub const MAX_FILES_PER_MOD: usize = 32;
/// Most custom cfg lines one share file may carry.
pub const MAX_CUSTOM_LINES: usize = 200;

/// Why a share file was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    TooBig,
    TooManyMods,
    TooManyFiles,
    Newer,
    Invalid(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooBig => write!(f, "this .cursed file is larger than 1 MB"),
            Self::TooManyMods => write!(f, "this .cursed file lists more than {MAX_MODS} mods"),
            Self::TooManyFiles => write!(
                f,
                "this .cursed file lists a mod with more than {MAX_FILES_PER_MOD} files"
            ),
            Self::Newer => write!(f, "this .cursed file needs a newer Cursed Apple's Mods"),
            Self::Invalid(e) => write!(f, "{e}"),
        }
    }
}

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

/// Pretty JSON with the GameBanana mods that are on and the cfg state. Local mods
/// cannot travel (their files live in the sender's store).
/// Returns the text, the number of mods in it and the number of local mods left out.
pub fn export(lib: &Library, cfg: &CfgState) -> (String, usize, usize) {
    let mut mods = Vec::new();
    let mut skipped = 0;
    for installed in lib.mods.iter().filter(|m| m.enabled) {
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
    let sent = mods.len();
    let share = ShareFile {
        format: FORMAT.to_string(),
        version: VERSION,
        mods,
        cfg: cfg.clone(),
    };
    // Serializing a struct of plain data cannot fail.
    let text = serde_json::to_string_pretty(&share).expect("share file is serializable");
    (text, sent, skipped)
}

pub fn parse(text: &str) -> Result<ShareFile, ParseError> {
    if text.len() as u64 > MAX_BYTES {
        return Err(ParseError::TooBig);
    }
    let share: ShareFile = serde_json::from_str(text)
        .map_err(|e| ParseError::Invalid(format!("invalid .cursed file: {e}")))?;
    if share.format != FORMAT {
        return Err(ParseError::Invalid(format!(
            "not a Cursed Apple's Mods share file (format: {:?})",
            share.format
        )));
    }
    if share.version > VERSION {
        return Err(ParseError::Newer);
    }
    if share.mods.len() > MAX_MODS {
        return Err(ParseError::TooManyMods);
    }
    if share
        .mods
        .iter()
        .any(|m| m.file_ids.len() > MAX_FILES_PER_MOD)
    {
        return Err(ParseError::TooManyFiles);
    }
    if share.cfg.custom.len() > MAX_CUSTOM_LINES {
        return Err(ParseError::Invalid(format!(
            "this .cursed file has more than {MAX_CUSTOM_LINES} custom lines"
        )));
    }
    Ok(share)
}

/// True when the file's cfg changes the FPS settings: a tier, a community
/// config or at least one valid custom line. An empty or refused cfg is left
/// alone on import.
pub fn has_fps(cfg: &CfgState) -> bool {
    !crate::cfg::entries(cfg).is_empty()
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

/// Write a share file (no `.cursed` appended if already present). Returns the
/// number of mods in it and the number of local mods left out.
pub fn write(path: &std::path::Path, lib: &Library, cfg: &CfgState) -> io::Result<(usize, usize)> {
    let (text, sent, skipped) = export(lib, cfg);
    crate::config::write_replace(path, text.as_bytes())?;
    Ok((sent, skipped))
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

        let (text, sent, skipped) = export(&ctx.lib, &cfg);
        assert_eq!((sent, skipped), (1, 0));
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
        for m in &mut ctx.lib.mods {
            m.enabled = true;
        }
        // Off: not part of what the player plays with.
        ctx.gb(2, &[]);

        let (text, sent, skipped) = export(&ctx.lib, &CfgState::default());
        assert_eq!((sent, skipped), (1, 1));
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
        assert_eq!(err, ParseError::Newer);

        let wrong = r#"{"format":"other","version":1,"mods":[],"cfg":{}}"#;
        assert!(
            parse(wrong)
                .unwrap_err()
                .to_string()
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
    fn rejects_files_over_one_megabyte_or_two_hundred_mods() {
        let small = format!(
            r#"{{"format":"{FORMAT}","version":{VERSION},"mods":[],"cfg":{{"preset":null,"custom":[],"community":null}}}}"#
        );
        let big = format!("{}{small}", " ".repeat(MAX_BYTES as usize + 1));
        let err = parse(&big).unwrap_err();
        assert_eq!(err, ParseError::TooBig);

        let mods: Vec<SharedMod> = (0..=MAX_MODS as u64)
            .map(|i| SharedMod {
                gb_mod_id: i + 1,
                file_ids: vec![i + 1],
                name: format!("Mod {i}"),
                kind: Kind::Skin,
                hero: None,
                enabled: true,
                order: i as u32,
            })
            .collect();
        let share = ShareFile {
            format: FORMAT.into(),
            version: VERSION,
            mods,
            cfg: CfgState::default(),
        };
        let text = serde_json::to_string(&share).unwrap();
        assert!(text.len() < MAX_BYTES as usize);
        let err = parse(&text).unwrap_err();
        assert_eq!(err, ParseError::TooManyMods);

        let mut many_files = share.mods[..1].to_vec();
        many_files[0].file_ids = (0..=MAX_FILES_PER_MOD as u64).collect();
        let text = serde_json::to_string(&ShareFile {
            mods: many_files,
            ..share.clone()
        })
        .unwrap();
        assert_eq!(parse(&text).unwrap_err(), ParseError::TooManyFiles);

        let mut many_lines = share.clone();
        many_lines.mods.clear();
        many_lines.cfg.custom = vec!["a 1".into(); MAX_CUSTOM_LINES + 1];
        let text = serde_json::to_string(&many_lines).unwrap();
        assert!(matches!(parse(&text), Err(ParseError::Invalid(_))));

        let ok = ShareFile {
            mods: share.mods[..MAX_MODS].to_vec(),
            ..share
        };
        assert_eq!(
            parse(&serde_json::to_string(&ok).unwrap())
                .unwrap()
                .mods
                .len(),
            MAX_MODS
        );
    }

    #[test]
    fn has_fps_tells_whether_a_file_changes_fps_settings() {
        assert!(!has_fps(&CfgState::default()));
        assert!(!has_fps(&CfgState {
            custom: vec!["// note".into(), "sv_cheats 1".into()],
            ..Default::default()
        }));
        assert!(has_fps(&CfgState {
            preset: Some("lean".into()),
            ..Default::default()
        }));
        assert!(has_fps(&CfgState {
            custom: vec!["fps_max 144".into()],
            ..Default::default()
        }));
    }

    #[test]
    fn write_is_atomic_and_keeps_the_old_file_on_failure() {
        let mut ctx = setup();
        ctx.gb(9, &[4]);
        let dir = ctx.tmp.path().join("taken");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("keep"), b"stay").unwrap();
        assert!(write(&dir, &ctx.lib, &CfgState::default()).is_err());
        assert_eq!(fs::read(dir.join("keep")).unwrap(), b"stay");
        assert!(!ctx.tmp.path().join("taken.tmp").exists());
    }

    #[test]
    fn write_appends_nothing() {
        let mut ctx = setup();
        ctx.gb(7, &[3]);
        ctx.lib.mods[0].enabled = true;
        let path = ctx.tmp.path().join("share.cursed");
        let counts = write(&path, &ctx.lib, &CfgState::default()).unwrap();
        assert_eq!(counts, (1, 0));
        let parsed = parse(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(parsed.mods[0].gb_mod_id, 7);
        assert!(path.extension().unwrap() == "cursed");
    }
}
