//! Add a mod from the disk: a `.vpk` or a zip / 7z / rar holding some.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::classify::{self, Kind};

pub struct Prepared {
    pub name: String,
    pub kind: Kind,
    pub hero: Option<String>,
    pub vpks: Vec<PathBuf>,
}

/// Accept what people paste: quotes, `file://` links with `%20`.
pub fn clean_path(input: &str) -> PathBuf {
    let text = input.trim().trim_matches(['"', '\'']);
    let Some(link) = text.strip_prefix("file://") else {
        return PathBuf::from(text);
    };
    let bytes = link.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%')
            .then(|| link.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(bytes[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    PathBuf::from(String::from_utf8_lossy(&out).into_owned())
}

/// Copy the VPKs of `source` into `work` (the original is left alone) and
/// guess what they are.
pub fn prepare(source: &Path, work: &Path) -> Result<Prepared, String> {
    if !source.is_file() {
        return Err(format!("No file at {}", source.display()));
    }
    let _ = fs::remove_dir_all(work);
    fs::create_dir_all(work).map_err(|e| e.to_string())?;
    let vpks = crate::archive::extract_vpks(source, work).map_err(|e| e.to_string())?;
    let mut paths = Vec::new();
    for vpk in &vpks {
        paths.extend(crate::vpk::list_paths(vpk).map_err(|e| e.to_string())?);
    }
    Ok(Prepared {
        name: source
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "mod".into()),
        kind: classify::kind_from_paths(&paths),
        hero: classify::hero_from_paths(&paths),
        vpks,
    })
}

/// A helper program that does not flash a console window on Windows.
pub fn helper(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// The system's own file dialog, run as a separate program so it costs the
/// app no memory. `None` when cancelled or when there is no dialog tool.
pub fn pick_file() -> Option<String> {
    let run = |program: &str, args: &[&str]| {
        let out = helper(program).args(args).output().ok()?;
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Some((out.status.success() && !path.is_empty()).then_some(path))
    };
    if cfg!(windows) {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $d = New-Object System.Windows.Forms.OpenFileDialog; \
            $d.Filter = 'Mods|*.vpk;*.zip;*.7z;*.rar'; \
            if ($d.ShowDialog() -eq 'OK') { $d.FileName }";
        return run("powershell", &["-NoProfile", "-STA", "-Command", script])?;
    }
    // The first dialog tool that exists answers, cancel included.
    run(
        "kdialog",
        &["--getopenfilename", ".", "*.vpk *.zip *.7z *.rar"],
    )
    .or_else(|| run("zenity", &["--file-selection"]))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_pasted_paths() {
        assert_eq!(clean_path(" '/a b/m.vpk' "), PathBuf::from("/a b/m.vpk"));
        assert_eq!(
            clean_path("file:///a%20b/m.zip"),
            PathBuf::from("/a b/m.zip")
        );
        assert_eq!(clean_path("/100%/m.vpk"), PathBuf::from("/100%/m.vpk"));
    }

    #[test]
    fn prepares_a_vpk_and_leaves_the_original() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("My Haze.vpk");
        let bytes = crate::vpk::synthetic(&[("models/heroes_staging/haze/h.vmdl_c", b"m")]);
        fs::write(&source, bytes).unwrap();
        let found = prepare(&source, &tmp.path().join("work")).unwrap();
        assert_eq!((found.name.as_str(), found.kind), ("My Haze", Kind::Skin));
        assert_eq!(found.hero.as_deref(), Some("haze"));
        assert!(source.exists() && found.vpks[0].exists());
        assert!(prepare(&tmp.path().join("none.zip"), &tmp.path().join("work")).is_err());
    }
}
