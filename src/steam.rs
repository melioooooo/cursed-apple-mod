//! Mods and FPS settings kept when Deadlock is started from Steam itself. A
//! game update rewrites `gameinfo.gi`, and only the app puts our lines back:
//! the player can have Steam run it right before the game, from Deadlock's
//! launch options. The app shows the line to paste, it never edits Steam.

use std::path::{Path, PathBuf};

use crate::{cfg, config, game, gameinfo, log};

pub const FLAG: &str = "--before-game";

/// Plug the mods back in, no window. Only `gameinfo.gi`: the mod list may be
/// open in the app at the same time.
pub fn before_game() {
    log::init(&config::cache_dir());
    let settings = match config::Settings::load(&config::data_dir()) {
        Ok(settings) => settings.unwrap_or_default(),
        Err(e) => return log::line(&format!("before the game: settings unreadable: {e}")),
    };
    if let Some(game) = crate::resolve_game(&settings).0 {
        let done = repair(&game, &settings.cfg);
        log::line(&format!("before the game, asked by Steam: {done:?}"));
    }
}

/// Whether something had to be put back.
fn repair(game: &game::GamePaths, state: &cfg::CfgState) -> std::io::Result<bool> {
    game::ensure_closed()?;
    let mods = gameinfo::apply_checked(game)?;
    let fps = *state != cfg::CfgState::default() && cfg::write_checked(game, state)?;
    Ok(mods || fps)
}

/// The rest of Steam's command line, when it hands us the game to start:
/// started and waited for, as Steam follows this process.
pub fn run(command: &[String]) -> i32 {
    let Some((program, args)) = command.split_first() else {
        return 0;
    };
    match std::process::Command::new(program).args(args).status() {
        Ok(status) => status.code().unwrap_or(0),
        Err(e) => {
            log::line(&format!("before the game: {program} did not start: {e}"));
            1
        }
    }
}

/// Deadlock's launch options as Steam last saved them, for the first of
/// `accounts` that has the game.
pub fn launch_options(roots: &[PathBuf], accounts: &[u32]) -> Option<String> {
    accounts.iter().find_map(|account| {
        roots.iter().find_map(|root| {
            let file = root.join(format!("userdata/{account}/config/localconfig.vdf"));
            options_in(&std::fs::read_to_string(file).ok()?)
        })
    })
}

/// `None` when the file does not list the game; empty when it has no options.
fn options_in(vdf: &str) -> Option<String> {
    let mut path: Vec<String> = Vec::new();
    let mut key = String::new();
    let mut listed = false;
    for line in vdf.lines() {
        match line.trim() {
            "{" => {
                path.push(std::mem::take(&mut key).to_ascii_lowercase());
                listed |= path.ends_with(&["apps".into(), "1422450".into()]);
            }
            "}" => {
                path.pop();
            }
            line => {
                let Some((name, rest)) = quoted(line) else {
                    continue;
                };
                if name.eq_ignore_ascii_case("LaunchOptions")
                    && path.ends_with(&["apps".into(), "1422450".into()])
                {
                    return quoted(rest).map(|(value, _)| value);
                }
                key = name;
            }
        }
    }
    listed.then(String::new)
}

/// The first `"text"` of a line, `\"` and `\\` undone, and what follows it.
fn quoted(line: &str) -> Option<(String, &str)> {
    let rest = line.trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &rest[i + 1..])),
            '\\' => out.push(chars.next()?.1),
            c => out.push(c),
        }
    }
    None
}

/// What the player pastes in Steam: their own options kept, ours in front.
pub fn line(exe: &Path, current: &str) -> String {
    let current = current.trim();
    if current.contains(FLAG) {
        return current.to_string();
    }
    let game = match current {
        "" => "%command%".to_string(),
        c if c.contains("%command%") => c.to_string(),
        c => format!("%command% {c}"),
    };
    let exe = exe.display().to_string();
    if cfg!(windows) {
        // No shell there: the app starts the game itself.
        return format!("\"{exe}\" {FLAG} {game}");
    }
    // Steam hands the line to `sh`: with `;` the game starts even once the
    // app is gone.
    let exe: String = exe
        .chars()
        .flat_map(|c| {
            matches!(c, '"' | '$' | '`' | '\\')
                .then_some('\\')
                .into_iter()
                .chain([c])
        })
        .collect();
    format!("\"{exe}\" {FLAG}; {game}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const VDF: &str = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"Valve\"\n\t\t{\n\t\t\t\"Steam\"\n\t\t\t{\n\t\t\t\t\"apps\"\n\t\t\t\t{\n\t\t\t\t\t\"730\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LaunchOptions\"\t\t\"-novid\"\n\t\t\t\t\t}\n\t\t\t\t\t\"1422450\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LastPlayed\"\t\t\"1\"\nOPTIONS\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n\t\"apptickets\"\n\t{\n\t\t\"1422450\"\t\t\"00\"\n\t}\n}\n";

    #[test]
    fn steam_s_options_are_read_for_deadlock_only() {
        let with = |options: &str| VDF.replace("OPTIONS", options);
        assert_eq!(options_in(&with("")).as_deref(), Some(""));
        let own =
            with("\t\"LaunchOptions\"\t\t\"\\\"/opt/my app\\\" --before-game; %command% -dx11\"\n");
        assert_eq!(
            options_in(&own).as_deref(),
            Some("\"/opt/my app\" --before-game; %command% -dx11")
        );
        assert_eq!(options_in("\"apps\"\n{\n\t\"730\"\n\t{\n\t}\n}\n"), None);

        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("userdata/42/config");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("localconfig.vdf"), own).unwrap();
        let roots = [tmp.path().join("none"), tmp.path().to_path_buf()];
        assert!(launch_options(&roots, &[7, 42]).unwrap().contains(FLAG));
        assert_eq!(launch_options(&roots, &[7]), None);
    }

    #[test]
    fn the_line_keeps_the_player_s_own_options() {
        let exe = Path::new("/opt/my app/cursed");
        let ours = if cfg!(windows) {
            "\"/opt/my app/cursed\" --before-game "
        } else {
            "\"/opt/my app/cursed\" --before-game; "
        };
        for (current, game) in [
            ("", "%command%"),
            ("-novid -dx11", "%command% -novid -dx11"),
            (
                "gamemoderun %command% -novid",
                "gamemoderun %command% -novid",
            ),
        ] {
            assert_eq!(line(exe, current), format!("{ours}{game}"));
        }
        // Already there: nothing to add.
        let done = format!("{ours}%command%");
        assert_eq!(line(exe, &done), done);
    }

    /// The real shell, a folder name with everything awkward in it, and the
    /// app missing: the game starts all the same.
    #[cfg(unix)]
    #[test]
    fn the_game_starts_even_without_the_app() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("a \"b\" $HOME `c`");
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("app");
        let start = || {
            let line = line(&exe, "").replace("%command%", "echo game");
            let out = std::process::Command::new("sh")
                .args(["-c", &line])
                .output();
            String::from_utf8(out.unwrap().stdout).unwrap()
        };
        assert_eq!(start(), "game\n");
        std::fs::write(&exe, "#!/bin/sh\necho app $1\n").unwrap();
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&exe, mode).unwrap();
        assert_eq!(start(), "app --before-game\ngame\n");
    }

    #[test]
    fn a_game_update_is_repaired_once() {
        let tmp = tempfile::tempdir().unwrap();
        let game = game::GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        std::fs::create_dir_all(game.citadel()).unwrap();
        let text = "\"GameInfo\"\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\tcitadel\n\t\t}\n\t}\n\tConVars\n\t{\n\t}\n}\n";
        std::fs::write(game.gameinfo(), text).unwrap();
        let state = cfg::CfgState::default();
        assert!(repair(&game, &state).unwrap());
        assert!(gameinfo::mounts_addons(
            &std::fs::read_to_string(game.gameinfo()).unwrap()
        ));
        assert!(!repair(&game, &state).unwrap());
        assert_eq!(run(&[]), 0);
    }
}
