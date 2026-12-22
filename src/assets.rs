//! Deadlock fonts and hero portraits, imported once from the player's install
//! into the app's data folder and then read from there (never shipped).
//!
//! Fonts sit as plain files in `game/citadel/panorama/fonts/`. Hero cards are
//! uncompressed BGRA textures in `pak01_dir.vpk`, named by codename; the app
//! keeps a PNG copy of each card, minimap head and shop item it showed under
//! `data/assets/heroes/`. Hero name
//! lettering is plain SVG inside `hero_names/*.vsvg_c`, kept there as `.svg`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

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
const NAMES: &str = "panorama/images/heroes/hero_names";
/// Shop pictures, one folder per kind (`weapon`, `spirit`…).
const ITEMS: &str = "panorama/images/items/";
/// `VTEX_FORMAT_BGRA8888`.
const BGRA: u8 = 28;
/// `VTEX_FORMAT_DXT5` and `VTEX_FORMAT_BC7`: 4×4 blocks of 16 bytes.
const DXT5: u8 = 2;
const BC7: u8 = 20;
/// The brand's logo: our own artwork, embedded in the app.
const SYMBOL: &[u8] = include_bytes!("../ui/brand/symbol.png");
const WORDMARK: &[u8] = include_bytes!("../ui/brand/wordmark.png");
const CREAM: [u8; 3] = [247, 233, 213];
const INK: [u8; 3] = [236, 227, 204];
/// Twice the size shown in the library, for HiDPI screens.
const THUMB: (u32, u32) = (60, 84);

fn game_fonts_dir(game: &GamePaths) -> PathBuf {
    game.citadel().join("panorama").join("fonts")
}

fn assets_dir(data: &Path) -> PathBuf {
    data.join("assets")
}

fn cache_fonts_dir(data: &Path) -> PathBuf {
    assets_dir(data).join("fonts")
}

fn cache_heroes_dir(data: &Path) -> PathBuf {
    assets_dir(data).join("heroes")
}

/// Fonts available in the game install.
pub fn game_font_files(game: &GamePaths) -> Vec<PathBuf> {
    let dir = game_fonts_dir(game);
    FONTS
        .iter()
        .map(|name| dir.join(name))
        .filter(|path| path.is_file())
        .collect()
}

/// Fonts already imported into the app's data folder.
pub fn font_files(data: &Path) -> Vec<PathBuf> {
    let dir = cache_fonts_dir(data);
    FONTS
        .iter()
        .map(|name| dir.join(name))
        .filter(|path| path.is_file())
        .collect()
}

/// Copy the game fonts into the app's data folder, so they load on every
/// launch even before the game folder is resolved again.
pub fn import_fonts(game: &GamePaths, data: &Path) -> usize {
    let source = game_fonts_dir(game);
    let target = cache_fonts_dir(data);
    for name in FONTS {
        let from = source.join(name);
        let to = target.join(name);
        let same_size = match (std::fs::metadata(&from), std::fs::metadata(&to)) {
            (Ok(a), Ok(b)) => a.len() == b.len(),
            _ => false,
        };
        if same_size {
            continue;
        }
        let Ok(bytes) = std::fs::read(&from) else {
            continue;
        };
        if std::fs::create_dir_all(&target).is_err() {
            break;
        }
        let temp = to.with_extension("part");
        if std::fs::write(&temp, &bytes).is_err() {
            let _ = std::fs::remove_file(&temp);
            continue;
        }
        if std::fs::rename(&temp, &to).is_err() {
            let _ = std::fs::remove_file(&to);
            if std::fs::rename(&temp, &to).is_err() {
                let _ = std::fs::remove_file(&temp);
            }
        }
    }
    font_files(data).len()
}

/// Import the game fonts (when the game is known) and register them with
/// Slint. If copying fails, register straight from the game folder. Returns
/// how many font files are loaded; 0 means the theme falls back to the system
/// font, with no error.
pub fn load_fonts(game: Option<&GamePaths>, data: &Path) -> usize {
    if let Some(game) = game {
        import_fonts(game, data);
    }
    let mut files = font_files(data);
    if files.is_empty()
        && let Some(game) = game
    {
        files = game_font_files(game);
    }
    if files.is_empty() {
        return 0;
    }
    static REGISTERED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
    let mut registered = REGISTERED.lock().unwrap_or_else(|e| e.into_inner());
    let mut collection = slint::fontique_012::shared_collection();
    let mut ready = 0;
    for path in &files {
        if registered.contains(path) {
            ready += 1;
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let blob = slint::fontique_012::fontique::Blob::new(std::sync::Arc::new(bytes));
        if !collection.register_fonts(blob, None).is_empty() {
            registered.push(path.clone());
            ready += 1;
        }
    }
    ready
}

/// Portraits for one game folder: cards live as PNG copies in the app's data
/// folder; the card list is read once, each hero decoded once. Reset it when
/// the folder changes.
#[derive(Default)]
pub struct Portraits {
    dir: PathBuf,
    source_stamp: Option<String>,
    index: Option<(Vec<VpkEntry>, u64)>,
    cache: HashMap<(String, u32, u32), Image>,
}

impl Portraits {
    pub fn new(data: &Path) -> Self {
        Self {
            dir: cache_heroes_dir(data),
            ..Default::default()
        }
    }

    /// The hero's card, or an empty image (the UI then keeps just the name).
    pub fn get(&mut self, game: Option<&GamePaths>, hero: &str) -> Image {
        self.sized(game, hero, THUMB.0, THUMB.1)
    }

    /// The card cut to exactly `width`×`height`, keeping its top (the face).
    pub fn sized(
        &mut self,
        game: Option<&GamePaths>,
        hero: &str,
        width: u32,
        height: u32,
    ) -> Image {
        let key = hero_key(hero);
        if key.is_empty() {
            return Image::default();
        }
        let id = (key, width, height);
        if let Some(found) = self.cache.get(&id) {
            return found.clone();
        }
        let image = self.load(game, &id.0, width, height).unwrap_or_default();
        self.cache.insert(id, image.clone());
        image
    }

    fn sync_source(&mut self, game: &GamePaths) {
        // A folder without the game's archive has nothing to import from:
        // keep the cards already copied here.
        let pak = game.pak01();
        let Ok(meta) = std::fs::metadata(&pak) else {
            return;
        };
        let stamp = format!(
            "{}\n{}\n{:?}",
            game.root.display(),
            meta.len(),
            meta.modified().ok()
        );
        if self.source_stamp.as_deref() == Some(stamp.as_str()) {
            return;
        }
        let marker = self.dir.join(".source");
        let old = std::fs::read_to_string(&marker).unwrap_or_default();
        if old != stamp {
            if let Ok(entries) = std::fs::read_dir(&self.dir) {
                for entry in entries.flatten() {
                    if entry
                        .path()
                        .extension()
                        .is_some_and(|ext| ext == "png" || ext == "svg")
                    {
                        let _ = std::fs::remove_file(entry.path());
                    }
                }
            }
            if std::fs::create_dir_all(&self.dir).is_ok() {
                let _ = std::fs::write(&marker, &stamp);
            }
            self.index = None;
        }
        self.source_stamp = Some(stamp);
    }

    fn load(
        &mut self,
        game: Option<&GamePaths>,
        key: &str,
        width: u32,
        height: u32,
    ) -> Option<Image> {
        if let Some(game) = game {
            self.sync_source(game);
        }
        let card = card_name(key);
        let full = self.read_card(game, card)?;
        Some(Image::from_rgba8(pixels(&fill_top(&full, width, height))))
    }

    fn read_card(&mut self, game: Option<&GamePaths>, card: &str) -> Option<image::RgbaImage> {
        let art = format!("{CARDS}/{card}_card_psd.vtex_c");
        self.read_art(game, card, &art, 1024)
    }

    /// The hero's head as the game's minimap shows it, or an empty image.
    pub fn face(&mut self, game: Option<&GamePaths>, hero: &str) -> Image {
        let key = hero_key(hero);
        if key.is_empty() {
            return Image::default();
        }
        let file = format!("{}_mm", card_name(&key));
        let id = (file, 0, 0);
        if let Some(found) = self.cache.get(&id) {
            return found.clone();
        }
        if let Some(game) = game {
            self.sync_source(game);
        }
        let art = format!("{CARDS}/{}_psd.vtex_c", id.0);
        let image = self
            .read_art(game, &id.0, &art, 128)
            .map(|art| Image::from_rgba8(pixels(&art)))
            .unwrap_or_default();
        self.cache.insert(id, image.clone());
        image
    }

    /// A shop item's picture (`weapon/basic_magazine`), or an empty image.
    /// Not kept in memory: only the open match shows them.
    pub fn item(&mut self, game: Option<&GamePaths>, item: &str) -> Image {
        if let Some(game) = game {
            self.sync_source(game);
        }
        let file = format!("item_{}", item.replace('/', "_"));
        self.read_art(game, &file, &format!("{ITEMS}{item}_psd.vtex_c"), 100)
            .map(|art| Image::from_rgba8(pixels(&art)))
            .unwrap_or_default()
    }

    /// Read `<name>.png` from the app's own copies; extract it from the game
    /// VPK the first time and keep it for the next launch.
    fn read_art(
        &mut self,
        game: Option<&GamePaths>,
        name: &str,
        wanted: &str,
        max_width: usize,
    ) -> Option<image::RgbaImage> {
        let file = self.dir.join(format!("{name}.png"));
        if let Ok(image) = image::open(&file) {
            return Some(image.to_rgba8());
        }
        let game = game?;
        let pak = game.pak01();
        let full = {
            let (entries, data_start) = self.index.get_or_insert_with(|| read_index(&pak));
            let entry = entries.iter().find(|e| e.path == wanted)?;
            let bytes = vpk::read_file(&pak, *data_start, entry).ok()?;
            let Some(full) = decode_texture(&bytes, max_width) else {
                crate::log::line(&format!("cannot decode {wanted}"));
                return None;
            };
            full
        };
        self.save_card(name, &full);
        Some(full)
    }

    /// The hero's name in the game's own lettering (SVG), or an empty image.
    pub fn name_art(&mut self, game: Option<&GamePaths>, hero: &str) -> Image {
        let file = name_file(&hero_key(hero)).to_string();
        if file.is_empty() {
            return Image::default();
        }
        let id = (format!("name:{file}"), 0, 0);
        if let Some(found) = self.cache.get(&id) {
            return found.clone();
        }
        if let Some(game) = game {
            self.sync_source(game);
        }
        let image = self
            .read_name(game, &file)
            .and_then(|svg| Image::load_from_svg_data(&svg).ok())
            .unwrap_or_default();
        self.cache.insert(id, image.clone());
        image
    }

    fn read_name(&mut self, game: Option<&GamePaths>, file: &str) -> Option<Vec<u8>> {
        let path = self.dir.join(format!("{file}_name.svg"));
        if let Ok(svg) = std::fs::read(&path) {
            return Some(svg);
        }
        let game = game?;
        let pak = game.pak01();
        let (entries, data_start) = self.index.get_or_insert_with(|| read_index(&pak));
        let wanted = format!("{NAMES}/{file}.vsvg_c");
        let entry = entries.iter().find(|e| e.path == wanted)?;
        let svg = svg_text(&vpk::read_file(&pak, *data_start, entry).ok()?)?.to_vec();
        if std::fs::create_dir_all(&self.dir).is_ok() {
            let _ = std::fs::write(&path, &svg);
        }
        Some(svg)
    }

    fn save_card(&self, card: &str, image: &image::RgbaImage) {
        if std::fs::create_dir_all(&self.dir).is_err() {
            return;
        }
        let target = self.dir.join(format!("{card}.png"));
        let temp = self.dir.join(format!("{card}.part.png"));
        if image
            .save_with_format(&temp, image::ImageFormat::Png)
            .is_err()
        {
            let _ = std::fs::remove_file(&temp);
            return;
        }
        if std::fs::rename(&temp, &target).is_err() {
            let _ = std::fs::remove_file(&target);
            if std::fs::rename(&temp, &target).is_err() {
                let _ = std::fs::remove_file(&temp);
            }
        }
    }
}

fn read_index(pak: &Path) -> (Vec<VpkEntry>, u64) {
    let ours = |dir: &str| dir == CARDS || dir == NAMES || dir.starts_with(ITEMS);
    vpk::read_dir_where(pak, ours).unwrap_or_default()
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

/// Name lettering files mostly use the display name; a few keep codenames.
fn name_file(key: &str) -> &str {
    match key {
        "atlas" => "abrams",
        "apollo" => "fencer",
        "celeste" => "unicorn",
        "deadman_danny" => "deadpack",
        "forge" => "mcginnis",
        "ghost" => "lady_geist",
        "graves" => "necro",
        "krill" => "mo_krill",
        "nurse_harrow" => "nurse",
        "orion" => "grey_talon",
        "rat_king" => "ratking",
        "rem" => "familiar",
        "silver" => "werewolf",
        "the_doorman" => "doorman",
        "the_seven" => "seven",
        "venator" => "priest",
        "viper" => "vyper",
        other => other,
    }
}

/// The `<svg>…</svg>` document a compiled `.vsvg_c` resource carries as is.
fn svg_text(bytes: &[u8]) -> Option<&[u8]> {
    let start = bytes.windows(4).position(|w| w == b"<svg")?;
    let end = bytes.windows(6).rposition(|w| w == b"</svg>")? + 6;
    (end > start).then(|| &bytes[start..end])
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
        draw(SYMBOL, symbol_height, CREAM).unwrap_or_default(),
        draw(WORDMARK, wordmark_height, INK).unwrap_or_default(),
    )
}

/// Scaled to cover `width`×`height`, then cut: centred across, from the top.
fn fill_top(full: &image::RgbaImage, width: u32, height: u32) -> image::RgbaImage {
    let (w, h) = (full.width().max(1) as f32, full.height().max(1) as f32);
    let scale = (width as f32 / w).max(height as f32 / h);
    let scaled = image::imageops::thumbnail(
        full,
        ((w * scale).round() as u32).max(width),
        ((h * scale).round() as u32).max(height),
    );
    image::imageops::crop_imm(&scaled, (scaled.width() - width) / 2, 0, width, height).to_image()
}

/// The largest mip no wider than `max_width` of a `.vtex_c` in one of the
/// formats the game uses for these pictures.
fn decode_texture(bytes: &[u8], max_width: usize) -> Option<image::RgbaImage> {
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
    if ![BGRA, DXT5, BC7].contains(&format)
        || !(1..=8192).contains(&width)
        || !(1..=8192).contains(&height)
    {
        return None;
    }
    // Mips are stored smallest first. An exact size match also rules out
    // LZ4-packed mips, which we do not read.
    let mips = usize::from(mips.clamp(1, 16));
    let size = |i: usize| ((width >> i).max(1), (height >> i).max(1));
    let bytes_of = |i: usize| match format {
        BGRA => size(i).0 * size(i).1 * 4,
        _ => size(i).0.div_ceil(4) * size(i).1.div_ceil(4) * 16,
    };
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
    let unpacked;
    let source = if format == BGRA {
        source
    } else {
        unpacked = unpack_blocks(source, width, height, format);
        &unpacked
    };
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

/// DXT5 or BC7 blocks as BGRA rows, like the uncompressed format.
fn unpack_blocks(blocks: &[u8], width: usize, height: usize, format: u8) -> Vec<u8> {
    let mut out = vec![0; width * height * 4];
    let mut texels = [0u8; 64];
    for (n, block) in blocks.as_chunks::<16>().0.iter().enumerate() {
        match format {
            DXT5 => bcdec_rs::bc3(block, &mut texels, 16),
            _ => bcdec_rs::bc7(block, &mut texels, 16),
        }
        let (left, top) = (n % width.div_ceil(4) * 4, n / width.div_ceil(4) * 4);
        for (i, [r, g, b, a]) in texels.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (left + i % 4, top + i / 4);
            // The last blocks reach past the edge.
            if x < width && y < height {
                let at = (y * width + x) * 4;
                out[at..at + 4].copy_from_slice(&[*b, *g, *r, *a]);
            }
        }
    }
    out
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

    #[test]
    fn name_art_is_cut_from_the_game_and_kept() {
        let svg = br#"<svg width="40" height="10" viewBox="0 0 40 10" xmlns="http://www.w3.org/2000/svg"><rect width="40" height="10" fill="black"/></svg>"#;
        let mut file = b"RED2\0\0DATA junk ".to_vec();
        file.extend_from_slice(svg);
        file.extend_from_slice(b"\0\0");
        let (_tmp, game) =
            fake_game(&[("panorama/images/heroes/hero_names/familiar.vsvg_c", &file)]);
        let data = tempfile::tempdir().unwrap();
        let art = Portraits::new(data.path()).name_art(Some(&game), "Rem");
        assert_eq!((art.size().width, art.size().height), (40, 10));
        let kept = cache_heroes_dir(data.path()).join("familiar_name.svg");
        assert_eq!(std::fs::read(&kept).unwrap(), svg);
        // Later launches read the copy, even without a game folder.
        assert!(
            Portraits::new(data.path())
                .name_art(None, "Rem")
                .size()
                .width
                > 0
        );
        assert_eq!(
            Portraits::new(data.path())
                .name_art(None, "Haze")
                .size()
                .width,
            0
        );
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
    fn imports_fonts_into_the_app_data_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Deadlock");
        let fonts = root.join("game/citadel/panorama/fonts");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(root.join("game/citadel/gameinfo.gi"), "").unwrap();
        std::fs::write(fonts.join("reaver-bold.otf"), b"x").unwrap();
        let game = crate::game::validate(&root).unwrap();
        assert_eq!(game_font_files(&game), vec![fonts.join("reaver-bold.otf")]);
        assert!(font_files(data.path()).is_empty());
        assert_eq!(import_fonts(&game, data.path()), 1);
        let cached = data.path().join("assets/fonts/reaver-bold.otf");
        assert_eq!(font_files(data.path()), vec![cached.clone()]);
        assert_eq!(std::fs::read(cached).unwrap(), b"x");
        // Without a game folder any more, the imported copy is still there.
        assert_eq!(font_files(data.path()).len(), 1);
    }

    #[test]
    fn decodes_bgra_and_rejects_the_rest() {
        let image = decode_texture(&vtex(28, 38, BGRA), 1024).unwrap();
        assert_eq!(&image.get_pixel(0, 0).0[..3], &[0, 0, 255]);
        assert!(decode_texture(&vtex(28, 38, 20), 1024).is_none());
        let mut cut = vtex(28, 38, BGRA);
        cut.pop();
        assert!(decode_texture(&cut, 1024).is_none());
        assert!(decode_texture(b"junk", 1024).is_none());
    }

    /// A block texture of one mip, every block the same.
    fn blocks(width: u16, height: u16, format: u8, block: [u8; 16]) -> Vec<u8> {
        let mut out = vtex(width, height, format);
        out.truncate(68);
        out[55] = 1;
        let count = width.div_ceil(4) as usize * height.div_ceil(4) as usize;
        out.extend(block.repeat(count));
        out
    }

    #[test]
    fn block_textures_are_unpacked() {
        // Opaque, first colour of the palette: pure red in 5:6:5.
        let mut red = [0u8; 16];
        red[0] = 255;
        red[8..10].copy_from_slice(&0xF800u16.to_le_bytes());
        // Mode 6, every end point at its highest: white.
        let mut white = [0u8; 16];
        white[0] = 0xC0;
        white[1..8].fill(0xFF);
        white[8] = 1;
        for (format, block, color) in [
            (DXT5, red, [255, 0, 0, 255]),
            (BC7, white, [255, 255, 255, 255]),
        ] {
            // Not a multiple of 4: the last blocks are cut.
            let art = decode_texture(&blocks(10, 7, format, block), 100).unwrap();
            assert_eq!((art.width(), art.height()), (10, 7));
            assert!(art.pixels().all(|p| p.0 == color), "format {format}");
        }
    }

    #[test]
    fn faces_and_items_come_from_the_game_and_are_kept() {
        let art = vtex(50, 50, BGRA);
        let (_tmp, game) = fake_game(&[
            ("panorama/images/heroes/bull_mm_psd.vtex_c", &art),
            (
                "panorama/images/items/weapon/basic_magazine_psd.vtex_c",
                &art,
            ),
        ]);
        let data = tempfile::tempdir().unwrap();
        for game in [Some(&game), None] {
            let mut art = Portraits::new(data.path());
            assert_eq!(art.face(game, "Abrams").size().width, 50);
            assert_eq!(art.item(game, "weapon/basic_magazine").size().width, 50);
            assert_eq!(art.face(game, "haze").size().width, 0);
            assert_eq!(art.item(game, "weapon/new").size().width, 0);
        }
    }

    #[test]
    fn brand_art_is_drawn_at_the_asked_size() {
        let (symbol, wordmark) = logo(62, 24);
        assert_eq!((symbol.size().height, wordmark.size().height), (62, 24));
    }

    #[test]
    fn picks_a_smaller_mip() {
        let art = decode_texture(&vtex(28, 38, BGRA), 20).unwrap();
        assert_eq!((art.width(), art.height()), (14, 19));
        // No mip small enough: the smallest one is thinned out.
        let thinned = decode_texture(&vtex(28, 38, BGRA), 7).unwrap();
        assert_eq!((thinned.width(), thinned.height()), (7, 10));
        assert_eq!(thinned.get_pixel(0, 0).0[3], 0);
    }

    #[test]
    fn finds_card_by_codename_and_keeps_a_copy() {
        let card = vtex(28, 38, BGRA);
        let (_tmp, game) = fake_game(&[("panorama/images/heroes/bull_card_psd.vtex_c", &card)]);
        let data = tempfile::tempdir().unwrap();
        let mut portraits = Portraits::new(data.path());
        for name in ["abrams", "atlas", "Abrams", "bull"] {
            assert_eq!(
                portraits.get(Some(&game), name).size().width,
                THUMB.0,
                "{name}"
            );
        }
        assert_eq!(portraits.get(Some(&game), "haze").size().width, 0);
        let mini = portraits.sized(Some(&game), "abrams", 16, 16).size();
        assert_eq!((mini.width, mini.height), (16, 16));
        let copy = data.path().join("assets/heroes/bull.png");
        assert!(copy.is_file());
        // A folder without the game's archive must not wipe the copies.
        std::fs::remove_file(game.pak01()).unwrap();
        let mut missing_archive = Portraits::new(data.path());
        assert_eq!(
            missing_archive.get(Some(&game), "abrams").size().width,
            THUMB.0
        );
        assert!(copy.is_file());
        // Imported once: no game folder needed on the next launch.
        let mut offline = Portraits::new(data.path());
        assert_eq!(offline.get(None, "abrams").size().width, THUMB.0);
    }

    #[test]
    #[ignore = "needs a Deadlock install"]
    fn real() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let data = tempfile::tempdir().unwrap();
        let mut portraits = Portraits::new(data.path());
        // Hero names as GameBanana lists them.
        let missing: Vec<&str> = "Abrams,Apollo,Baba,Bebop,Billy,Calico,Celeste,Deadman Danny,Doorman,Drifter,Dynamo,Graves,Grey Talon,Haze,Holliday,Infernus,Ivy,Kelvin,Lady Geist,Lash,McGinnis,Mina,Mirage,Mo & Krill,Nurse Harrow,Paige,Paradox,Pocket,Rat King,Rem,Seven,Shiv,Silver,Sinclair,Solomon,Venator,Victor,Vindicta,Violet,Viscous,Vyper,Warden,Wraith,Yamato"
            .split(',')
            .filter(|name| portraits.get(Some(&game), name).size().width == 0)
            .collect();
        assert!(missing.is_empty(), "no card for {missing:?}");
        let unnamed: Vec<&str> = "Abrams,Apollo,Baba,Bebop,Billy,Calico,Celeste,Deadman Danny,Doorman,Drifter,Dynamo,Graves,Grey Talon,Haze,Holliday,Infernus,Ivy,Kelvin,Lady Geist,Lash,McGinnis,Mina,Mirage,Mo & Krill,Nurse Harrow,Paige,Paradox,Pocket,Rat King,Rem,Seven,Shiv,Silver,Sinclair,Solomon,Venator,Victor,Vindicta,Violet,Viscous,Vyper,Warden,Wraith,Yamato"
            .split(',')
            .filter(|name| portraits.name_art(Some(&game), name).size().width == 0)
            .collect();
        assert!(unnamed.is_empty(), "no name lettering for {unnamed:?}");
        let faceless: Vec<&str> = (0..200)
            .map(crate::matches::hero)
            .filter(|n| !n.is_empty() && portraits.face(Some(&game), n).size().width == 0)
            .collect();
        assert!(faceless.is_empty(), "no minimap head for {faceless:?}");
        let bare: Vec<&str> = include_str!("match_items.tsv")
            .lines()
            .filter_map(|l| l.split('\t').nth(2))
            .filter(|i| portraits.item(Some(&game), i).size().width == 0)
            .collect();
        assert!(bare.is_empty(), "no picture for {bare:?}");
        let cards = std::fs::read_dir(data.path().join("assets/heroes"))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
            .count();
        assert!(cards >= 44, "only {cards} imported hero cards");
    }

    #[test]
    fn hero_key_normalises_names() {
        assert_eq!(hero_key("The Seven"), "the_seven");
        assert_eq!(hero_key("  Lady Geist "), "lady_geist");
        assert_eq!(hero_key(""), "");
    }
}
