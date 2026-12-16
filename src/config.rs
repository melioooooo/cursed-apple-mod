//! Persisted settings: game folder, language, cfg state.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cfg::CfgState;
use crate::game::{self, GamePaths};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    #[serde(default)]
    pub game_dir: Option<PathBuf>,
    /// `None` follows the system language, otherwise "en" or "fr".
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub cfg: CfgState,
    /// The sidebar shows icons only.
    #[serde(default)]
    pub sidebar_folded: bool,
    /// Version of the app last launched, for the "What's new" window.
    #[serde(default)]
    pub last_seen: Option<String>,
    /// Deadlock's Steam build last seen, to tell the player after a game update.
    #[serde(default)]
    pub last_build: Option<String>,
}

impl Settings {
    /// `None` means first launch (no file yet).
    pub fn load(data: &Path) -> io::Result<Option<Self>> {
        match fs::read(data.join("settings.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, format!("settings.json: {e}"))
            }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, data: &Path) -> io::Result<()> {
        fs::create_dir_all(data)?;
        let json = serde_json::to_vec_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let target = data.join("settings.json");
        let temp = data.join("settings.json.tmp");
        fs::write(&temp, json)?;
        match fs::rename(&temp, &target) {
            Ok(()) => Ok(()),
            Err(_) if target.exists() => {
                fs::remove_file(&target)?;
                fs::rename(&temp, &target)
            }
            Err(e) => Err(e),
        }
    }

    pub fn game(&self) -> Option<GamePaths> {
        self.game_dir.as_deref().and_then(game::validate)
    }
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cursed-apple-mod")
}

pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cursed-apple-mod")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_is_first_launch() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(tmp.path()).unwrap(), None);
    }

    #[test]
    fn roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let settings = Settings {
            game_dir: Some(PathBuf::from("/games/Deadlock")),
            language: Some("fr".into()),
            cfg: CfgState {
                preset: Some("perf-max".into()),
                custom: vec!["fps_max 144".into()],
                community: None,
            },
            sidebar_folded: true,
            last_seen: Some("0.2.0".into()),
            last_build: Some("27334807".into()),
        };
        settings.save(tmp.path()).unwrap();
        assert_eq!(Settings::load(tmp.path()).unwrap(), Some(settings));
    }

    #[test]
    fn corrupt_file_is_an_error_not_a_default() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("settings.json"), b"{ not json").unwrap();
        let err = Settings::load(tmp.path()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("settings.json"));
    }

    #[test]
    fn unknown_fields_and_missing_sections_are_tolerated() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("settings.json"),
            br#"{"game_dir":null,"language":null,"future_field":42}"#,
        )
        .unwrap();
        let settings = Settings::load(tmp.path()).unwrap().unwrap();
        assert_eq!(settings.game_dir, None);
        assert_eq!(settings.language, None);
        assert_eq!(settings.cfg, CfgState::default());
    }
}
