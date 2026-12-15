//! GameBanana 1-click links: `cursed-apple-mod:https://gamebanana.com/mmdl/<file>,Mod,<mod>`.
//! The browser hands that string to the app as its only argument.

pub const SCHEME: &str = "cursed-apple-mod";

/// `(mod id, file id)`, or `None` for anything else. The link comes from a
/// web page, so only this exact shape is accepted.
pub fn parse(arg: &str) -> Option<(u64, u64)> {
    // Windows may pad or quote the argument.
    let arg = arg.trim().trim_matches('"');
    if arg.len() > 512 {
        return None;
    }
    let rest = arg.strip_prefix(SCHEME)?.strip_prefix(':')?;
    let rest = rest.trim_start_matches('/');
    let rest = rest
        .strip_prefix("https:")
        .map(|r| r.trim_start_matches('/'))?;
    let ids = rest
        .strip_prefix("gamebanana.com/mmdl/")
        .or_else(|| rest.strip_prefix("www.gamebanana.com/mmdl/"))?;
    let mut parts = ids.split(',');
    let file: u64 = parts.next()?.parse().ok()?;
    let kind = parts.next()?;
    let item: u64 = parts.next()?.trim_end_matches('/').parse().ok()?;
    (kind == "Mod" && parts.next().is_none() && file > 0 && item > 0).then_some((item, file))
}

/// Make this binary the handler of `cursed-apple-mod:` links for the user.
/// On Linux the menu entry does it (see `desktop.rs`).
#[cfg(windows)]
pub fn register(exe: &std::path::Path) -> std::io::Result<()> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(format!(r"Software\Classes\{SCHEME}"))?;
    key.set_value("", &"URL:Cursed Apple's Mods")?;
    key.set_value("URL Protocol", &"")?;
    let (command, _) = key.create_subkey(r"shell\open\command")?;
    command.set_value("", &format!("\"{}\" \"%1\"", exe.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gamebanana_links() {
        let link = "cursed-apple-mod:https://gamebanana.com/mmdl/1851504,Mod,691863";
        assert_eq!(parse(link), Some((691863, 1851504)));
        assert_eq!(parse(&format!(" \"{link}\" ")), Some((691863, 1851504)));
        assert_eq!(
            parse("cursed-apple-mod://https://gamebanana.com/mmdl/1,Mod,2"),
            Some((2, 1))
        );
    }

    #[test]
    fn refuses_anything_else() {
        for bad in [
            "",
            "--help",
            "deadlock-mod-manager:https://gamebanana.com/mmdl/1,Mod,2",
            "cursed-apple-mod:https://evil.example/mmdl/1,Mod,2",
            "cursed-apple-mod:http://gamebanana.com/mmdl/1,Mod,2",
            "cursed-apple-mod:https://gamebanana.com/mmdl/1,Tool,2",
            "cursed-apple-mod:https://gamebanana.com/mmdl/1,Mod,2,3",
            "cursed-apple-mod:https://gamebanana.com/mmdl/0,Mod,2",
            "cursed-apple-mod:https://gamebanana.com/mmdl/x,Mod,2",
            "cursed-apple-mod:https://gamebanana.com/mmdl/1,Mod,2?a=b",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
