//! Deadlock fonts, read from the player's install at launch (never shipped).
//!
//! They sit as plain files in `game/citadel/panorama/fonts/`, not inside the VPKs.

use std::path::PathBuf;

use crate::game::GamePaths;

/// The files the theme uses: Reaver (titles and text), VALVE Pulp (labels).
const FONTS: &[&str] = &[
    "reaver-regular.otf",
    "reaver-semibold.otf",
    "reaver-bold.otf",
    "valvepulp-bold.ttf",
];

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
