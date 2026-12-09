//! Deadlock fonts and hero portraits, read from the player's install at launch
//! (never shipped).
//!
//! Fonts sit as plain files in `game/citadel/panorama/fonts/`. Hero art lives
//! in `pak01_dir.vpk`; a `.vtex_c` is only used when its data block embeds a
//! PNG or JPEG, which is what the panorama cards do.

use std::path::PathBuf;

use slint::Image;

use crate::game::GamePaths;
use crate::vpk;

/// The files the theme uses: Reaver (titles and text), VALVE Pulp (labels).
const FONTS: &[&str] = &[
    "reaver-regular.otf",
    "reaver-semibold.otf",
    "reaver-bold.otf",
    "valvepulp-bold.ttf",
];

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG: &[u8] = b"\xff\xd8\xff";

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

/// Hero portrait from `pak01_dir.vpk`, or `None` when the hero art is not an
/// embedded PNG/JPEG (the UI then keeps the hero name).
pub fn portrait(game: &GamePaths, hero: &str) -> Option<Image> {
    let hero = hero_key(hero);
    if hero.is_empty() {
        return None;
    }
    let pak = game.pak01();
    let (entries, data_start) = vpk::read_dir(&pak).ok()?;
    let entry = entries
        .iter()
        .filter_map(|entry| score(&entry.path, &hero).map(|score| (score, entry)))
        .max_by_key(|(score, entry)| (*score, std::cmp::Reverse(entry.path.len())))
        .map(|(_, entry)| entry)?;
    let bytes = vpk::read_file(&pak, data_start, entry).ok()?;
    decode_portrait(embedded_image(&bytes)?)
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

/// How likely a VPK path is the hero's card; `None` when it is not for `hero`.
fn score(path: &str, hero: &str) -> Option<i32> {
    let lower = path.to_ascii_lowercase();
    if !lower.contains("panorama/images/heroes/") {
        return None;
    }
    let file = lower.rsplit('/').next()?;
    let stem = file.split('.').next()?;
    let prefix = |sep: char| stem.starts_with(&format!("{hero}{sep}"));
    let named = prefix('_') || prefix('-') || stem.split(['_', '-']).any(|token| token == hero);
    if !named {
        return None;
    }
    let mut score = 0;
    if prefix('_') || prefix('-') {
        score += 3;
    }
    if stem.contains("card") {
        score += 4;
    }
    if stem.contains("portrait") || stem.contains("hero") {
        score += 2;
    }
    if lower.contains(&format!("/{hero}/")) {
        score += 2;
    }
    if !lower.ends_with(".vtex_c") {
        score += 1;
    }
    Some(score)
}

/// First embedded PNG or JPEG payload, if any.
fn embedded_image(bytes: &[u8]) -> Option<&[u8]> {
    let png = bytes.windows(PNG.len()).position(|w| w == PNG);
    let jpeg = bytes.windows(JPEG.len()).position(|w| w == JPEG);
    let start = match (png, jpeg) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => return None,
    };
    Some(&bytes[start..])
}

fn decode_portrait(bytes: &[u8]) -> Option<Image> {
    let buffer = crate::images::decode_bounded(bytes).ok()?;
    Some(Image::from_rgba8(buffer))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(width, height, image::Rgba([90, 120, 60, 255]));
        let mut cursor = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut cursor, image::ImageFormat::Png)
            .unwrap();
        cursor.into_inner()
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
    fn portrait_png_embedded() {
        let png = png_bytes(4, 6);
        let mut data = b"VTEX junk before the payload".to_vec();
        data.extend_from_slice(&png);
        let found = embedded_image(&data).expect("PNG signature");
        assert!(found.starts_with(PNG));
        let image = decode_portrait(found).unwrap();
        assert_eq!(image.size().width, 4);
        assert_eq!(image.size().height, 6);
    }

    #[test]
    fn portrait_unknown_none() {
        assert!(embedded_image(b"no image here").is_none());
        assert!(decode_portrait(b"not an image").is_none());
    }

    #[test]
    fn portrait_from_vpk() {
        let haze = {
            let png = png_bytes(8, 10);
            let mut data = b"data".to_vec();
            data.extend_from_slice(&png);
            data
        };
        let viper = {
            let png = png_bytes(6, 7);
            let mut data = b"data".to_vec();
            data.extend_from_slice(&png);
            data
        };
        let (_tmp, game) = fake_game(&[
            ("panorama/images/heroes/haze_card.vtex_c", &haze),
            ("panorama/images/heroes/viper/viper_card.vtex_c", &viper),
            ("panorama/images/heroes/haze_background.vtex_c", b"raw"),
        ]);
        let image = portrait(&game, "haze").expect("haze card");
        assert_eq!(image.size().width, 8);
        assert_eq!(image.size().height, 10);
        let image = portrait(&game, "Viper").expect("viper card");
        assert_eq!(image.size().width, 6);
        assert!(portrait(&game, "lady_geist").is_none());
    }

    #[test]
    fn hero_key_normalises_names() {
        assert_eq!(hero_key("The Seven"), "the_seven");
        assert_eq!(hero_key("  Lady Geist "), "lady_geist");
        assert_eq!(hero_key(""), "");
    }
}
