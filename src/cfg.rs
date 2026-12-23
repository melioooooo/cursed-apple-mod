//! FPS tiers, written as convars into the `ConVars` block of `gameinfo.gi`.
//!
//! Deadlock reads that block at every launch, so no Steam launch option is
//! needed (unlike `autoexec.cfg`). Our lines sit between two marker comments;
//! a stock line we override is commented out with `ORIG` and put back when the
//! tier is turned off. A game update replaces the file: `write` runs again at
//! every launch.

use std::fs;
use std::io;

use serde::{Deserialize, Serialize};

use crate::game::GamePaths;

pub const BEGIN: &str = "// >>> cursed-apple-mod (managed) >>>";
pub const END: &str = "// <<< cursed-apple-mod <<<";
const ORIG: &str = "// cursed-apple-mod-orig: ";

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct CfgState {
    /// Tier id from `TIERS`, or None for off.
    #[serde(default)]
    pub preset: Option<String>,
    /// Extra `name value` lines, written after the tier.
    #[serde(default)]
    pub custom: Vec<String>,
    /// A community config, used instead of a tier. Stored whole so it can be
    /// written again after a game update without the network.
    #[serde(default)]
    pub community: Option<Community>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct Community {
    pub id: String,
    pub entries: Vec<(String, String)>,
}

/// Configs published in one GameBanana mod (Sqooky's OptimizationLock,
/// GPL-3.0): downloaded when the player asks, never shipped with the app.
pub const COMMUNITY_MOD: u64 = 656341;

/// (id, name, start of the file name in that mod, place on the looks→frames
/// line). The places follow the authors' own descriptions.
pub const COMMUNITY: &[(&str, &str, &str, f32)] = &[
    ("sqooky", "Sqooky", "sqooky_s_performance_config", 0.36),
    ("eskay", "Eskay", "eskay_s_config", 0.50),
    ("piggy", "Piggy", "piggy_s_config", 0.68),
    ("sqooky-max", "Sqooky max", "sqooky_s_maxfps_config", 0.88),
    ("kaizu", "Kaizu max", "kaizuchaneru_s_max_fps_config", 1.0),
];

/// The families a setting can belong to, in display order, each with the name
/// fragments that put it there. The first family that matches wins.
const FAMILIES: &[(&str, &[&str])] = &[
    (
        "view",
        &[
            "farz",
            "mapextents",
            "fov",
            "camera",
            "glow",
            "outline",
            "unit_status",
            "pvs",
            "size_cull",
            "minimap",
            "aspectratio",
        ],
    ),
    ("shadows", &["shadow", "csm"]),
    ("particles", &["particle"]),
    (
        "effects",
        &[
            "ssao",
            "depth_of_field",
            "dof",
            "bloom",
            "antialias",
            "post_",
            "_post",
            "blur",
            "msaa",
            "fxaa",
            "motion",
        ],
    ),
    (
        "lighting",
        &["light", "fog", "sun", "cubemap", "reflect", "lb_"],
    ),
    (
        "world",
        &[
            "grass", "clutter", "rope", "wind", "decal", "ragdoll", "cloth", "phys", "lod", "sc_",
            "water", "sky", "blood", "impact", "skeleton",
        ],
    ),
    ("textures", &["texture", "mat_"]),
    ("interface", &["panorama", "hud", "_ui", "ui_"]),
    (
        "engine",
        &[
            "thread", "fps_max", "engine_", "latency", "gpu", "cpu", "job",
        ],
    ),
    (
        "network",
        &[
            "cl_interp",
            "rate",
            "tick",
            "cl_cmd",
            "net_",
            "cq_",
            "cl_clock",
            "usercmd",
            "cl_poll",
        ],
    ),
    ("sound", &["snd", "audio", "sound", "voice"]),
];

/// How many settings fall in each family, and the names of those that change
/// what the player can see.
pub fn explain(entries: &[(String, String)]) -> (Vec<(&'static str, usize)>, Vec<String>) {
    let family = |name: &str| {
        let name = name.to_ascii_lowercase();
        FAMILIES
            .iter()
            .find(|(_, parts)| parts.iter().any(|p| name.contains(p)))
            .map_or("other", |(id, _)| *id)
    };
    let mut counts = Vec::new();
    for id in FAMILIES.iter().map(|(id, _)| *id).chain(["other"]) {
        let count = entries.iter().filter(|(n, _)| family(n) == id).count();
        if count > 0 {
            counts.push((id, count));
        }
    }
    let seen = entries
        .iter()
        .filter(|(n, _)| family(n) == "view")
        .map(|(n, v)| format!("{n} {v}"))
        .collect();
    (counts, seen)
}

/// A convar we are willing to write for someone else's config: a plain name,
/// a one-line value, and nothing about cheats.
fn allowed(name: &str, value: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !name.to_ascii_lowercase().contains("cheat")
        && value.len() <= 64
        && !value.contains(['"', '{', '}', '\n', '\r'])
}

/// The `name "value"` pairs of a gameinfo.gi `ConVars` block.
pub fn parse_convars(text: &str) -> Vec<(String, String)> {
    let mut lines = text.lines();
    if !lines.any(|l| l.trim().eq_ignore_ascii_case("ConVars")) {
        return Vec::new();
    }
    let mut found: Vec<(String, String)> = Vec::new();
    let mut depth = 0i32;
    for line in lines {
        let code = line.split("//").next().unwrap_or("").trim();
        if depth == 1
            && let Some((name, rest)) = code.split_once(char::is_whitespace)
            && let Some(value) = rest
                .trim()
                .strip_prefix('"')
                .and_then(|v| v.split('"').next())
        {
            let name = name.trim_matches('"');
            found.retain(|(n, _)| n != name);
            found.push((name.to_string(), value.to_string()));
        }
        depth += code.matches('{').count() as i32 - code.matches('}').count() as i32;
        if depth <= 0 && code.contains('}') {
            break;
        }
    }
    found
}

/// What `config` changes compared with the player's own game file (without
/// our block, nor the one DMM leaves behind).
pub fn community_entries(config: &str, game: &str) -> Vec<(String, String)> {
    let mut ours = apply_convars(game, &[]).unwrap_or_else(|| game.to_string());
    if let (Some(a), Some(b)) = (
        ours.find("Deadlock Mod Manager · Performance BEGIN"),
        ours.find("Deadlock Mod Manager · Performance END"),
    ) && a < b
    {
        ours.replace_range(a..b, "");
    }
    let stock = parse_convars(&ours);
    parse_convars(config)
        .into_iter()
        .filter(|(n, v)| allowed(n, v) && !stock.iter().any(|(sn, sv)| sn == n && sv == v))
        .collect()
}

pub struct Tier {
    pub id: &'static str,
    pub label: &'static str,
    /// Added on top of every lighter tier.
    pub adds: &'static [(&'static str, &'static str)],
}

// Every key checked against Valve's convar dump (ValveResourceFormat
// SchemaExplorer, build 6899): present, not `gameinfo_cannot_override`, not
// `cheat`, value in range. Left out on purpose: anything that hides gameplay
// (small-object culling, low ragdoll limits that hide Doorman's ultimate,
// outlines, draw distance).
pub const TIERS: &[Tier] = &[
    Tier {
        id: "pretty",
        label: "Pretty",
        adds: &[
            ("engine_low_latency_sleep_after_client_tick", "true"),
            ("fps_max_ui", "120"),
        ],
    },
    Tier {
        id: "balanced",
        label: "Balanced",
        adds: &[
            ("r_depth_of_field", "0"),
            ("lb_csm_draw_translucent", "0"),
            ("r_light_flickering_enabled", "0"),
            ("r_world_wind_strength", "0"),
            ("panorama_disable_box_shadow", "1"),
        ],
    },
    Tier {
        id: "lean",
        label: "Lean",
        adds: &[
            ("r_ssao", "0"),
            ("lb_csm_draw_alpha_tested", "0"),
            ("r_grass_quality", "1"),
            ("r_particle_max_detail_level", "2"),
            ("r_character_decal_resolution", "512"),
            ("r_texture_budget_update_period", "0.5"),
        ],
    },
    Tier {
        id: "sweaty",
        label: "Sweaty",
        adds: &[
            ("lb_enable_shadow_casting", "0"),
            ("r_grass_quality", "0"),
            ("sc_clutter_enable", "0"),
            ("r_particle_max_detail_level", "1"),
            ("r_citadel_fog_quality", "0"),
            ("r_draw3dskybox", "0"),
            ("r_decals", "64"),
            ("r_ropetranslucent", "0"),
            ("fps_max_ui", "60"),
        ],
    },
    Tier {
        id: "potato",
        label: "Potato",
        adds: &[
            ("sparseshadowtree_enable_rendering", "0"),
            ("r_particle_max_detail_level", "0"),
            ("r_character_decal_resolution", "256"),
            ("r_citadel_antialiasing", "0"),
            ("r_physics_particle_op_spawn_scale", "0"),
            ("r_texturefilteringquality", "0"),
        ],
    },
];

/// Convars to write: the tier and all lighter ones (later values win), then
/// custom `name value` lines. Order kept, one entry per name.
pub fn entries(state: &CfgState) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut set = |name: &str, value: &str| match out.iter_mut().find(|(n, _)| n == name) {
        Some(entry) => entry.1 = value.to_string(),
        None => out.push((name.to_string(), value.to_string())),
    };
    if let Some(community) = &state.community {
        for (name, value) in &community.entries {
            // Also guards what comes from a friend's share file.
            if allowed(name, value) {
                set(name, value);
            }
        }
    } else if let Some(last) = state
        .preset
        .as_deref()
        .and_then(|id| TIERS.iter().position(|t| t.id == id))
    {
        for tier in &TIERS[..=last] {
            for (name, value) in tier.adds {
                set(name, value);
            }
        }
    }
    for line in &state.custom {
        if let Some((name, value)) = custom_pair(line) {
            set(&name, &value);
        }
    }
    out
}

/// Custom lines that `entries` leaves out, comments aside.
pub fn ignored(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .filter(|line| custom_pair(line).is_none())
        .collect()
}

/// The player's lines, then a friend's for the settings the player's do not set.
pub fn merge_custom(mine: &[String], theirs: &[String]) -> Vec<String> {
    let set: Vec<String> = mine
        .iter()
        .filter_map(|line| custom_pair(line))
        .map(|(name, _)| name)
        .collect();
    let added = theirs
        .iter()
        .filter(|line| custom_pair(line).is_some_and(|(name, _)| !set.contains(&name)));
    mine.iter().chain(added).cloned().collect()
}

/// One `name value` or `"name" "value"` custom line, only when both parts are
/// plain enough to write safely into `gameinfo.gi`. Quotes around anything
/// else, braces and newlines are refused.
fn custom_pair(line: &str) -> Option<(String, String)> {
    let line = line.trim().trim_end_matches(';').trim();
    if line.is_empty() || line.starts_with("//") {
        return None;
    }
    let (name, value) = if let Some(rest) = line.strip_prefix('"') {
        let (name, rest) = rest.split_once('"')?;
        if name.is_empty() {
            return None;
        }
        let rest = rest.trim_start();
        let value = rest.strip_prefix('"')?.strip_suffix('"')?;
        (name, value)
    } else {
        let (name, value) = line.split_once(char::is_whitespace)?;
        let value = value.trim();
        if name.contains('"') || value.contains('"') {
            return None;
        }
        (name, value)
    };
    if value.is_empty() || !allowed(name, value) {
        return None;
    }
    Some((name.to_string(), value.to_string()))
}

/// Name of a `"key" "value"` line, if that is what it is.
fn convar_name(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix('"')?;
    let (name, after) = rest.split_once('"')?;
    after.trim_start().starts_with('"').then_some(name)
}

/// Put `entries` into the `ConVars` block of `text`, removing what we wrote
/// before and restoring stock lines we had commented out. Empty `entries`
/// leaves the file as it was before us. None when there is no `ConVars` block,
/// or when our block has lost its end marker: what follows is not ours to drop.
pub fn apply_convars(text: &str, entries: &[(String, String)]) -> Option<String> {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let head = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case("ConVars"))?;
    let open = (head + 1..lines.len()).find(|&i| lines[i].trim().starts_with('{'))?;

    let mut out: Vec<String> = lines[..=open].iter().map(|l| l.to_string()).collect();
    let indent = "\t\t";
    if !entries.is_empty() {
        out.push(format!("{indent}{BEGIN}"));
        for (name, value) in entries {
            out.push(format!("{indent}\"{name}\"\t\t\"{value}\""));
        }
        out.push(format!("{indent}{END}"));
    }

    let mut depth = 1i32;
    let mut inside_ours = false;
    for line in &lines[open + 1..] {
        if depth <= 0 {
            // Past the end of ConVars: other sections stay as they are.
            out.push(line.to_string());
            continue;
        }
        let trimmed = line.trim();
        if trimmed == BEGIN && !inside_ours {
            inside_ours = true;
            continue;
        }
        if inside_ours {
            // We never write braces or a second start marker inside our block.
            if trimmed == BEGIN || trimmed.contains(['{', '}']) {
                return None;
            }
            inside_ours = trimmed != END;
            continue;
        }
        // Undo an earlier override, then decide again below.
        let restored;
        let line: &str = match trimmed.strip_prefix(ORIG.trim_start()) {
            Some(original) if depth == 1 => {
                let lead = &line[..line.len() - line.trim_start().len()];
                restored = format!("{lead}{original}");
                &restored
            }
            _ => line,
        };
        if depth == 1 && convar_name(line).is_some_and(|n| entries.iter().any(|(e, _)| e == n)) {
            let lead = &line[..line.len() - line.trim_start().len()];
            out.push(format!("{lead}{ORIG}{}", line.trim_start()));
        } else {
            out.push(line.to_string());
        }
        let code = line.split("//").next().unwrap_or("");
        depth += code.matches('{').count() as i32 - code.matches('}').count() as i32;
    }
    (!inside_ours).then(|| out.join(nl))
}

/// Write the state into `gameinfo.gi` and remove the block older versions put
/// in `autoexec.cfg`. Same safe writer as the addons mount.
pub fn write(game: &GamePaths, state: &CfgState) -> io::Result<bool> {
    crate::game::ensure_closed()?;
    write_checked(game, state)
}

/// `write` for a caller that already checked that Deadlock is closed.
pub fn write_checked(game: &GamePaths, state: &CfgState) -> io::Result<bool> {
    let path = game.gameinfo();
    let text = fs::read_to_string(&path)?;
    let updated = apply_convars(&text, &entries(state)).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "gameinfo.gi has no ConVars block, or our block in it lost its end marker: \
             verify the game files in Steam",
        )
    })?;
    remove_old_autoexec_block(game);
    if updated == text {
        return Ok(false);
    }
    let build = crate::game::steam_state(game).map(|s| s.build);
    crate::config::write_game_file(&path, &updated, build.as_deref())?;
    Ok(true)
}

/// True when the text has our convar block.
pub fn installed(text: &str) -> bool {
    text.lines().any(|line| line.trim() == BEGIN)
}

fn remove_old_autoexec_block(game: &GamePaths) {
    let path = game.cfg_dir().join("autoexec.cfg");
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    if !installed(&text) {
        return;
    }
    let mut inside = false;
    let mut kept = Vec::new();
    for line in text.lines() {
        match line.trim() {
            // No end marker before the next start: the player's lines may follow.
            BEGIN if inside => return,
            BEGIN => inside = true,
            END if inside => inside = false,
            _ if !inside => kept.push(line),
            _ => {}
        }
    }
    if inside {
        return;
    }
    let _ = crate::config::write_atomic(&path, (kept.join("\n") + "\n").as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    const GI: &str = "\"GameInfo\"\n{\n\tConVars\n\t{\n\t\t\"rate\"\n\t\t{\n\t\t\t\"min\"\t\"1\"\n\t\t}\n\t\t\"r_ssao\"\t\"1\"\n\t\t\"sv_minrate\"\t\"133120\"\n\t}\n\tOther\n\t{\n\t\t\"r_ssao\"\t\"1\"\n\t}\n}\n";

    fn tier(id: &str) -> CfgState {
        CfgState {
            preset: Some(id.into()),
            custom: vec![],
            community: None,
        }
    }

    #[test]
    fn old_autoexec_block_is_removed_through_a_temporary_file() {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        fs::create_dir_all(game.cfg_dir()).unwrap();
        let path = game.cfg_dir().join("autoexec.cfg");
        fs::write(
            &path,
            format!("bind x y\n{BEGIN}\nfps_max 0\n{END}\nbind z w\n"),
        )
        .unwrap();
        remove_old_autoexec_block(&game);
        assert_eq!(fs::read_to_string(&path).unwrap(), "bind x y\nbind z w\n");
        assert!(!game.cfg_dir().join("autoexec.cfg.tmp").exists());
    }

    #[test]
    fn a_block_without_its_end_marker_is_left_alone() {
        let e = entries(&tier("lean"));
        let on = apply_convars(GI, &e).unwrap();
        let cut = on.replace(END, "");
        assert_eq!(apply_convars(&cut, &e), None);
        assert_eq!(apply_convars(&cut, &[]), None);
        // A whole block after a cut one does not close the cut one.
        let twice = on.replacen(
            BEGIN,
            &format!("{BEGIN}\n\t\t\"mine\" \"1\"\n\t\t{BEGIN}"),
            1,
        );
        assert_eq!(apply_convars(&twice, &e), None);
        // Nor does a file that stops inside the block.
        assert_eq!(apply_convars(&on[..on.find(END).unwrap()], &e), None);

        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        fs::create_dir_all(game.cfg_dir()).unwrap();
        fs::write(game.gameinfo(), &cut).unwrap();
        assert!(write_checked(&game, &tier("lean")).is_err());
        assert_eq!(fs::read_to_string(game.gameinfo()).unwrap(), cut);

        let path = game.cfg_dir().join("autoexec.cfg");
        let autoexec = format!("bind x y\n{BEGIN}\nfps_max 0\nbind z w\n");
        fs::write(&path, &autoexec).unwrap();
        remove_old_autoexec_block(&game);
        assert_eq!(fs::read_to_string(&path).unwrap(), autoexec);
    }

    #[test]
    fn tiers_accumulate_and_later_values_win() {
        let e = entries(&tier("sweaty"));
        assert!(e.iter().any(|(n, v)| n == "r_depth_of_field" && v == "0"));
        assert!(e.iter().any(|(n, v)| n == "r_grass_quality" && v == "0"));
        assert_eq!(e.iter().filter(|(n, _)| n == "r_grass_quality").count(), 1);
        assert!(!e.iter().any(|(n, _)| n == "r_citadel_antialiasing"));
    }

    #[test]
    fn ignored_lines_are_the_unwritable_ones() {
        let lines = ["fps_max=240", "fps_max 240", "// note", ""].map(String::from);
        assert_eq!(ignored(&lines), ["fps_max=240"]);
    }

    #[test]
    fn merge_custom_keeps_mine_and_adds_new_names() {
        let mine = ["fps_max 240", "// mine"].map(String::from);
        let theirs = ["fps_max 60", "\"r_shadows\" \"0\"", "bad=1"].map(String::from);
        assert_eq!(
            merge_custom(&mine, &theirs),
            ["fps_max 240", "// mine", "\"r_shadows\" \"0\""]
        );
    }

    #[test]
    fn custom_lines_parse_and_override() {
        let state = CfgState {
            preset: Some("pretty".into()),
            custom: vec![
                "fps_max_ui 240".into(),
                "// note".into(),
                "bind x y z".into(),
                "\"r_ssao\" \"0\"".into(),
            ],
            community: None,
        };
        let e = entries(&state);
        assert!(e.contains(&("fps_max_ui".into(), "240".into())));
        assert!(e.contains(&("r_ssao".into(), "0".into())));
    }

    #[test]
    fn custom_lines_reject_quotes_braces_newlines_and_cheat_convars() {
        let bad = [
            "foo 1\"\n}\n\"x\"\t\"y",
            "foo \"1\"",
            "foo 1}",
            "foo {1",
            "foo bar\nsv_cheats 1",
            "foo bar\rbaz",
            "sv_cheats 1",
            "\"sv_cheats\" \"1\"",
            "r_cheat_enabled 1",
            "foo 12345678901234567890123456789012345678901234567890123456789012345",
        ];
        for line in bad {
            let state = CfgState {
                custom: vec![line.into()],
                ..Default::default()
            };
            let e = entries(&state);
            assert!(e.is_empty(), "{line:?} reached convars: {e:?}");
            let on = apply_convars(GI, &e).unwrap();
            assert_eq!(on, GI, "{line:?} changed gameinfo.gi");
        }
    }

    #[test]
    fn community_entries_with_injection_never_reach_convars() {
        let state = CfgState {
            community: Some(Community {
                id: "x".into(),
                entries: vec![
                    ("foo".into(), "1\"\n}\nsv_cheats 1".into()),
                    ("sv_cheats".into(), "1".into()),
                    ("bad name".into(), "1".into()),
                    ("ok".into(), "1".into()),
                ],
            }),
            ..Default::default()
        };
        assert_eq!(entries(&state), vec![("ok".to_string(), "1".to_string())]);
    }

    #[test]
    fn apply_overrides_and_restores_stock_lines() {
        let e = entries(&tier("lean"));
        let on = apply_convars(GI, &e).unwrap();
        assert!(installed(&on));
        assert!(on.contains("// cursed-apple-mod-orig: \"r_ssao\"\t\"1\""));
        // Nested "rate" block and other sections untouched.
        assert!(on.contains("\t\t\t\"min\"\t\"1\""));
        assert!(on.contains("\tOther\n\t{\n\t\t\"r_ssao\"\t\"1\""));
        // Re-applying is stable, turning off gives back the original.
        assert_eq!(apply_convars(&on, &e).unwrap(), on);
        assert_eq!(apply_convars(&on, &[]).unwrap(), GI);
    }

    #[test]
    fn switching_tier_keeps_one_block() {
        let on = apply_convars(GI, &entries(&tier("potato"))).unwrap();
        let down = apply_convars(&on, &entries(&tier("pretty"))).unwrap();
        assert_eq!(down.matches(BEGIN).count(), 1);
        assert!(
            down.contains("\t\t\"r_ssao\"\t\"1\""),
            "stock line restored: {down}"
        );
    }

    #[test]
    fn crlf_preserved_and_no_convars_is_none() {
        let crlf = GI.replace('\n', "\r\n");
        let on = apply_convars(&crlf, &entries(&tier("pretty"))).unwrap();
        assert!(!on.replace("\r\n", "").contains('\n'));
        assert!(apply_convars("\"GameInfo\"\n{\n}\n", &[]).is_none());
    }

    #[test]
    fn tier_values_are_plain() {
        for t in TIERS {
            for (name, value) in t.adds {
                assert!(
                    name.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                );
                assert!(!value.is_empty() && !value.contains('"'));
                assert_ne!(*name, "sv_cheats");
            }
        }
    }

    #[test]
    fn settings_are_explained_by_family() {
        let list: Vec<(String, String)> = ["r_farz", "lb_enable_shadow_casting", "r_ssao", "zzz"]
            .iter()
            .map(|n| (n.to_string(), "0".to_string()))
            .collect();
        let (counts, seen) = explain(&list);
        assert_eq!(
            counts,
            [("view", 1), ("shadows", 1), ("effects", 1), ("other", 1)]
        );
        assert_eq!(seen, ["r_farz 0"]);
    }

    #[test]
    fn community_config_keeps_only_safe_changes() {
        let config = "x\nConVars\n{\n  r_ssao   \"0\"  // note\n  \"sv_minrate\" \"133120\"\n  sv_cheats \"1\"\n  // r_off \"1\"\n  \"rate\"\n  {\n    \"min\" \"1\"\n  }\n}\nOther\n{\n  r_other \"1\"\n}\n";
        let found = community_entries(config, GI);
        assert_eq!(found, [("r_ssao".to_string(), "0".to_string())]);
        let state = CfgState {
            community: Some(Community {
                id: "x".into(),
                entries: vec![("a b".into(), "1".into()), ("r_ssao".into(), "0".into())],
            }),
            ..Default::default()
        };
        assert_eq!(entries(&state), found);
    }

    #[test]
    #[ignore = "needs a Deadlock install"]
    fn real() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let text = fs::read_to_string(game.gameinfo()).unwrap();
        let on = apply_convars(&text, &entries(&tier("potato"))).expect("no ConVars block");
        assert_eq!(
            apply_convars(&on, &[]).unwrap(),
            apply_convars(&text, &[]).unwrap()
        );
    }
}
