//! Tell the player when a newer release is out. Only looks: downloading and
//! replacing the binary stays in their hands.

use serde::Deserialize;

const LATEST: &str = "https://api.github.com/repos/melioooooo/cursed-apple-mod/releases/latest";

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
