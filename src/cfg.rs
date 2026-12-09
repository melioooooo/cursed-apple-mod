//! Managed block inside `citadel/cfg/autoexec.cfg`, plus FPS presets.
//!
//! Deadlock only runs `autoexec.cfg` when launched with `+exec autoexec`;
//! the UI shows that option next to the copy button, it is never written
//! into the file itself.

use std::fs;
use std::io;

use serde::{Deserialize, Serialize};

use crate::game::GamePaths;

pub const BEGIN: &str = "// >>> cursed-apple-mod (managed) >>>";
pub const END: &str = "// <<< cursed-apple-mod <<<";
/// Paste this into Steam ▸ Deadlock ▸ Properties ▸ Launch Options.
pub const LAUNCH_OPTION: &str = "+exec autoexec";

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct CfgState {
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub custom: Vec<String>,
}

pub fn presets() -> &'static [(&'static str, &'static str)] {
    &[
        ("perf-max", include_str!("../presets/perf-max.cfg")),
        ("balanced", include_str!("../presets/balanced.cfg")),
    ]
}

/// Lines to place inside the managed block: the preset's own text (with its
/// source comments) followed by the user's custom lines.
pub fn render(state: &CfgState) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(id) = state.preset.as_deref()
        && let Some((_, text)) = presets().iter().find(|(preset, _)| *preset == id)
    {
        lines.extend(text.lines().map(str::to_string));
    }
    for custom in &state.custom {
        let line = custom.trim();
        if !line.is_empty() {
            lines.push(line.to_string());
        }
    }
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// Replace our managed block (if any) with `lines`, leaving every other line
/// untouched. An empty `lines` removes the block. Line endings follow the
/// existing text.
pub fn apply_block(existing: &str, lines: &[String]) -> String {
    let crlf = existing.contains("\r\n");
    let newline = if crlf { "\r\n" } else { "\n" };

    let mut kept: Vec<String> = Vec::new();
    let mut inside = false;
    for raw in existing.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.trim() == BEGIN {
            inside = true;
            continue;
        }
        if inside {
            if line.trim() == END {
                inside = false;
            }
            continue;
        }
        kept.push(line.to_string());
    }
    while kept.last().is_some_and(|line| line.is_empty()) {
        kept.pop();
    }

    if !lines.is_empty() {
        kept.push(BEGIN.to_string());
        kept.extend(lines.iter().cloned());
        kept.push(END.to_string());
    }

    let mut out = kept.join(newline);
    if !out.is_empty() {
        out.push_str(newline);
    }
    out
}

/// Read `autoexec.cfg`, replace our block, write it back. Never touches
/// anything outside the block.
pub fn write(game: &GamePaths, state: &CfgState) -> io::Result<()> {
    let dir = game.cfg_dir();
    let target = dir.join("autoexec.cfg");
    let existing = match fs::read_to_string(&target) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let updated = apply_block(&existing, &render(state));
    fs::create_dir_all(&dir)?;
    let temp = dir.join("autoexec.cfg.cursed-tmp");
    fs::write(&temp, updated)?;
    match fs::rename(&temp, &target) {
        Ok(()) => Ok(()),
        Err(_) if target.exists() => {
            fs::remove_file(&target)?;
            fs::rename(&temp, &target)
        }
        Err(e) => Err(e),
    }
}

/// True when the text currently has our block.
pub fn installed(existing: &str) -> bool {
    existing.lines().any(|line| line.trim() == BEGIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(preset: &str, custom: &[&str]) -> CfgState {
        CfgState {
            preset: Some(preset.to_string()),
            custom: custom.iter().map(|line| line.to_string()).collect(),
        }
    }

    #[test]
    fn keeps_user_lines() {
        let existing = "// my binds\nbind x \"say hi\"\n";
        let block = render(&state("balanced", &[]));
        let updated = apply_block(existing, &block);

        assert!(updated.starts_with("// my binds\nbind x \"say hi\"\n"));
        assert_eq!(updated.matches(BEGIN).count(), 1);
        assert!(updated.contains("fps_max_ui 120"));
    }

    #[test]
    fn replaces_block() {
        let once = apply_block("bind q quit\n", &render(&state("balanced", &[])));
        let twice = apply_block(&once, &render(&state("perf-max", &["fps_max 240"])));

        assert_eq!(twice.matches(BEGIN).count(), 1);
        assert_eq!(twice.matches(END).count(), 1);
        assert!(twice.contains("cl_ragdoll_limit 0"));
        assert!(twice.contains("fps_max 240"));
        assert!(!twice.contains("fps_max_ui 120"));
        assert!(twice.starts_with("bind q quit\n"));
    }

    #[test]
    fn empty_removes_block() {
        let existing = "bind q quit\n";
        let with_block = apply_block(existing, &render(&state("balanced", &[])));
        assert!(installed(&with_block));

        let removed = apply_block(&with_block, &[]);
        assert_eq!(removed, existing);
        assert!(!installed(&removed));
    }

    #[test]
    fn presets_are_clean() {
        for (id, text) in presets() {
            assert!(!id.is_empty());
            let mut sources = 0;
            let mut commands = 0;
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if line.starts_with("//") {
                    if line.starts_with("// source: http") {
                        sources += 1;
                    }
                    continue;
                }
                commands += 1;
                assert!(is_command(line), "preset {id} has an invalid line: {line}");
                assert!(!line.contains("sv_cheats"));
            }
            assert!(sources >= 2, "preset {id} needs at least two sources");
            assert!(commands > 0, "preset {id} is empty");
        }
    }

    fn is_command(line: &str) -> bool {
        let mut parts = line.splitn(2, ' ');
        let name = parts.next().unwrap_or("");
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return false;
        }
        match parts.next() {
            Some(value) => !value.trim().is_empty(),
            None => true,
        }
    }

    #[test]
    fn render_ignores_unknown_preset_and_blank_custom() {
        let lines = render(&CfgState {
            preset: Some("nope".into()),
            custom: vec!["  fps_max 144  ".into(), "   ".into()],
        });
        assert_eq!(lines, vec!["fps_max 144".to_string()]);
    }

    #[test]
    fn write_is_reversible() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        fs::create_dir_all(game.cfg_dir()).unwrap();
        let file = game.cfg_dir().join("autoexec.cfg");
        fs::write(&file, "bind q quit\n").unwrap();

        write(&game, &state("perf-max", &["fps_max 144"])).unwrap();
        let after = fs::read_to_string(&file).unwrap();
        assert!(after.starts_with("bind q quit\n"));
        assert!(after.contains("fps_max 144"));
        assert!(installed(&after));

        write(&game, &CfgState::default()).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "bind q quit\n");
    }

    #[test]
    fn crlf_is_preserved() {
        let existing = "bind q quit\r\n";
        let updated = apply_block(existing, &render(&state("balanced", &[])));
        assert!(updated.starts_with("bind q quit\r\n"));
        assert!(!updated.replace("\r\n", "").contains('\n'));
    }
}
