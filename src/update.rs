//! Tell the player when a newer release is out. Only looks: downloading and
//! replacing the binary stays in their hands.

use serde::Deserialize;

const LATEST: &str = "https://api.github.com/repos/melioooooo/cursed-apple-mod/releases/latest";
const TAGS: &str = "https://api.github.com/repos/melioooooo/cursed-apple-mod/releases/tags/v";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
}

/// `(version, page)` of the latest release when it is newer than this build.
/// Network or parse failures just mean "nothing new".
pub fn newer() -> Option<(String, String)> {
    let text = crate::gamebanana::agent()
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;
    let release: Release = serde_json::from_str(&text).ok()?;
    is_newer(&release.tag_name, env!("CARGO_PKG_VERSION"))
        .then(|| (release.tag_name.trim_start_matches('v').to_string(), release.html_url))
}

/// Show the release notes when the app starts on a version newer than the one
/// last launched. Never on the very first launch (onboarding is enough).
pub fn should_show(last_seen: Option<&str>, current: &str, first_run: bool) -> bool {
    !first_run && last_seen.is_some_and(|last| is_newer(current, last))
}

/// Release notes for `version` as plain text, or `None` when offline or empty.
pub fn notes(version: &str) -> Option<String> {
    let text = crate::gamebanana::agent()
        .get(&format!("{TAGS}{version}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;
    let release: ReleaseBody = serde_json::from_str(&text).ok()?;
    let plain = plain_notes(release.body.as_deref()?);
    (!plain.is_empty()).then_some(plain)
}

#[derive(Deserialize)]
struct ReleaseBody {
    #[serde(default)]
    body: Option<String>,
}

/// GitHub release Markdown reduced to what the window shows: headings lose
/// their `#`, `*` and `-` list items become `•`.
pub fn plain_notes(body: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in body.lines() {
        let trimmed = raw.trim_start();
        let indent = &raw[..raw.len() - trimmed.len()];
        let line = if trimmed.starts_with('#') {
            trimmed.trim_start_matches('#').trim().to_string()
        } else if let Some(rest) = trimmed
            .strip_prefix("* ")
            .or_else(|| trimmed.strip_prefix("- "))
        {
            format!("{indent}• {rest}")
        } else {
            raw.trim_end().to_string()
        };
        lines.push(line);
    }
    // Trim blank lines at both ends, keep a single blank line between blocks.
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        if line.trim().is_empty() && out.last().is_none_or(|l| l.trim().is_empty()) {
            continue;
        }
        out.push(line);
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// `v0.1.10` > `0.1.9`. Anything that is not three numbers is never newer.
fn is_newer(tag: &str, current: &str) -> bool {
    let parse = |v: &str| -> Option<(u32, u32, u32)> {
        let mut parts = v.trim_start_matches('v').split('.').map(|p| p.parse().ok());
        Some((parts.next()??, parts.next()??, parts.next()??))
    };
    matches!((parse(tag), parse(current)), (Some(t), Some(c)) if t > c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        assert!(is_newer("v0.1.10", "0.1.9"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("v0.1.5", "0.1.5"));
        assert!(!is_newer("v0.1.4", "0.1.5"));
        assert!(!is_newer("nightly", "0.1.5"));
        assert!(!is_newer("v0.2", "0.1.5"));
    }

    #[test]
    fn shows_notes_after_an_update_only() {
        assert!(!should_show(None, "0.2.0", false));
        assert!(should_show(Some("0.1.5"), "0.2.0", false));
        assert!(!should_show(Some("0.2.0"), "0.2.0", false));
        assert!(!should_show(Some("0.1.5"), "0.2.0", true));
    }

    #[test]
    fn plain_notes_on_a_sample_body() {
        let body = "# v0.2.0\r\n\r\n## Highlights\r\n- Profiles: keep a setup per mood\r\n* Trash: undo a removal\r\n\r\n   - indented note\r\nFixed the updater.  \r\n";
        assert_eq!(
            plain_notes(body),
            "v0.2.0\n\nHighlights\n• Profiles: keep a setup per mood\n• Trash: undo a removal\n\n   • indented note\nFixed the updater."
        );
        assert_eq!(plain_notes("\n\n"), "");
    }

    /// Network: `cargo test update::tests::real -- --ignored`.
    #[test]
    #[ignore]
    fn real_release_is_readable() {
        let text = crate::gamebanana::agent()
            .get(LATEST)
            .call()
            .unwrap()
            .body_mut()
            .read_to_string()
            .unwrap();
        let release: Release = serde_json::from_str(&text).unwrap();
        assert!(release.tag_name.starts_with('v'), "{}", release.tag_name);
        assert!(release.html_url.starts_with("https://github.com/"));
    }
}
