//! Deadlock install detection: Steam roots, libraries, path validation.

use std::path::{Path, PathBuf};

/// Paths of a Deadlock install (`…/steamapps/common/Deadlock`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePaths {
    pub root: PathBuf,
}

impl GamePaths {
    /// `…/Deadlock/game/citadel`
    pub fn citadel(&self) -> PathBuf {
        self.root.join("game").join("citadel")
    }

    /// `…/game/citadel/addons`
    pub fn addons(&self) -> PathBuf {
        self.citadel().join("addons")
    }

    /// `…/game/citadel/gameinfo.gi`
    pub fn gameinfo(&self) -> PathBuf {
        self.citadel().join("gameinfo.gi")
    }

    /// `…/game/citadel/cfg`
    pub fn cfg_dir(&self) -> PathBuf {
        self.citadel().join("cfg")
    }

    /// `…/game/citadel/pak01_dir.vpk`
    #[allow(dead_code)] // used by the real-game VPK test and the portrait step
    pub fn pak01(&self) -> PathBuf {
        self.citadel().join("pak01_dir.vpk")
    }
}

/// Candidate Steam roots, most common first. Paths are not checked for
/// existence: callers run this before Steam is installed or on another disk.
/// What Steam's `appmanifest_1422450.acf` says about the install: the
/// build number, and whether the game is fully up to date (`StateFlags` 4).
#[derive(Debug, Clone, PartialEq)]
pub struct SteamState {
    pub build: String,
    pub ready: bool,
}

/// `None` when the game is not in a Steam library (copied folder, tests).
pub fn steam_state(game: &GamePaths) -> Option<SteamState> {
    let steamapps = game.root.parent()?.parent()?;
    parse_manifest(&std::fs::read_to_string(steamapps.join("appmanifest_1422450.acf")).ok()?)
}

fn parse_manifest(text: &str) -> Option<SteamState> {
    let value = |key: &str| {
        text.lines().find_map(|line| {
            let mut parts = line.split('"').filter(|p| !p.trim().is_empty());
            (parts.next()? == key).then(|| parts.next().map(str::to_string))?
        })
    };
    Some(SteamState {
        build: value("buildid")?,
        ready: value("StateFlags").as_deref() == Some("4"),
    })
}

#[cfg(unix)]
pub fn steam_roots() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    dedupe(vec![
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join("snap/steam/common/.local/share/Steam"),
    ])
}

#[cfg(windows)]
pub fn steam_roots() -> Vec<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};

    let mut roots = Vec::new();
    if let Ok(key) =
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(r"Software\Valve\Steam", KEY_READ)
    {
        if let Ok(path) = key.get_value::<String, _>("SteamPath") {
            roots.push(PathBuf::from(path.replace('/', "\\")));
        }
    }
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(pf) = std::env::var_os(var) {
            roots.push(PathBuf::from(pf).join("Steam"));
        }
    }
    dedupe(roots)
}

/// Where Deadlock usually is, for the "pick the folder" hints: under the
/// Steam folder that exists, else under the platform's usual one.
pub fn steam_hint() -> PathBuf {
    let usual = if cfg!(windows) {
        PathBuf::from(r"C:\Program Files (x86)\Steam")
    } else {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join(".local/share/Steam")
    };
    hint_in(&steam_roots(), usual)
}

fn hint_in(roots: &[PathBuf], usual: PathBuf) -> PathBuf {
    let steam = roots
        .iter()
        .find(|root| root.join("steamapps").is_dir())
        .cloned()
        .unwrap_or(usual);
    steam.join("steamapps").join("common").join("Deadlock")
}

/// Shown when a change is refused because the game has its files open.
pub const RUNNING: &str = "Deadlock is running: close it to change your mods.";

/// Is Deadlock open? Under Proton the game process's first argument is its
/// Windows path, so the same name check covers Linux and Windows.
pub fn running() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(procs) = std::fs::read_dir("/proc") else {
            return false;
        };
        procs.flatten().any(|p| {
            std::fs::read(p.path().join("cmdline")).is_ok_and(|cmd| {
                is_game(&String::from_utf8_lossy(
                    cmd.split(|b| *b == 0).next().unwrap_or(&[]),
                ))
            })
        })
    }
    #[cfg(windows)]
    {
        crate::local::helper("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .output()
            .is_ok_and(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .any(|line| is_game(line.split(',').next().unwrap_or("").trim_matches('"')))
            })
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    false
}

/// Refuse to touch game files while Deadlock runs: it holds the paks and
/// `gameinfo.gi` open, and half-swapped files crash it or load half a mod.
pub fn ensure_closed() -> std::io::Result<()> {
    if !cfg!(test) && running() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ResourceBusy,
            RUNNING,
        ));
    }
    Ok(())
}

/// `project8.exe` is the game's old code name, still seen on some builds.
fn is_game(arg0: &str) -> bool {
    let name = arg0.rsplit(['/', '\\']).next().unwrap_or(arg0);
    ["deadlock.exe", "project8.exe"]
        .iter()
        .any(|exe| name.eq_ignore_ascii_case(exe))
}

fn dedupe(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::with_capacity(paths.len());
    for p in paths {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Every library declared in a `libraryfolders.vdf`, with `\\` unescaped.
/// Supports both the modern (`"path" "…"`) and legacy (`"1" "…"`) shapes.
pub fn libraries_from_vdf(text: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((key, rest)) = split_quoted(line) else {
            continue;
        };
        if !(key.eq_ignore_ascii_case("path") || key.parse::<u32>().is_ok()) {
            continue;
        }
        let Some((value, _)) = split_quoted(rest) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        out.push(PathBuf::from(value.replace("\\\\", "\\")));
    }
    dedupe(out)
}

/// First `"quoted"` field in `s`, returning its content and the rest of the line.
fn split_quoted(s: &str) -> Option<(&str, &str)> {
    let rest = s.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some((&rest[..end], &rest[end + 1..]))
}

/// First install found: each root itself, then every library of its
/// `steamapps/libraryfolders.vdf`.
pub fn find_game(roots: &[PathBuf]) -> Option<GamePaths> {
    let mut libs: Vec<PathBuf> = Vec::new();
    for root in roots {
        libs.push(root.clone());
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(vdf) {
            for lib in libraries_from_vdf(&text) {
                libs.push(lib);
            }
        }
    }
    dedupe(libs)
        .into_iter()
        .find_map(|lib| game_root_from(&lib.join("steamapps/common/Deadlock")))
        .map(|root| GamePaths { root })
}

/// Convenience: detect using the standard Steam roots.
pub fn discover() -> Option<GamePaths> {
    find_game(&steam_roots())
}

/// Validate a manually picked folder. Accepts the game root, `game/`, or
/// `game/citadel/` and returns the equivalent `GamePaths`.
pub fn validate(root: &Path) -> Option<GamePaths> {
    game_root_from(root).map(|root| GamePaths { root })
}

/// Walk up at most three levels from `start` looking for a real install.
fn game_root_from(start: &Path) -> Option<PathBuf> {
    let mut current = start;
    for _ in 0..3 {
        if current.join("game/citadel/gameinfo.gi").is_file() {
            return Some(current.to_path_buf());
        }
        current = current.parent()?;
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn recognises_the_game_process() {
        assert!(super::is_game(
            r"Z:\\home\\me\\Deadlock\\game\\bin\\win64\\deadlock.exe"
        ));
        assert!(super::is_game(
            "C:/Steam/steamapps/common/Deadlock/game/bin/win64/Deadlock.exe"
        ));
        assert!(super::is_game("project8.exe"));
        assert!(!super::is_game("/usr/bin/python3"));
        assert!(!super::is_game("/home/me/Deadlock/cursed-apple-mod"));
        assert!(!super::is_game(""));
    }

    use super::*;

    #[test]
    fn hint_follows_the_steam_folder_that_exists() {
        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().join("Steam");
        std::fs::create_dir_all(real.join("steamapps")).unwrap();
        let usual = tmp.path().join("usual");
        let ends = Path::new("steamapps/common/Deadlock");
        let roots = [tmp.path().join("none"), real.clone()];
        assert_eq!(hint_in(&roots, usual.clone()), real.join(ends));
        assert_eq!(hint_in(&[], usual.clone()), usual.join(ends));
    }

    #[test]
    fn reads_steam_manifest() {
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"1422450\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"buildid\"\t\t\"27334807\"\n}\n";
        assert_eq!(
            parse_manifest(acf),
            Some(SteamState {
                build: "27334807".into(),
                ready: true
            })
        );
        let updating = acf.replace("\"4\"", "\"1026\"");
        assert!(!parse_manifest(&updating).unwrap().ready);
        assert_eq!(parse_manifest("nothing"), None);
    }
    use std::fs;

    fn fake_game(lib: &std::path::Path) -> std::path::PathBuf {
        let citadel = lib.join("steamapps/common/Deadlock/game/citadel");
        fs::create_dir_all(&citadel).unwrap();
        fs::write(citadel.join("gameinfo.gi"), "// fake").unwrap();
        lib.join("steamapps/common/Deadlock")
    }

    #[test]
    fn parses_windows_escaped_paths() {
        let v = "\"libraryfolders\"\n{\n\"0\"\n{\n\"path\"\t\t\"D:\\\\SteamLibrary\"\n}\n}";
        assert_eq!(
            libraries_from_vdf(v),
            vec![PathBuf::from("D:\\SteamLibrary")]
        );
    }

    #[test]
    fn parses_legacy_numeric_keys() {
        let v = "\"LibraryFolders\"\n{\n\t\"1\"\t\t\"E:\\\\Games\\\\Steam\"\n\t\"2\"\t\t\"/mnt/data/Steam\"\n}";
        assert_eq!(
            libraries_from_vdf(v),
            vec![
                PathBuf::from("E:\\Games\\Steam"),
                PathBuf::from("/mnt/data/Steam")
            ]
        );
    }

    #[test]
    fn finds_game_in_second_library() {
        let tmp = tempfile::tempdir().unwrap();
        let lib1 = tmp.path().join("lib1");
        let lib2 = tmp.path().join("lib2");
        fs::create_dir_all(lib1.join("steamapps")).unwrap();
        let root = fake_game(&lib2);
        assert_eq!(find_game(&[lib1, lib2]).map(|g| g.root), Some(root));
    }

    #[test]
    fn expands_libraryfolders_vdf() {
        let tmp = tempfile::tempdir().unwrap();
        let steam_root = tmp.path().join("steam");
        let lib = tmp.path().join("OtherLibrary");
        let root = fake_game(&lib);
        fs::create_dir_all(steam_root.join("steamapps")).unwrap();
        let vdf = format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}",
            lib.display()
        );
        fs::write(steam_root.join("steamapps/libraryfolders.vdf"), vdf).unwrap();
        assert_eq!(find_game(&[steam_root]).map(|g| g.root), Some(root));
    }

    #[cfg(unix)]
    #[test]
    fn flatpak_and_snap_roots_listed() {
        for suffix in [
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
            "snap/steam/common/.local/share/Steam",
        ] {
            assert!(
                steam_roots().iter().any(|p| p.ends_with(suffix)),
                "steam_roots() = {:?}",
                steam_roots()
            );
        }
    }

    #[test]
    fn validate_accepts_citadel_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Deadlock");
        let citadel = root.join("game/citadel");
        fs::create_dir_all(&citadel).unwrap();
        fs::write(citadel.join("gameinfo.gi"), "").unwrap();

        let expected = Some(GamePaths { root: root.clone() });
        assert_eq!(validate(&citadel), expected);
        assert_eq!(validate(&root), expected);
        assert_eq!(validate(&root.join("game")), expected);
    }

    #[test]
    fn validate_rejects_non_game_dir() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(validate(tmp.path()), None);
    }

    #[test]
    fn find_game_returns_none_when_missing() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(find_game(&[tmp.path().to_path_buf()]), None);
    }
}
