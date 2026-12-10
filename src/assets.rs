//! Deadlock fonts and hero portraits, read from the player's install at launch
//! (never shipped).
//!
//! Fonts sit as plain files in `game/citadel/panorama/fonts/`. Hero cards are
//! uncompressed BGRA textures in `pak01_dir.vpk`, named by codename.

use std::collections::HashMap;
use std::path::PathBuf;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

use crate::game::GamePaths;
use crate::vpk::{self, VpkEntry};

/// The files the theme uses: Reaver (titles and text), VALVE Pulp (labels).
const FONTS: &[&str] = &[
    "reaver-regular.otf",
    "reaver-semibold.otf",
    "reaver-bold.otf",
    "valvepulp-bold.ttf",
];

const CARDS: &str = "panorama/images/heroes";
/// `VTEX_FORMAT_BGRA8888`.
const BGRA: u8 = 28;
/// Twice the size shown in the library, for HiDPI screens.
const THUMB: (u32, u32) = (60, 84);

pub fn font_files(game: &GamePaths) -> Vec<PathBuf> {
    let dir = game.citadel().join("panorama").join("fonts");
    FONTS
        .iter()
        .map(|name| dir.join(name))
        .filter(|path| path.is_file())
        .collect()
}

/// Register the game fonts with Slint. Returns how many files loaded; 0 means
/// the theme falls back to the system font, with no error.
pub fn register_fonts(game: &GamePaths) -> usize {
    let files = font_files(game);
    if files.is_empty() {
        return 0;
    }
    let mut collection = slint::fontique_012::shared_collection();
    files
        .iter()
        .filter_map(|path| std::fs::read(path).ok())
        .map(|bytes| slint::fontique_012::fontique::Blob::new(std::sync::Arc::new(bytes)))
        .filter(|blob| !collection.register_fonts(blob.clone(), None).is_empty())
        .count()
}

/// Portraits for one game folder: the card list is read once, each hero
/// decoded once. Reset it when the folder changes.
#[derive(Default)]
pub struct Portraits {
    index: Option<(Vec<VpkEntry>, u64)>,
    cache: HashMap<String, Image>,
}

impl Portraits {
    /// The hero's card, or an empty image (the UI then keeps just the name).
    pub fn get(&mut self, game: &GamePaths, hero: &str) -> Image {
        let key = hero_key(hero);
        if key.is_empty() {
            return Image::default();
        }
        if let Some(found) = self.cache.get(&key) {
            return found.clone();
        }
        let image = self.load(game, &key).unwrap_or_default();
        self.cache.insert(key, image.clone());
        image
    }

    fn load(&mut self, game: &GamePaths, key: &str) -> Option<Image> {
        let pak = game.pak01();
        let (entries, data_start) = self.index.get_or_insert_with(|| {
            vpk::read_dir_where(&pak, |dir| dir == CARDS).unwrap_or_default()
        });
        let wanted = format!("{CARDS}/{}_card_psd.vtex_c", card_name(key));
        let entry = entries.iter().find(|e| e.path == wanted)?;
        decode_card(&vpk::read_file(&pak, *data_start, entry).ok()?)
    }
}

/// Card files use older codenames than the hero names. Maps both the display
/// name and the game's `hero_*` codename; anything else is already right.
fn card_name(key: &str) -> &str {
    match key {
        "abrams" | "atlas" => "bull",
        "apollo" => "fencer",
        "billy" => "punkgoat",
        "calico" => "nano",
        "celeste" => "unicorn",
        "deadman_danny" => "deadpack",
        "dynamo" => "sumo",
        "graves" => "necro",
        "grey_talon" | "orion" => "archer",
        "holliday" => "astro",
        "infernus" => "inferno",
        "ivy" => "tengu",
        "lady_geist" | "ghost" => "spectre",
        "mcginnis" | "forge" => "engineer",
        "mina" => "vampirebat",
        "mo_krill" | "krill" => "digger",
        "nurse_harrow" => "nurse",
        "paige" => "bookworm",
        "paradox" => "chrono",
        "pocket" => "synth",
        "rat_king" => "ratking",
        "raven" => "operative",
        "rem" => "familiar",
        "seven" => "gigawatt",
        "silver" => "werewolf",
        "sinclair" => "magician",
        "solomon" => "chessmaster",
        "the_doorman" => "doorman",
        "venator" => "priest",
        "victor" => "frank",
        "vindicta" => "hornet",
        "violet" => "artist",
        "vyper" | "viper" => "kali",
        other => other,
    }
}

/// Lowercase folder-style hero name: `The Seven` → `the_seven`.
pub fn hero_key(hero: &str) -> String {
    hero.trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

/// Largest mip of an uncompressed BGRA `.vtex_c`, shrunk to a thumbnail.
fn decode_card(bytes: &[u8]) -> Option<Image> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    // Resource header: size of the metadata, then a table of named blocks.
    let header = u32_at(0)? as usize;
    let mut at = 8 + u32_at(8)? as usize;
    let mut data = None;
    for _ in 0..u32_at(12)?.min(16) {
        if bytes.get(at..at + 4)? == b"DATA" {
            data = Some(at + 4 + u32_at(at + 4)? as usize);
        }
        at += 12;
    }
    let data = data?;
    let (width, height) = (u16_at(data + 20)? as usize, u16_at(data + 22)? as usize);
    let (format, mips) = (*bytes.get(data + 26)?, *bytes.get(data + 27)?);
    if format != BGRA || !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
        return None;
    }
    // Mips are stored smallest first. An exact size match also rules out
    // compressed mips, which we do not read.
    let expected: usize = (0..mips.min(16))
        .map(|i| (width >> i).max(1) * (height >> i).max(1) * 4)
        .sum();
    if bytes.len().checked_sub(header)? != expected {
        return None;
    }
    let mut pixels = bytes
        .get(bytes.len().checked_sub(width * height * 4)?..)?
        .to_vec();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let full = image::RgbaImage::from_raw(width as u32, height as u32, pixels)?;
    let small = image::imageops::thumbnail(&full, THUMB.0, THUMB.1);
    Some(Image::from_rgba8(
        SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(small.as_raw(), THUMB.0, THUMB.1),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal BGRA `.vtex_c`: header, one DATA block, mips smallest first.
    fn vtex(width: u16, height: u16, format: u8) -> Vec<u8> {
        let mut out = vec![0u8; 68];
        out[0..4].copy_from_slice(&68u32.to_le_bytes());
        out[8..12].copy_from_slice(&8u32.to_le_bytes());
        out[12..16].copy_from_slice(&1u32.to_le_bytes());
        out[16..20].copy_from_slice(b"DATA");
        out[20..24].copy_from_slice(&8u32.to_le_bytes());
        out[48..50].copy_from_slice(&width.to_le_bytes());
        out[50..52].copy_from_slice(&height.to_le_bytes());
        out[54] = format;
        out[55] = 2;
        let small = (width / 2).max(1) as usize * (height / 2).max(1) as usize;
        out.extend([0u8; 4].repeat(small));
        // Blue in BGRA.
        out.extend([255u8, 0, 0, 255].repeat(width as usize * height as usize));
        out
    }

    fn fake_game(files: &[(&str, &[u8])]) -> (tempfile::TempDir, GamePaths) {
        let tmp = tempfile::tempdir().unwrap();
        let citadel = tmp.path().join("game/citadel");
        std::fs::create_dir_all(&citadel).unwrap();
        std::fs::write(citadel.join("gameinfo.gi"), "// fake").unwrap();
        std::fs::write(citadel.join("pak01_dir.vpk"), vpk::synthetic(files)).unwrap();
        let game = crate::game::validate(tmp.path()).unwrap();
        (tmp, game)
    }

    #[test]
    fn finds_only_present_fonts() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Deadlock");
        let fonts = root.join("game/citadel/panorama/fonts");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(root.join("game/citadel/gameinfo.gi"), "").unwrap();
        std::fs::write(fonts.join("reaver-bold.otf"), b"x").unwrap();
        let game = crate::game::validate(&root).unwrap();
        assert_eq!(font_files(&game), vec![fonts.join("reaver-bold.otf")]);
    }

    #[test]
    fn decodes_bgra_and_rejects_the_rest() {
        let image = decode_card(&vtex(28, 38, BGRA)).unwrap();
        let pixels = image.to_rgba8().unwrap();
        let first = pixels.as_slice()[0];
        assert_eq!((first.r, first.g, first.b), (0, 0, 255));
        assert!(decode_card(&vtex(28, 38, 20)).is_none());
        let mut cut = vtex(28, 38, BGRA);
        cut.pop();
        assert!(decode_card(&cut).is_none());
        assert!(decode_card(b"junk").is_none());
    }

    #[test]
    fn finds_card_by_codename() {
        let card = vtex(28, 38, BGRA);
        let (_tmp, game) = fake_game(&[("panorama/images/heroes/bull_card_psd.vtex_c", &card)]);
        let mut portraits = Portraits::default();
        for name in ["abrams", "atlas", "Abrams", "bull"] {
            assert_eq!(portraits.get(&game, name).size().width, THUMB.0, "{name}");
        }
        assert_eq!(portraits.get(&game, "haze").size().width, 0);
    }

    #[test]
    #[ignore = "needs a Deadlock install"]
    fn real() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let mut portraits = Portraits::default();
        // Hero names as GameBanana lists them.
        let missing: Vec<&str> = "Abrams,Apollo,Baba,Bebop,Billy,Calico,Celeste,Deadman Danny,Doorman,Drifter,Dynamo,Graves,Grey Talon,Haze,Holliday,Infernus,Ivy,Kelvin,Lady Geist,Lash,McGinnis,Mina,Mirage,Mo & Krill,Nurse Harrow,Paige,Paradox,Pocket,Rat King,Rem,Seven,Shiv,Silver,Sinclair,Solomon,Venator,Victor,Vindicta,Violet,Viscous,Vyper,Warden,Wraith,Yamato"
            .split(',')
            .filter(|name| portraits.get(&game, name).size().width == 0)
            .collect();
        assert!(missing.is_empty(), "no card for {missing:?}");
    }

    #[test]
    fn hero_key_normalises_names() {
        assert_eq!(hero_key("The Seven"), "the_seven");
        assert_eq!(hero_key("  Lady Geist "), "lady_geist");
        assert_eq!(hero_key(""), "");
    }
}
