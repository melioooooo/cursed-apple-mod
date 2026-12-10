//! Deadlock fonts and hero portraits, read from the player's install at launch
//! (never shipped).
//!
//! Fonts sit as plain files in `game/citadel/panorama/fonts/`. Hero cards are
//! uncompressed BGRA textures in `pak01_dir.vpk`, named by codename.

use std::collections::HashMap;
use std::path::PathBuf;

use image::imageops::FilterType;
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
/// The brand's hanging city and logo: our own artwork, embedded in the app.
const CITY: &[u8] = include_bytes!("../ui/brand/city.jpg");
const SYMBOL: &[u8] = include_bytes!("../ui/brand/symbol.png");
const WORDMARK: &[u8] = include_bytes!("../ui/brand/wordmark.png");
const BRASS: [u8; 3] = [201, 164, 92];
const INK: [u8; 3] = [236, 227, 204];
/// How much of the artwork's light is kept behind the interface.
const DIM: u16 = 55;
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

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

fn pixels(image: &image::RgbaImage) -> Pixels {
    Pixels::clone_from_slice(image.as_raw(), image.width(), image.height())
}

pub type Rgb = SharedPixelBuffer<slint::Rgb8Pixel>;

fn rgb(image: &image::RgbImage) -> Rgb {
    Rgb::clone_from_slice(image.as_raw(), image.width(), image.height())
}

/// The backdrop for a `width`×`height` window: (sharp, blurred). The software
/// renderer scales with no smoothing, so we resample here, to the exact size.
/// Anchored at the top: the city hangs from the ceiling.
pub fn backdrop(width: u32, height: u32) -> Option<(Rgb, Rgb)> {
    let (width, height) = (width.clamp(64, 3840), height.clamp(64, 2160));
    let city = image::load_from_memory(CITY).ok()?.to_rgb8();
    let scale = (width as f32 / city.width() as f32).max(height as f32 / city.height() as f32);
    let crop_w = ((width as f32 / scale) as u32).min(city.width());
    let crop_h = ((height as f32 / scale) as u32).min(city.height());
    let left = (city.width() - crop_w) / 2;
    let crop = image::imageops::crop_imm(&city, left, 0, crop_w, crop_h).to_image();
    let mut sharp = image::imageops::resize(&crop, width, height, FilterType::CatmullRom);
    for channel in sharp.iter_mut() {
        *channel = (u16::from(*channel) * DIM / 100) as u8;
    }
    // Half size is plenty for a blur, and cheap to draw.
    let small = image::imageops::thumbnail(&sharp, width / 8, height / 8);
    let soft = image::imageops::blur(&small, 3.0);
    let soft = image::imageops::resize(&soft, width / 2, height / 2, FilterType::Triangle);
    Some((rgb(&sharp), rgb(&soft)))
}

/// The symbol and wordmark drawn at their exact on-screen height, one flat
/// colour each so edges stay clean.
pub fn logo(symbol_height: u32, wordmark_height: u32) -> (Image, Image) {
    let draw = |bytes: &[u8], height: u32, color: [u8; 3]| {
        let source = image::load_from_memory(bytes).ok()?.to_rgba8();
        let width = (source.width() * height).div_ceil(source.height().max(1));
        let mut out = image::imageops::resize(&source, width, height, FilterType::Lanczos3);
        for pixel in out.pixels_mut() {
            pixel.0[..3].copy_from_slice(&color);
        }
        Some(Image::from_rgba8(pixels(&out)))
    };
    (
        draw(SYMBOL, symbol_height, BRASS).unwrap_or_default(),
        draw(WORDMARK, wordmark_height, INK).unwrap_or_default(),
    )
}

/// A hero card shrunk to a thumbnail.
fn decode_card(bytes: &[u8]) -> Option<Image> {
    let full = decode_bgra(bytes, 1024)?;
    let small = image::imageops::thumbnail(&full, THUMB.0, THUMB.1);
    Some(Image::from_rgba8(pixels(&small)))
}

/// The largest mip no wider than `max_width` of an uncompressed BGRA `.vtex_c`.
fn decode_bgra(bytes: &[u8], max_width: usize) -> Option<image::RgbaImage> {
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
    if format != BGRA || !(1..=8192).contains(&width) || !(1..=8192).contains(&height) {
        return None;
    }
    // Mips are stored smallest first. An exact size match also rules out
    // compressed mips, which we do not read.
    let mips = usize::from(mips.clamp(1, 16));
    let size = |i: usize| ((width >> i).max(1), (height >> i).max(1));
    let bytes_of = |i: usize| size(i).0 * size(i).1 * 4;
    let expected: usize = (0..mips).map(bytes_of).sum();
    if bytes.len().checked_sub(header)? != expected {
        return None;
    }
    // Big artwork often ships a single mip: keep every n-th pixel then.
    let mip = (0..mips)
        .find(|&i| size(i).0 <= max_width)
        .unwrap_or(mips - 1);
    let (width, height) = size(mip);
    let end = bytes.len() - (0..mip).map(bytes_of).sum::<usize>();
    let source = bytes.get(end - bytes_of(mip)..end)?;
    let step = width.div_ceil(max_width);
    let (out_width, out_height) = (width.div_ceil(step), height.div_ceil(step));
    let mut data = Vec::with_capacity(out_width * out_height * 4);
    for row in source.chunks_exact(width * 4).step_by(step) {
        for [b, g, r, a] in row.as_chunks::<4>().0.iter().step_by(step) {
            data.extend([*r, *g, *b, *a]);
        }
    }
    image::RgbaImage::from_raw(out_width as u32, out_height as u32, data)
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
    fn brand_art_is_drawn_at_the_asked_size() {
        let (sharp, soft) = backdrop(1920, 1040).unwrap();
        assert_eq!((sharp.width(), sharp.height()), (1920, 1040));
        assert_eq!((soft.width(), soft.height()), (960, 520));
        let (symbol, wordmark) = logo(62, 24);
        assert_eq!((symbol.size().height, wordmark.size().height), (62, 24));
    }

    #[test]
    fn picks_a_smaller_mip() {
        let art = decode_bgra(&vtex(28, 38, BGRA), 20).unwrap();
        assert_eq!((art.width(), art.height()), (14, 19));
        // No mip small enough: the smallest one is thinned out.
        let thinned = decode_bgra(&vtex(28, 38, BGRA), 7).unwrap();
        assert_eq!((thinned.width(), thinned.height()), (7, 10));
        assert_eq!(thinned.get_pixel(0, 0).0[3], 0);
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
