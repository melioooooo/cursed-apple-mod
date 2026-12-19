//! Mount the `addons` folder in Deadlock's `gameinfo.gi`, reversibly.

use std::fs;
use std::io;

use crate::game::GamePaths;

/// Suffix identifying the line we maintain.
pub const MARK: &str = "// cursed-apple-mod";

#[cfg(test)]
const VANILLA: &str = include_str!("../tests/fixtures/gameinfo.gi");

/// Return the patched text, or `None` when `SearchPaths` already mounts
/// `citadel/addons` (ours, DMM's, or hand-added) with the `Mod` and `Write`
/// entries it needs, or when there is no block we understand.
pub fn ensure_addons(text: &str) -> Option<String> {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();

    let search_paths = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case("SearchPaths"))?;
    let open = (search_paths + 1..lines.len()).find(|&i| lines[i].trim() == "{")?;
    let close = matching_brace(&lines, open)?;

    let next = lines[open + 1..close]
        .iter()
        .find(|l| !l.trim().is_empty() && !l.trim().starts_with("//"))
        .map_or("", String::as_str);
    let indent = next[..next.len() - next.trim_start().len()].to_string();
    let line = |role: &str, path: &str| format!("{indent}{role}\t\t{path} {MARK}");

    let mut changed = false;
    let mount = match (open + 1..close).find(|&i| is_entry(&lines[i], "Game", "citadel/addons")) {
        Some(i) => i,
        None => {
            // Where DMM puts it: after the language paths, before the game's.
            let at = (open + 1..close)
                .find(|&i| is_entry(&lines[i], "Game", "citadel"))
                .unwrap_or(open + 1);
            lines.insert(at, line("Game", "citadel/addons"));
            changed = true;
            at
        }
    };
    // Without these, the engine takes the first `Game` entry, our addons
    // folder, as the mod and write directory, and dies on launch.
    for (dir, before) in [("citadel", None), ("core", Some("core"))] {
        for role in ["Mod", "Write"] {
            let close = matching_brace(&lines, open)?;
            if lines[open + 1..close]
                .iter()
                .any(|l| is_entry(l, role, dir))
            {
                continue;
            }
            let at = match before {
                None => (mount + 1..close)
                    .find(|&i| is_entry(&lines[i], "Game", "citadel"))
                    .unwrap_or(mount + 1),
                Some(path) => (open + 1..close)
                    .find(|&i| is_entry(&lines[i], "Game", path))
                    .unwrap_or(close),
            };
            lines.insert(at, line(role, dir));
            changed = true;
        }
    }
    changed.then(|| lines.join(nl))
}

/// True when the `SearchPaths` block mounts `citadel/addons`. False also when
/// there is no block we understand: a game update changed the file's layout
/// and mods can no longer be plugged in.
pub fn mounts_addons(text: &str) -> bool {
    let lines: Vec<String> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    let Some(search_paths) = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case("SearchPaths"))
    else {
        return false;
    };
    let Some(open) = (search_paths + 1..lines.len()).find(|&i| lines[i].trim() == "{") else {
        return false;
    };
    let Some(close) = matching_brace(&lines, open) else {
        return false;
    };
    lines[open + 1..close]
        .iter()
        .any(|l| is_entry(l, "Game", "citadel/addons"))
}

/// What `gameinfo.gi` should read: addons mounted and, once we have taken
/// over from DMM, its overlay off (its repaired copies of old mods' models
/// are mounted first and would hide whatever is in `addons/`).
pub fn patched(game: &GamePaths, text: &str) -> String {
    let out = ensure_addons(text).unwrap_or_else(|| text.to_string());
    let addons = game.addons();
    if addons.join(".dmm.json.cursed-adopted").is_file() && !addons.join(".dmm.json").exists() {
        disable_dmm_overlay(&out)
    } else {
        out
    }
}

/// Ensure the mount, writing the file when needed. Returns true when changed.
/// The caller has checked that Deadlock is closed. The original is kept beside
/// it and refreshed when Steam moves to a new build; the write itself goes
/// through `config::write_game_file`, the same path the FPS settings use.
pub fn apply_checked(game: &GamePaths) -> io::Result<bool> {
    let path = game.gameinfo();
    let text = fs::read_to_string(&path)?;
    let patched = patched(game, &text);
    if patched == text {
        return Ok(false);
    }
    let build = crate::game::steam_state(game).map(|s| s.build);
    crate::config::write_game_file(&path, &patched, build.as_deref())?;
    Ok(true)
}

/// True when the text holds a line this app wrote, either the addons mount or
/// the FPS block. Such a file is never taken for the game's original.
pub fn ours(text: &str) -> bool {
    text.contains(MARK) || text.lines().any(|line| line.trim() == crate::cfg::BEGIN)
}

/// Comment out DMM's overlay mount. Its files stay on disk.
fn disable_dmm_overlay(text: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| {
            let code = line.split("//").next().unwrap_or("");
            let mut tokens = code.split_whitespace().map(|t| t.trim_matches('"'));
            let is_overlay = tokens
                .next()
                .is_some_and(|t| t.eq_ignore_ascii_case("Game"))
                && tokens
                    .next()
                    .is_some_and(|t| t.to_ascii_lowercase().starts_with("citadel/dmm_"));
            if is_overlay {
                let indent = &line[..line.len() - line.trim_start().len()];
                format!(
                    "{indent}// cursed-apple-mod disabled: {}",
                    line.trim_start()
                )
            } else {
                line.to_string()
            }
        })
        .collect()
}

fn is_entry(line: &str, role: &str, path: &str) -> bool {
    let code = line.split("//").next().unwrap_or("");
    let mut tokens = code.split_whitespace().map(|t| t.trim_matches('"'));
    matches!(
        (tokens.next(), tokens.next()),
        (Some(r), Some(p)) if r.eq_ignore_ascii_case(role) && p.eq_ignore_ascii_case(path)
    )
}

fn matching_brace(lines: &[String], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, line) in lines.iter().enumerate().skip(open) {
        for ch in line.chars() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_an_unknown_layout_from_a_mounted_one() {
        let mounted = ensure_addons(VANILLA).unwrap();
        assert!(mounts_addons(&mounted));
        assert!(!mounts_addons(VANILLA));
        // A layout without SearchPaths: nothing to patch, and not mounted.
        let changed = "\"GameInfo\"\n{\n\tFileSystem\n\t{\n\t\tPaths\n\t\t{\n\t\t}\n\t}\n}\n";
        assert_eq!(ensure_addons(changed), None);
        assert!(!mounts_addons(changed));
    }

    /// Checkout line endings depend on the platform; tests work on LF.
    fn vanilla() -> String {
        VANILLA.replace("\r\n", "\n")
    }

    /// Valve's block has no `Mod`/`Write`: both default to the first `Game`
    /// entry, so mounting `addons` alone makes the game die on launch.
    const MODDED: [&str; 7] = [
        "Game citadel/addons",
        "Mod citadel",
        "Write citadel",
        "Game citadel",
        "Mod core",
        "Write core",
        "Game core",
    ];

    fn entries(text: &str) -> Vec<String> {
        text.lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|l| ["Game ", "Mod ", "Write "].iter().any(|k| l.starts_with(k)))
            .collect()
    }

    #[test]
    fn keeps_citadel_as_mod_and_write_path() {
        let out = ensure_addons(&vanilla()).unwrap();
        assert_eq!(entries(&out), MODDED);
    }

    #[test]
    fn repairs_the_lone_mount_of_0_1_0() {
        let broken = vanilla().replace(
            "SearchPaths\n\t\t{",
            "SearchPaths\n\t\t{\n\t\t\tGame\t\tcitadel/addons // cursed-apple-mod",
        );
        let out = ensure_addons(&broken).unwrap();
        assert_eq!(entries(&out), MODDED);
        assert_eq!(ensure_addons(&out), None);
    }

    #[test]
    fn reapplies_on_vanilla_file() {
        let out = ensure_addons(&vanilla()).unwrap();
        assert!(out.contains("Game\t\tcitadel/addons // cursed-apple-mod"));
        assert!(ensure_addons(&out).is_none());
    }

    #[test]
    fn dmm_block_counts_as_mounted() {
        let text = vanilla().replace(
            "SearchPaths\n\t\t{",
            "SearchPaths\n\t\t{\n\t\t\tGame\t\tcitadel/addons // dmm-search-path\n\t\t\tMod citadel\n\t\t\tWrite citadel\n\t\t\tMod core\n\t\t\tWrite core",
        );
        assert!(ensure_addons(&text).is_none());
    }

    #[test]
    fn hand_added_block_counts_as_mounted() {
        let text = vanilla().replace(
            "SearchPaths\n\t\t{",
            "SearchPaths\n\t\t{\n\t\t\tGame citadel/addons\n\t\t\tMod citadel\n\t\t\tWrite citadel\n\t\t\tMod core\n\t\t\tWrite core",
        );
        assert!(ensure_addons(&text).is_none());
    }

    #[test]
    fn commented_mount_does_not_count() {
        let text = vanilla().replace(
            "SearchPaths\n\t\t{",
            "SearchPaths\n\t\t{\n\t\t\t// Game\t\tcitadel/addons",
        );
        assert!(ensure_addons(&text).is_some());
    }

    #[test]
    fn mount_precedes_game_citadel() {
        let out = ensure_addons(&vanilla()).unwrap();
        let ours = out.find("citadel/addons // cursed-apple-mod").unwrap();
        let first_citadel = out.find("Game\t\t\t\tcitadel").unwrap();
        assert!(ours < first_citadel);
    }

    #[test]
    fn keeps_line_endings() {
        let crlf = vanilla().replace('\n', "\r\n");
        let out = ensure_addons(&crlf).unwrap();
        assert_eq!(out.matches('\n').count(), out.matches("\r\n").count());
        assert!(out.contains("// cursed-apple-mod\r\n"));
    }

    #[test]
    fn no_search_paths_is_left_alone() {
        assert!(ensure_addons("\"GameInfo\"\n{\n}\n").is_none());
    }

    #[test]
    fn mount_is_idempotent() {
        let once = ensure_addons(&vanilla()).unwrap();
        assert_eq!(ensure_addons(&once), None);
        assert_eq!(once.matches(MARK).count(), 5);
    }

    fn manifest(steamapps: &std::path::Path, build: &str) {
        std::fs::create_dir_all(steamapps).unwrap();
        std::fs::write(
            steamapps.join("appmanifest_1422450.acf"),
            format!(
                "\"AppState\"\n{{\n\t\"appid\"\t\t\"1422450\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"buildid\"\t\t\"{build}\"\n}}\n"
            ),
        )
        .unwrap();
    }

    #[test]
    fn backup_kept_and_refreshed_when_the_build_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let steamapps = tmp.path().join("steamapps");
        let root = steamapps.join("common/Deadlock");
        let citadel = root.join("game/citadel");
        fs::create_dir_all(&citadel).unwrap();
        let game = GamePaths { root };
        let original = vanilla();
        fs::write(game.gameinfo(), &original).unwrap();
        manifest(&steamapps, "100");

        assert!(apply_checked(&game).unwrap());
        assert!(!apply_checked(&game).unwrap());
        let written = fs::read_to_string(game.gameinfo()).unwrap();
        assert!(written.contains(MARK));
        let backup = citadel.join("gameinfo.gi.cursed-backup");
        assert_eq!(fs::read_to_string(&backup).unwrap(), original);

        // The game updates: new file, new build. The backup follows.
        let fresh = format!("{original}// build 200\n");
        fs::write(game.gameinfo(), &fresh).unwrap();
        manifest(&steamapps, "200");
        assert!(apply_checked(&game).unwrap());
        assert_eq!(fs::read_to_string(&backup).unwrap(), fresh);
        assert!(fs::read_to_string(game.gameinfo()).unwrap().contains(MARK));
    }

    #[test]
    fn a_file_holding_our_lines_is_never_taken_for_the_original() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("gameinfo.gi");
        fs::write(&path, "vanilla").unwrap();
        crate::config::write_game_file(&path, "patched // cursed-apple-mod", Some("1")).unwrap();
        let backup = tmp.path().join("gameinfo.gi.cursed-backup");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "vanilla");

        // The file on disk now holds our line: a new build must not copy it.
        fs::write(&path, "patched // cursed-apple-mod edited").unwrap();
        crate::config::write_game_file(&path, "patched again", Some("2")).unwrap();
        assert_eq!(fs::read_to_string(&backup).unwrap(), "vanilla");
    }

    #[test]
    fn missing_gameinfo_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().to_path_buf(),
        };
        assert!(apply_checked(&game).is_err());
    }

    #[test]
    #[ignore = "needs a Deadlock install"]
    fn real() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let text = std::fs::read_to_string(game.gameinfo()).unwrap();
        // Strip any existing mount (DMM's or ours) to simulate a game update.
        let vanilla: String = text
            .split_inclusive('\n')
            .filter(|l| !is_entry(l, "Game", "citadel/addons"))
            .collect();
        let out = ensure_addons(&vanilla).expect("real gameinfo.gi not understood");
        println!(
            "{}",
            out.lines()
                .skip_while(|l| !l.contains("SearchPaths"))
                .take(6)
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(ensure_addons(&out).is_none());
    }

    #[test]
    fn dmm_overlay_is_off_only_after_takeover() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().to_path_buf(),
        };
        fs::create_dir_all(game.addons()).unwrap();
        let line = "SearchPaths\n\t\t{\n\t\t\tGame\t\tcitadel/dmm_localization_default\n\t\t\tGame\t\tcitadel/addons\n\t\t\tMod citadel\n\t\t\tWrite citadel\n\t\t\tMod core\n\t\t\tWrite core";
        let text = vanilla().replace("SearchPaths\n\t\t{", line);
        fs::write(game.gameinfo(), &text).unwrap();

        // DMM still manages the folder: leave its mount alone.
        fs::write(game.addons().join(".dmm.json"), "{}").unwrap();
        assert!(!apply_checked(&game).unwrap());

        fs::rename(
            game.addons().join(".dmm.json"),
            game.addons().join(".dmm.json.cursed-adopted"),
        )
        .unwrap();
        assert!(apply_checked(&game).unwrap());
        let out = fs::read_to_string(game.gameinfo()).unwrap();
        assert!(
            out.contains("// cursed-apple-mod disabled: Game\t\tcitadel/dmm_localization_default")
        );
        assert!(out.contains("\n\t\t\tGame\t\tcitadel/addons"));
        assert!(!apply_checked(&game).unwrap());
    }

    #[test]
    #[ignore = "needs a Deadlock install"]
    fn real_dmm_overlay() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let text = fs::read_to_string(game.gameinfo()).unwrap();
        let out = disable_dmm_overlay(&text);
        let changed: Vec<&str> = out.lines().filter(|l| !text.contains(l)).collect();
        println!("{changed:#?}");
        assert!(changed.len() <= 1);
    }
}
