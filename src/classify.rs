//! Mod kind and hero, from GameBanana category names or VPK paths.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Skin,
    Audio,
    Ui,
    Qol,
    Model,
    Map,
    Other,
}

/// Root GameBanana categories deliberately left unmapped (none today).
#[cfg_attr(not(test), allow(dead_code))]
pub const UNMAPPED: &[&str] = &[];

/// Root category name → kind. Unknown names are left to path classification.
pub fn kind_from_category(name: &str) -> Option<Kind> {
    let name = name.trim();
    Some(match name.to_ascii_lowercase().as_str() {
        "skins" | "animations" => Kind::Skin,
        "model replacement" => Kind::Model,
        "hud" => Kind::Ui,
        "maps" => Kind::Map,
        "gameplay modifications" | "quality of life/fixes" => Kind::Qol,
        "other/misc" => Kind::Other,
        _ => return None,
    })
}

/// A hero's model is a skin: it must follow the one-skin-per-hero rule.
pub fn kind_with_hero(kind: Kind, hero: Option<&str>) -> Kind {
    if kind == Kind::Model && hero.is_some() {
        Kind::Skin
    } else {
        kind
    }
}

/// Kind of a mod from the majority of its files.
pub fn kind_from_paths(paths: &[String]) -> Kind {
    let mut counts = [0usize; 5];
    for path in paths {
        let index = match kind_of_path(path) {
            Kind::Skin => 0,
            Kind::Audio => 1,
            Kind::Ui => 2,
            Kind::Map => 3,
            _ => 4,
        };
        counts[index] += 1;
    }
    let mut best = 4; // Other wins only when nothing else was seen
    for index in 0..4 {
        if counts[index] > counts[best] {
            best = index;
        }
    }
    [Kind::Skin, Kind::Audio, Kind::Ui, Kind::Map, Kind::Other][best]
}

fn kind_of_path(path: &str) -> Kind {
    let path = path.replace('\\', "/");
    let path = path.trim_start_matches('/');
    if path.starts_with("models/") || path.starts_with("materials/") {
        Kind::Skin
    } else if path.starts_with("sounds/") || path.starts_with("soundevents/") {
        Kind::Audio
    } else if path.starts_with("panorama/") {
        Kind::Ui
    } else if path.starts_with("maps/") {
        Kind::Map
    } else {
        Kind::Other
    }
}

/// Every hero, by the name `canonical_hero` gives, in alphabetical order.
pub const HEROES: &[&str] = &[
    "abrams",
    "apollo",
    "baba",
    "bebop",
    "billy",
    "calico",
    "celeste",
    "deadman danny",
    "doorman",
    "drifter",
    "dynamo",
    "graves",
    "grey talon",
    "haze",
    "holliday",
    "infernus",
    "ivy",
    "kelvin",
    "lady geist",
    "lash",
    "mcginnis",
    "mina",
    "mirage",
    "mo & krill",
    "nurse harrow",
    "paige",
    "paradox",
    "pocket",
    "rat king",
    "rem",
    "seven",
    "shiv",
    "silver",
    "sinclair",
    "solomon",
    "venator",
    "victor",
    "vindicta",
    "violet",
    "viscous",
    "vyper",
    "warden",
    "wraith",
    "yamato",
];

/// Heroes only in the Hero Labs test mode, not in regular matches: kept out
/// of the hero pickers, their mods count as "No hero".
pub fn lab_hero(name: &str) -> bool {
    let name = name.trim().to_ascii_lowercase();
    matches!(name.as_str(), "raven" | "operative" | "hero_operative")
}

/// The one name a hero is stored under (as GameBanana writes it, lowercased),
/// from a display name or any of the game's codenames and model folders.
/// `None` when unknown.
pub fn canonical_hero(name: &str) -> Option<&'static str> {
    let mut key = crate::assets::hero_key(name);
    // Reworked models live in `hornet_v3`-style folders.
    if let Some((base, version)) = key.rsplit_once("_v")
        && !version.is_empty()
        && version.bytes().all(|b| b.is_ascii_digit())
    {
        key.truncate(base.len());
    }
    Some(match key.as_str() {
        "abrams" | "atlas" | "atlas_detective" | "bull" => "abrams",
        "apollo" | "fencer" => "apollo",
        "baba" => "baba",
        "bebop" => "bebop",
        "billy" | "punkgoat" => "billy",
        "calico" | "nano" => "calico",
        "celeste" | "unicorn" => "celeste",
        "deadman_danny" | "deadpack" => "deadman danny",
        "doorman" | "the_doorman" => "doorman",
        "drifter" => "drifter",
        "dynamo" | "prof_dynamo" | "sumo" => "dynamo",
        "graves" | "necro" => "graves",
        "grey_talon" | "orion" | "archer" => "grey talon",
        "haze" => "haze",
        "holliday" | "astro" => "holliday",
        "infernus" | "inferno" => "infernus",
        "ivy" | "tengu" => "ivy",
        "kelvin" => "kelvin",
        "lady_geist" | "geist" | "ghost" | "spectre" => "lady geist",
        "lash" => "lash",
        "mcginnis" | "forge" | "engineer" => "mcginnis",
        "mina" | "vampirebat" => "mina",
        "mirage" => "mirage",
        "mo_krill" | "krill" | "digger" => "mo & krill",
        "nurse_harrow" | "nurse" => "nurse harrow",
        "paige" | "bookworm" => "paige",
        "paradox" | "chrono" => "paradox",
        "pocket" | "synth" => "pocket",
        "rat_king" | "ratking" => "rat king",
        "rem" | "familiar" => "rem",
        "seven" | "gigawatt" | "gigawatt_prisoner" => "seven",
        "shiv" | "shiv_ult" => "shiv",
        "silver" | "werewolf" => "silver",
        "sinclair" | "magician" => "sinclair",
        "solomon" | "chessmaster" => "solomon",
        "venator" | "priest" => "venator",
        "victor" | "frank" => "victor",
        "vindicta" | "hornet" => "vindicta",
        "violet" | "artist" => "violet",
        "viscous" => "viscous",
        "vyper" | "viper" | "kali" => "vyper",
        "warden" => "warden",
        "wraith" => "wraith",
        "yamato" => "yamato",
        _ => return None,
    })
}

/// Hero folder under `models/heroes/` or `models/heroes_staging/`, for skins.
pub fn hero_from_paths(paths: &[String]) -> Option<String> {
    if kind_from_paths(paths) != Kind::Skin {
        return None;
    }
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    for path in paths {
        let path = path.replace('\\', "/");
        let segments: Vec<&str> = path.split('/').collect();
        for window in segments.windows(3) {
            if window[0] == "models"
                && matches!(window[1], "heroes" | "heroes_staging" | "heroes_wip")
                && let Some(hero) = canonical_hero(window[2])
            {
                *counts.entry(hero.to_string()).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(hero, _)| hero)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn model_replacement_is_model() {
        assert_eq!(kind_from_category("Model Replacement"), Some(Kind::Model));
        assert_eq!(kind_from_category("Skins"), Some(Kind::Skin));
        let old: Kind = serde_json::from_str("\"skin\"").unwrap();
        assert_eq!(old, Kind::Skin);
        assert_eq!(serde_json::to_string(&Kind::Model).unwrap(), "\"model\"");
    }

    #[test]
    fn skin_with_hero() {
        let p = paths(&[
            "models/heroes/haze/haze.vmdl_c",
            "materials/models/heroes/haze/haze_color.vmat_c",
        ]);
        assert_eq!(kind_from_paths(&p), Kind::Skin);
        assert_eq!(hero_from_paths(&p), Some("haze".to_string()));
    }

    #[test]
    fn heroes_staging_counts() {
        let p = paths(&[
            "models/heroes_staging/bebop/body.vmdl_c",
            "materials/models/heroes_staging/bebop/body.vmat_c",
        ]);
        assert_eq!(kind_from_paths(&p), Kind::Skin);
        assert_eq!(hero_from_paths(&p), Some("bebop".to_string()));
    }

    #[test]
    fn audio_majority() {
        let p = paths(&[
            "sounds/a.vsnd_c",
            "soundevents/b.vsndevts_c",
            "models/x.vmdl_c",
        ]);
        assert_eq!(kind_from_paths(&p), Kind::Audio);
    }

    #[test]
    fn panorama_is_ui() {
        let p = paths(&["panorama/hud/x.vxml_c", "panorama/layout/y.vxml_c"]);
        assert_eq!(kind_from_paths(&p), Kind::Ui);
    }

    #[test]
    fn maps_are_map() {
        let p = paths(&["maps/dl_street.vmap_c", "maps/prefabs/x.vmap_c"]);
        assert_eq!(kind_from_paths(&p), Kind::Map);
    }

    #[test]
    fn other_fallback() {
        assert_eq!(kind_from_paths(&paths(&["readme.txt"])), Kind::Other);
        assert_eq!(kind_from_paths(&[]), Kind::Other);
    }

    #[test]
    fn hero_none_for_non_skin() {
        let p = paths(&[
            "sounds/a.vsnd_c",
            "sounds/b.vsnd_c",
            "models/heroes/haze/haze.vmdl_c",
        ]);
        assert_eq!(kind_from_paths(&p), Kind::Audio);
        assert_eq!(hero_from_paths(&p), None);
    }

    #[test]
    fn hero_none_without_hero_folder() {
        let p = paths(&["models/props/chair.vmdl_c", "materials/props/chair.vmat_c"]);
        assert_eq!(kind_from_paths(&p), Kind::Skin);
        assert_eq!(hero_from_paths(&p), None);
    }

    #[test]
    fn categories_map_to_kinds() {
        assert_eq!(kind_from_category("Skins"), Some(Kind::Skin));
        assert_eq!(kind_from_category("  hud "), Some(Kind::Ui));
        assert_eq!(kind_from_category("Maps"), Some(Kind::Map));
        assert_eq!(kind_from_category("Quality of Life/Fixes"), Some(Kind::Qol));
        assert_eq!(kind_from_category("Model Replacement"), Some(Kind::Model));
        assert_eq!(kind_from_category("Animations"), Some(Kind::Skin));
        assert_eq!(
            kind_from_category("Gameplay Modifications"),
            Some(Kind::Qol)
        );
        assert_eq!(kind_from_category("Other/Misc"), Some(Kind::Other));
        assert_eq!(kind_from_category("Something Else"), None);
    }

    #[test]
    fn every_fixture_category_mapped() {
        let raw = include_str!("../tests/fixtures/categories.json");
        let list: Vec<serde_json::Value> = serde_json::from_str(raw).unwrap();
        assert!(!list.is_empty());
        for category in &list {
            let name = category["_sName"].as_str().unwrap();
            if UNMAPPED.contains(&name) {
                continue;
            }
            assert!(
                kind_from_category(name).is_some(),
                "unmapped category: {name}"
            );
        }
    }

    #[test]
    fn kinds_serialize_lowercase() {
        assert_eq!(serde_json::to_string(&Kind::Skin).unwrap(), "\"skin\"");
        assert_eq!(serde_json::to_string(&Kind::Ui).unwrap(), "\"ui\"");
        assert_eq!(serde_json::to_string(&Kind::Qol).unwrap(), "\"qol\"");
        assert_eq!(serde_json::from_str::<Kind>("\"map\"").unwrap(), Kind::Map);
    }

    #[test]
    fn one_name_per_hero() {
        for name in ["atlas_detective_v2", "Abrams", "bull"] {
            assert_eq!(canonical_hero(name), Some("abrams"), "{name}");
        }
        assert_eq!(canonical_hero("Mo & Krill"), Some("mo & krill"));
        assert_eq!(canonical_hero("hornet_v3"), Some("vindicta"));
        assert_eq!(canonical_hero("_prefabs"), None);
        assert!(lab_hero(" Raven") && lab_hero("operative") && !lab_hero("venator"));
        for hero in HEROES {
            assert_eq!(canonical_hero(hero), Some(*hero));
        }
        let paths = vec!["models/heroes_wip/geist/geist.vmdl_c".to_string()];
        assert_eq!(hero_from_paths(&paths).as_deref(), Some("lady geist"));
    }
}
