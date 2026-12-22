//! Official Deadlock announcements from Steam, kept on disk for offline use.

use std::path::Path;

use serde::{Deserialize, Serialize};

const URL: &str = "https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1422450&count=5&feeds=steam_community_announcements";
const IMAGES: &str = "https://clan.fastly.steamstatic.com/images";
const HOSTS: [&str; 3] = [
    "https://steamstore-a.akamaihd.net/",
    "https://store.steampowered.com/",
    "https://steamcommunity.com/",
];
const EXCERPT: usize = 160;
/// How much of a post is read for its excerpt.
const INPUT: usize = 8192;
/// The longest tag taken out, address included.
const TAG: usize = 400;
/// The most of the feed that is read.
const MAX_BYTES: u64 = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub title: String,
    pub url: String,
    pub date: i64,
    pub image: Option<String>,
    pub excerpt: String,
}

/// Whether `url` is a page of Steam: the only addresses the app opens.
pub fn allowed(url: &str) -> bool {
    HOSTS.iter().any(|h| url.starts_with(h))
}

/// The three newest announcements of Valve's own feed; nothing on any error.
pub fn parse(text: &str) -> Vec<Item> {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let mut items: Vec<Item> = json["appnews"]["newsitems"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|n| n["feedname"] == "steam_community_announcements")
        .filter_map(|n| {
            let url = n["url"].as_str()?;
            let contents = n["contents"].as_str().unwrap_or_default();
            Some(Item {
                title: n["title"].as_str()?.trim().to_string(),
                url: allowed(url).then(|| url.to_string())?,
                date: n["date"].as_i64()?,
                image: image_of(contents),
                excerpt: excerpt_of(contents),
            })
        })
        .collect();
    items.sort_by_key(|i| std::cmp::Reverse(i.date));
    items.truncate(3);
    items
}

/// The first picture of a post, `[img]address[/img]` or `[img src="address"]`,
/// as a real address on Steam's picture server.
fn image_of(contents: &str) -> Option<String> {
    let after = &contents[contents.find("[img")? + 4..];
    let path = match after.strip_prefix(" src=\"") {
        Some(rest) => rest.split_once('"')?.0,
        None => after.strip_prefix(']')?.split_once("[/img]")?.0,
    }
    .trim();
    let path = path
        .strip_prefix("{STEAM_CLAN_LOC_IMAGE}")
        .or_else(|| path.strip_prefix("{STEAM_CLAN_IMAGE}"))?;
    let url = format!("{IMAGES}{path}");
    (path.starts_with('/') && !url.contains(char::is_whitespace)).then_some(url)
}

/// The post's words with BBCode, `{PLACEHOLDERS}` and line breaks removed.
/// Reads at most `INPUT` characters and stops once the excerpt is full.
fn excerpt_of(contents: &str) -> String {
    let chars: Vec<char> = contents.chars().take(INPUT).collect();
    let starts = |i: usize, w: &str| {
        w.chars()
            .enumerate()
            .all(|(k, c)| chars.get(i + k) == Some(&c))
    };
    let mut out = String::new();
    let mut count = 0;
    let mut space = false;
    let mut i = 0;
    while i < chars.len() && count <= EXCERPT {
        // A tag or placeholder closes soon, or is plain text.
        let close = || {
            let end = match chars[i] {
                '[' => ']',
                '{' => '}',
                _ => return None,
            };
            chars[i..].iter().take(TAG).position(|&c| c == end)
        };
        let inner = |n: usize| chars[i + 1..i + n].iter().collect::<String>();
        let c = if starts(i, "[img]") {
            i = (i..chars.len())
                .find(|&j| starts(j, "[/img]"))
                .map_or(chars.len(), |j| j + 6);
            continue;
        } else if chars[i] == '\\' && matches!(chars.get(i + 1), Some('[' | ']')) {
            i += 1;
            chars[i]
        } else if let Some(n) = close().filter(|&n| {
            (chars[i] == '[' && is_tag(&inner(n))) || (chars[i] == '{' && is_placeholder(&inner(n)))
        }) {
            // A paragraph or a list item ends a line: its words must not touch the next ones.
            if matches!(
                inner(n).trim_start_matches('/'),
                "p" | "br" | "li" | "list" | "h1" | "h2" | "h3"
            ) {
                space = !out.is_empty();
            }
            i += n + 1;
            continue;
        } else {
            chars[i]
        };
        i += 1;
        if c.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if space {
            out.push(' ');
            count += 1;
            space = false;
        }
        out.push(c);
        count += 1;
    }
    if count <= EXCERPT {
        return out;
    }
    // Cut on a character boundary, with a mark that something follows.
    out.chars().take(EXCERPT - 1).collect::<String>() + "…"
}

/// `b`, `/b`, `url=address` or `img src="address"`; not `two words`.
fn is_tag(s: &str) -> bool {
    let name = s.strip_prefix('/').unwrap_or(s);
    let name = match name.split_once([' ', '=']) {
        Some((name, _)) if s.contains('=') => name,
        _ => name,
    };
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_placeholder(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c == '_')
}

/// The latest announcements, or `None` when Steam cannot be reached.
pub fn fetch() -> Option<Vec<Item>> {
    let url = std::env::var("CURSED_NEWS_URL").unwrap_or_else(|_| URL.to_string());
    let text = crate::gamebanana::agent()
        .get(&url)
        .call()
        .and_then(|mut r| r.body_mut().with_config().limit(MAX_BYTES).read_to_string())
        .map_err(|e| crate::log::line(&format!("news: {e}")))
        .ok()?;
    let items = parse(&text);
    if items.is_empty() {
        crate::log::line("news: nothing usable in the answer, keeping the last ones");
    }
    (!items.is_empty()).then_some(items)
}

/// The three lines of the app's notes that Home shows: the release heading
/// (a line that is not a bullet, when bullets follow) is skipped.
pub fn notes_lines(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let skip = usize::from(lines.len() > 1 && !lines[0].trim_start().starts_with('•'));
    lines[skip..]
        .iter()
        .take(3)
        .map(|l| l.to_string())
        .collect()
}

/// What `save` kept; empty when there is none or it is damaged.
pub fn load(cache: &Path) -> Vec<Item> {
    // The file is ours but not trusted: what parse checks is checked again.
    let items: Vec<Item> = std::fs::read(cache)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    items
        .into_iter()
        .filter(|i| allowed(&i.url))
        .map(|i| Item {
            image: i.image.filter(|u| u.starts_with(&format!("{IMAGES}/"))),
            ..i
        })
        .take(3)
        .collect()
}

pub fn save(cache: &Path, items: &[Item]) {
    if let Ok(bytes) = serde_json::to_vec(items) {
        let _ = crate::config::write_atomic(cache, &bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(feed: &str, title: &str, url: &str, date: i64, contents: &str) -> serde_json::Value {
        serde_json::json!({"title": title, "url": url, "date": date, "feedname": feed, "contents": contents})
    }

    fn feed(items: &[serde_json::Value]) -> String {
        serde_json::json!({"appnews": {"newsitems": items}}).to_string()
    }

    const OK: &str =
        "https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1";

    #[test]
    fn keeps_valve_announcements_newest_three() {
        let text = feed(&[
            post("steam_community_announcements", "old", OK, 10, ""),
            post("pcgamer", "press", OK, 99, ""),
            post("steam_community_announcements", "new", OK, 40, ""),
            post("steam_community_announcements", "mid", OK, 30, ""),
            post("steam_community_announcements", "mid2", OK, 20, ""),
        ]);
        let titles: Vec<_> = parse(&text).into_iter().map(|i| i.title).collect();
        assert_eq!(titles, ["new", "mid", "mid2"]);
    }

    #[test]
    fn picture_comes_from_the_placeholder() {
        for tag in ["{STEAM_CLAN_LOC_IMAGE}", "{STEAM_CLAN_IMAGE}"] {
            let body = format!("[img]{tag}/45164767/a.png[/img]\nHi");
            let items = parse(&feed(&[post(
                "steam_community_announcements",
                "t",
                OK,
                1,
                &body,
            )]));
            assert_eq!(
                items[0].image.as_deref(),
                Some("https://clan.fastly.steamstatic.com/images/45164767/a.png")
            );
        }
        let items = parse(&feed(&[post(
            "steam_community_announcements",
            "t",
            OK,
            1,
            "[img]https://evil.example/a.png[/img]",
        )]));
        assert_eq!(items[0].image, None);
    }

    #[test]
    fn excerpt_is_plain_and_short() {
        let body = "[img]{STEAM_CLAN_LOC_IMAGE}/1/a.png[/img]\n[p]Hello [b]\\[ General ][/b]\nworld {STEAM_CLAN_IMAGE}[/p]";
        let items = parse(&feed(&[post(
            "steam_community_announcements",
            "t",
            OK,
            1,
            body,
        )]));
        assert_eq!(items[0].excerpt, "Hello [ General ] world");
        assert_eq!(
            excerpt_of("[p]Hotfix:[/p][p]- [b]Wi[/b]ngs[/p]"),
            "Hotfix: - Wings"
        );
        let long = format!("[p]{}[/p]", "é".repeat(500));
        let items = parse(&feed(&[post(
            "steam_community_announcements",
            "t",
            OK,
            1,
            &long,
        )]));
        assert_eq!(items[0].excerpt.chars().count(), 160);
    }

    /// Steam's newer form (seen 2026-12-22): the picture's address and the
    /// links are attributes of the tag.
    #[test]
    fn tags_with_attributes_are_read() {
        let body = "[p][img src=\"{STEAM_CLAN_LOC_IMAGE}/45164767/1cd0d600fc4bf4c138db1c85b4d3a93a7aafd4a1.png\"][/img][/p][p][b]THE BROKER[/b]\nSee [url=\"https://store.steampowered.com/a/rather/long/address/of/a/page\" style=\"button\"]the shop[/url] [not a tag] {n}[/p]";
        assert_eq!(
            image_of(body).as_deref(),
            Some(
                "https://clan.fastly.steamstatic.com/images/45164767/1cd0d600fc4bf4c138db1c85b4d3a93a7aafd4a1.png"
            )
        );
        assert_eq!(excerpt_of(body), "THE BROKER See the shop [not a tag] {n}");
        assert_eq!(image_of("[img src=\"https://evil.example/a.png\"]"), None);
    }

    #[test]
    fn foreign_links_are_dropped() {
        let text = feed(&[
            post(
                "steam_community_announcements",
                "http",
                "http://store.steampowered.com/x",
                3,
                "",
            ),
            post(
                "steam_community_announcements",
                "evil",
                "https://store.steampowered.com.evil.io/x",
                2,
                "",
            ),
            post(
                "steam_community_announcements",
                "good",
                "https://store.steampowered.com/x",
                1,
                "",
            ),
        ]);
        let titles: Vec<_> = parse(&text).into_iter().map(|i| i.title).collect();
        assert_eq!(titles, ["good"]);
    }

    #[test]
    fn garbage_gives_nothing() {
        for text in [
            "<html>no</html>",
            "",
            "{}",
            r#"{"appnews":{"newsitems":[{"title":"x"}]}}"#,
        ] {
            assert!(parse(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn saved_news_come_back() {
        let dir = std::env::temp_dir().join(format!("cam-news-{}", std::process::id()));
        let file = dir.join("news.json");
        let items = parse(&feed(&[post(
            "steam_community_announcements",
            "t",
            OK,
            5,
            "[b]Hi[/b]",
        )]));
        save(&file, &items);
        assert_eq!(load(&file), items);
        std::fs::write(&file, "{ nope").unwrap();
        assert!(load(&file).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tampered_cache_is_cleaned() {
        let dir = std::env::temp_dir().join(format!("cam-news-bad-{}", std::process::id()));
        let file = dir.join("news.json");
        let item = |url: &str, image: Option<&str>| Item {
            title: "t".into(),
            url: url.into(),
            date: 1,
            image: image.map(Into::into),
            excerpt: String::new(),
        };
        save(
            &file,
            &[
                item("file:///etc/passwd", None),
                item("https://store.steampowered.com.evil.io/x", None),
                item(OK, Some("https://evil.example/a.png")),
                item(
                    OK,
                    Some("https://clan.fastly.steamstatic.com/images/1/a.png"),
                ),
            ],
        );
        let got = load(&file);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].image, None);
        assert!(got[1].image.is_some());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn long_posts_stay_cheap() {
        let started = std::time::Instant::now();
        let brackets = format!("[img]x[/img]{}", "[".repeat(300_000));
        assert_eq!(excerpt_of(&brackets).chars().count(), 160);
        assert_eq!(excerpt_of(&"word ".repeat(1_000_000)).chars().count(), 160);
        assert!(started.elapsed().as_secs() < 2);
    }

    #[test]
    fn notes_skip_their_heading() {
        let notes = "Nouveautés 0.3.3\n• a\n\n• b\n• c\n• d";
        assert_eq!(notes_lines(notes), ["• a", "• b", "• c"]);
        assert_eq!(notes_lines("Just one line"), ["Just one line"]);
    }
}
