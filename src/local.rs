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

/// No file dialog program on this system (Linux without kdialog or zenity).
#[derive(Debug, PartialEq)]
pub struct NoDialog;

/// The system's own file dialog, run as a separate program so it costs the
/// app no memory. `Ok(None)` when cancelled.
pub fn pick_file() -> Result<Option<String>, NoDialog> {
    pick_file_with(&["vpk", "zip", "7z", "rar"])
}

/// Run a dialog program: `None` when it does not exist, `Some(None)` when
/// cancelled, `Some(Some(path))` when something was picked.
fn run_dialog(program: &str, args: &[&str]) -> Option<Option<String>> {
    let out = helper(program).args(args).output().ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Some((out.status.success() && !path.is_empty()).then_some(path))
}

/// A PowerShell dialog script; the start path travels in `$env:CAM_START`, never in the script text.
fn run_powershell(script: &str, start: &str) -> Option<Option<String>> {
    // Without this, accents in the path come back in the console's old code page.
    let script = format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {script}");
    let out = helper("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .env("CAM_START", start)
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Some((out.status.success() && !path.is_empty()).then_some(path))
}

/// Folder dialog (the game folder), started in `start` when it exists.
pub fn pick_folder(start: &Path) -> Result<Option<String>, NoDialog> {
    if cfg!(windows) {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
            $d.SelectedPath = $env:CAM_START; \
            if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }";
        return run_powershell(script, &start.display().to_string()).ok_or(NoDialog);
    }
    let start = format!("{}/", start.display());
    run_dialog("kdialog", &["--getexistingdirectory", &start])
        .or_else(|| {
            run_dialog(
                "zenity",
                &[
                    "--file-selection",
                    "--directory",
                    &format!("--filename={start}"),
                ],
            )
        })
        .ok_or(NoDialog)
}

/// zenity wants `--file-filter "Name | *.a *.b"`; without a name and a bar
/// some versions let nothing through.
fn zenity_filter(patterns: &[String]) -> String {
    format!("Mods | {}", patterns.join(" "))
}

/// Open dialog restricted to the given extensions (no leading dot).
pub fn pick_file_with(filter: &[&str]) -> Result<Option<String>, NoDialog> {
    let run = run_dialog;
    let patterns: Vec<String> = filter.iter().map(|ext| format!("*.{ext}")).collect();
    if cfg!(windows) {
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
            $d = New-Object System.Windows.Forms.OpenFileDialog; \
            $d.Filter = 'Files|{}'; \
            if ($d.ShowDialog() -eq 'OK') {{ $d.FileName }}",
            patterns.join(";")
        );
        return run_powershell(&script, "").ok_or(NoDialog);
    }
    let kdialog_filter = patterns.join(" ");
    let zenity_filter = zenity_filter(&patterns);
    // The first dialog tool that exists answers, cancel included.
    run("kdialog", &["--getopenfilename", ".", &kdialog_filter])
        .or_else(|| {
            run(
                "zenity",
                &["--file-selection", "--file-filter", &zenity_filter],
            )
        })
        .ok_or(NoDialog)
}

/// "Save as" dialog, started at `default_name` in the Downloads folder.
/// `Ok(None)` when cancelled.
pub fn save_file(default_name: &str) -> Result<Option<String>, NoDialog> {
    let run = run_dialog;
    if cfg!(windows) {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $d = New-Object System.Windows.Forms.SaveFileDialog; \
            $d.FileName = $env:CAM_START; \
            $d.Filter = 'Cursed Apple setup|*.cursed'; \
            if ($d.ShowDialog() -eq 'OK') { $d.FileName }";
        return run_powershell(script, default_name).ok_or(NoDialog);
    }
    let folder = dirs::download_dir().unwrap_or_else(|| PathBuf::from("."));
    let start = folder.join(default_name).display().to_string();
    let filter = format!("--filename={start}");
    run("kdialog", &["--getsavefilename", &start, "*.cursed"])
        .or_else(|| {
            run(
                "zenity",
                &[
                    "--file-selection",
                    "--save",
                    "--confirm-overwrite",
                    "--file-filter",
                    "Cursed | *.cursed",
                    &filter,
                ],
            )
        })
        .ok_or(NoDialog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zenity_filter_has_a_name_and_a_bar() {
        let patterns = ["*.vpk".to_string(), "*.zip".to_string()];
        assert_eq!(zenity_filter(&patterns), "Mods | *.vpk *.zip");
    }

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
