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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub title: String,
    pub url: String,
    pub date: i64,
    pub image: Option<String>,
    pub excerpt: String,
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
                url: HOSTS
                    .iter()
                    .any(|h| url.starts_with(h))
                    .then(|| url.to_string())?,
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

/// The first `[img]` of a post, as a real address on Steam's picture server.
fn image_of(contents: &str) -> Option<String> {
    let start = contents.find("[img]")? + 5;
    let path = contents[start..start + contents[start..].find("[/img]")?].trim();
    let path = path
        .strip_prefix("{STEAM_CLAN_LOC_IMAGE}")
        .or_else(|| path.strip_prefix("{STEAM_CLAN_IMAGE}"))?;
    let url = format!("{IMAGES}{path}");
    (path.starts_with('/') && !url.contains(char::is_whitespace)).then_some(url)
}

/// The post's words with BBCode, `{PLACEHOLDERS}` and line breaks removed.
fn excerpt_of(contents: &str) -> String {
    let mut text = contents.to_string();
    while let Some(start) = text.find("[img]") {
        let end = text[start..]
            .find("[/img]")
            .map_or(text.len(), |e| start + e + 6);
        text.replace_range(start..end, "");
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let close = chars[i..].iter().position(|&c| c == ']' || c == '}');
        let inner = |len: usize| chars[i + 1..i + len].iter().collect::<String>();
        let skip = match (chars[i], close) {
            ('\\', _) if matches!(chars.get(i + 1), Some('[' | ']')) => {
                out.push(chars[i + 1]);
                2
            }
            ('[', Some(n)) if n <= 40 && is_tag(&inner(n)) => n + 1,
            ('{', Some(n)) if n <= 40 && is_placeholder(&inner(n)) => n + 1,
            (c, _) => {
                out.push(c);
                1
            }
        };
        i += skip;
    }
    let text = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= EXCERPT {
        return text;
    }
    // Cut on a character boundary, with a mark that something follows.
    text.chars().take(EXCERPT - 1).collect::<String>() + "…"
}

fn is_tag(s: &str) -> bool {
    let name = s.strip_prefix('/').unwrap_or(s);
    let name = name.split('=').next().unwrap_or_default();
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
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|e| crate::log::line(&format!("news: {e}")))
        .ok()?;
    let items = parse(&text);
    if items.is_empty() {
        crate::log::line("news: nothing usable in the answer, keeping the last ones");
    }
    (!items.is_empty()).then_some(items)
}

/// What `save` kept; empty when there is none or it is damaged.
pub fn load(cache: &Path) -> Vec<Item> {
    std::fs::read(cache)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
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
}
