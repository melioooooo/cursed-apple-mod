//! Linux app-menu entry: a `.desktop` file and its icon under the user's data
//! folder, pointing at wherever this binary lives. Rewritten when the binary
//! moves, so a downloaded file shows up in the menu after its first launch.

use std::fs;
use std::io;
use std::path::Path;

const ENTRY: &str = include_str!("../packaging/cursed-apple-mod.desktop");
const ICON: &str = include_str!("../packaging/cursed-apple-mod.svg");

/// Write the entry for `exe` under `data` (`~/.local/share`). Files already
/// up to date are left untouched.
pub fn install(data: &Path, exe: &Path) -> io::Result<()> {
    let exec = format!("Exec={}", quote(&exe.to_string_lossy()));
    let entry = ENTRY.replace("Exec=cursed-apple-mod", &exec);
    write_if_changed(&data.join("applications/cursed-apple-mod.desktop"), &entry)?;
    write_if_changed(
        &data.join("icons/hicolor/scalable/apps/cursed-apple-mod.svg"),
        ICON,
    )
}

/// Quoting rules of the Desktop Entry spec for the `Exec` key.
fn quote(path: &str) -> String {
    let mut out = String::from("\"");
    for c in path.chars() {
        match c {
            '"' | '`' | '$' | '\\' => out.extend(['\\', '\\', c]),
            '%' => out.push_str("%%"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write_if_changed(path: &Path, text: &str) -> io::Result<()> {
    if fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_entry_with_the_binary_path() {
        let tmp = tempfile::tempdir().unwrap();
        install(tmp.path(), Path::new("/home/me/Mes jeux/cursed-apple-mod")).unwrap();
        let entry =
            fs::read_to_string(tmp.path().join("applications/cursed-apple-mod.desktop")).unwrap();
        assert!(entry.contains("\nExec=\"/home/me/Mes jeux/cursed-apple-mod\"\n"));
        assert!(entry.contains("Icon=cursed-apple-mod"));
        assert!(
            tmp.path()
                .join("icons/hicolor/scalable/apps/cursed-apple-mod.svg")
                .exists()
        );
    }

    #[test]
    fn quotes_special_characters() {
        assert_eq!(quote(r#"/a"$b%c"#), r#""/a\\"\\$b%%c""#);
    }
}
