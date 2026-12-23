//! GameBanana API client: list, search, profile and downloads.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use md5::{Digest, Md5};
use serde_json::Value;

const API: &str = "https://gamebanana.com/apiv11/";
const CORE: &str = "https://api.gamebanana.com/Core/";
const GAME: u64 = 20948;
/// Sounds are a separate GameBanana model whose ids overlap with mods: we
/// shift them. Fits the UI's i32 ids.
/// shortcut: breaks if GameBanana ids ever pass one billion.
pub const SOUND_BASE: u64 = 1_000_000_000;

fn model(id: u64) -> (&'static str, u64) {
    if id >= SOUND_BASE {
        ("Sound", id - SOUND_BASE)
    } else {
        ("Mod", id)
    }
}

/// The page of a mod or a sound on the GameBanana site.
pub fn web_url(id: u64) -> String {
    let (kind, row) = model(id);
    format!("https://gamebanana.com/{}s/{row}", kind.to_lowercase())
}

pub type GbResult<T> = Result<T, String>;

#[derive(Debug, Clone)]
pub struct ModSummary {
    pub id: u64,
    pub name: String,
    pub thumb: Option<String>,
    pub category: String,
    /// Leaf category (the hero name for skins); empty when unknown.
    pub subcategory: String,
    pub downloads: u64,
    /// Shown when the download count could not be fetched.
    pub likes: u64,
    pub updated: i64,
    /// When it was first posted; 0 when unknown.
    pub added: i64,
    /// Submitter's name; empty when unknown.
    pub author: String,
    /// GameBanana hides or warns before showing it (adult or suggestive
    /// content ratings): its pictures are veiled unless the player opts out.
    pub sensitive: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GbFile {
    pub id: u64,
    pub name: String,
    pub size: u64,
    pub url: String,
    pub md5: String,
    pub added: i64,
}

#[derive(Debug, Clone)]
pub struct ModProfile {
    pub summary: ModSummary,
    pub text: String,
    pub images: Vec<String>,
    pub files: Vec<GbFile>,
    /// Preview clip of a sound mod.
    pub audio: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Popular,
    Latest,
    Updated,
}

impl Sort {
    fn alias(self) -> &'static str {
        match self {
            Self::Popular => "Generic_MostDownloaded",
            Self::Latest => "Generic_Newest",
            Self::Updated => "Generic_LatestUpdated",
        }
    }
}

/// Shared HTTP agent: one pool, 15 s timeout, identifying user agent.
pub(crate) fn agent() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
            .user_agent(concat!("cursed-apple-mod/", env!("CARGO_PKG_VERSION")))
            .build()
            .new_agent()
    })
}

fn get_text(url: &str) -> GbResult<String> {
    let mut response = agent().get(url).call().map_err(|e| e.to_string())?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())
}

/// Mods per list page (GameBanana's maximum). Search pages hold 15.
pub const PER_PAGE: u32 = 50;

/// One page of results and how many the whole query has.
pub type Page = (Vec<ModSummary>, u64);

/// `sounds` lists the audio section, which has its own categories.
pub fn list(page: u32, sort: Sort, category: Option<u64>, sounds: bool) -> GbResult<Page> {
    page_of(&get_text(&list_url(page, sort, category, sounds))?)
}

fn list_url(page: u32, sort: Sort, category: Option<u64>, sounds: bool) -> String {
    let kind = if sounds { "Sound" } else { "Mod" };
    let mut url = format!(
        "{API}{kind}/Index?_nPerpage={PER_PAGE}&_aFilters%5BGeneric_Game%5D={GAME}&_nPage={page}&_sSort={}",
        sort.alias()
    );
    if let Some(id) = category {
        url.push_str(&format!("&_aFilters%5BGeneric_Category%5D={id}"));
    }
    url
}

fn page_of(text: &str) -> GbResult<Page> {
    Ok((with_downloads(parse_list(text)?)?, parse_total(text)))
}

/// `_aMetadata._nRecordCount`: how many results the query has in all.
pub fn parse_total(text: &str) -> u64 {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|root| root.get("_aMetadata")?.get("_nRecordCount")?.as_u64())
        .unwrap_or(0)
}

/// The list endpoints have no download count: fetch it for the whole page
/// in one request to the older Core API. Best effort, the likes stay.
fn with_downloads(mut list: Vec<ModSummary>) -> GbResult<Vec<ModSummary>> {
    if list.is_empty() {
        return Ok(list);
    }
    let query: String = list
        .iter()
        .map(|m| {
            let (kind, row) = model(m.id);
            format!("itemtype[]={kind}&itemid[]={row}&fields[]=downloads&")
        })
        .collect();
    if let Ok(text) = get_text(&format!("{CORE}Item/Data?{query}return_keys=1")) {
        let counts = parse_downloads(&text);
        if counts.len() == list.len() {
            for (m, n) in list.iter_mut().zip(counts) {
                m.downloads = n;
            }
        }
    }
    Ok(list)
}

/// `[{"downloads": 123}, ...]` in request order; 0 when an item has none.
fn parse_downloads(text: &str) -> Vec<u64> {
    serde_json::from_str::<Vec<Value>>(text)
        .unwrap_or_default()
        .iter()
        .map(|item| item.get("downloads").and_then(Value::as_u64).unwrap_or(0))
        .collect()
}

/// Inside a category (a hero's skins, say) the search stays in it: names
/// that contain `query`, in the chosen order.
pub fn search(
    query: &str,
    page: u32,
    sort: Sort,
    category: Option<u64>,
    sounds: bool,
) -> GbResult<Page> {
    if category.is_some() {
        let url = list_url(page, sort, category, sounds)
            + &format!("&_aFilters%5BGeneric_Name%5D=contains,{}", encode(query));
        return page_of(&get_text(&url)?);
    }
    let kind = if sounds { "Sound" } else { "Mod" };
    let url = format!(
        "{API}Util/Search/Results?_sModelName={kind}&_idGameRow={GAME}&_sSearchString={}&_nPage={page}",
        encode(query)
    );
    page_of(&get_text(&url)?)
}

pub fn profile(id: u64) -> GbResult<ModProfile> {
    let (kind, row) = model(id);
    let mut profile = parse_profile(&get_text(&format!("{API}{kind}/{row}/ProfilePage"))?)?;
    profile.summary.id = id;
    Ok(profile)
}

pub fn categories() -> GbResult<Vec<(u64, String)>> {
    let url = format!("{API}Mod/Categories?_idGameRow={GAME}&_sSort=a_to_z&_bShowEmpty=true");
    parse_categories(&get_text(&url)?)
}

/// Child categories of `parent` (for Skins: one per hero).
pub fn subcategories(parent: u64) -> GbResult<Vec<(u64, String)>> {
    let url = format!("{API}Mod/Categories?_idCategoryRow={parent}&_sSort=a_to_z&_bShowEmpty=true");
    parse_categories(&get_text(&url)?)
}

/// Download to `dest.with_extension("part")`, verify MD5, then rename.
/// On any error neither the destination nor the part file is left behind.
/// Returned when `progress` asks to stop.
pub const CANCELLED: &str = "Cancelled";

/// `progress(done, total)` returns `false` to stop: the partial file is removed.
pub fn download(
    file: &GbFile,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> GbResult<()> {
    let part = dest.with_extension("part");
    let result = download_to(file, &part, progress);
    match result {
        Ok(()) => fs::rename(&part, dest).map_err(|e| {
            let _ = fs::remove_file(&part);
            e.to_string()
        }),
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

fn download_to(
    file: &GbFile,
    part: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> GbResult<()> {
    // The agent's 15 s budget covers the whole body: a big mod on a slow line
    // would be cut. Downloads only give up after 30 s without any data.
    let mut response = agent()
        .get(&file.url)
        .config()
        .timeout_global(None)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .call()
        .map_err(|e| e.to_string())?;
    let total = response.body().content_length().unwrap_or(file.size);
    // A body far past what GameBanana announced is not the mod: stop before
    // it fills the disk. Sizes there are close but not always exact.
    const MAX: u64 = 8 * 1024 * 1024 * 1024;
    let limit = if file.size > 0 {
        (file.size.saturating_mul(2) + 16 * 1024 * 1024).min(MAX)
    } else {
        MAX
    };
    let mut reader = response.body_mut().as_reader();

    let mut out = fs::File::create(part).map_err(|e| e.to_string())?;
    let mut hasher = Md5::new();
    let mut done = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
        hasher.update(&buffer[..n]);
        done += n as u64;
        if done > limit {
            return Err(format!("{} is larger than GameBanana says", file.name));
        }
        if !progress(done, total) {
            return Err(CANCELLED.into());
        }
    }
    drop(out);

    let actual = hex(hasher.finalize().as_slice());
    if !file.md5.is_empty() && !actual.eq_ignore_ascii_case(&file.md5) {
        return Err(format!(
            "MD5 mismatch for {}: expected {}, got {actual}",
            file.name, file.md5
        ));
    }
    Ok(())
}

/// Lowercase hex encoding (module-local to avoid a hex dependency).
pub(crate) fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn parse_list(text: &str) -> GbResult<Vec<ModSummary>> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?;
    let records = root
        .get("_aRecords")
        .and_then(Value::as_array)
        .or_else(|| root.as_array())
        .ok_or("unexpected list JSON")?;
    Ok(records.iter().filter_map(summary_from).collect())
}

pub fn parse_profile(text: &str) -> GbResult<ModProfile> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?;
    let summary = summary_from(&root).ok_or("profile JSON without _idRow/_sName")?;
    Ok(ModProfile {
        summary,
        text: strip_html(root.get("_sText").and_then(Value::as_str).unwrap_or("")),
        images: image_urls(root.get("_aPreviewMedia")),
        audio: root
            .get("_aPreviewMedia")
            .and_then(|m| m.get("_aMetadata"))
            .and_then(|m| m.get("_sAudioUrl"))
            .and_then(Value::as_str)
            .filter(|url| url.starts_with("https://files.gamebanana.com/"))
            .map(str::to_string),
        files: root
            .get("_aFiles")
            .and_then(Value::as_array)
            .map(|files| files.iter().filter_map(file_from).collect())
            .unwrap_or_default(),
    })
}

pub fn parse_categories(text: &str) -> GbResult<Vec<(u64, String)>> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?;
    let records = root
        .get("_aRecords")
        .and_then(Value::as_array)
        .or_else(|| root.as_array())
        .ok_or("unexpected categories JSON")?;
    Ok(records
        .iter()
        .filter_map(|category| {
            Some((
                category.get("_idRow")?.as_u64()?,
                category.get("_sName")?.as_str()?.to_string(),
            ))
        })
        .collect())
}

fn summary_from(record: &Value) -> Option<ModSummary> {
    let mut id = record.get("_idRow")?.as_u64()?;
    if record.get("_sModelName").and_then(Value::as_str) == Some("Sound") {
        id += SOUND_BASE;
    }
    let name = record.get("_sName")?.as_str()?.to_string();
    let category = ["_aRootCategory", "_aSuperCategory", "_aCategory"]
        .iter()
        .find_map(|key| record.get(*key)?.get("_sName")?.as_str())
        .unwrap_or("")
        .to_string();
    let subcategory = record
        .get("_aCategory")
        .and_then(|c| c.get("_sName"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let downloads = record
        .get("_nDownloadCount")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let likes = record
        .get("_nLikeCount")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let updated = ["_tsDateUpdated", "_tsDateModified", "_tsDateAdded"]
        .iter()
        .find_map(|key| record.get(*key)?.as_i64())
        .unwrap_or(0);
    let added = record
        .get("_tsDateAdded")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let author = record
        .get("_aSubmitter")
        .and_then(|s| s.get("_sName"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Some(ModSummary {
        id,
        name,
        author,
        sensitive: sensitive(record),
        thumb: thumb_url(record.get("_aPreviewMedia")),
        category,
        subcategory,
        downloads,
        likes,
        updated,
        added,
    })
}

/// `_sInitialVisibility` is "show", "warn" or "hide": GameBanana's own call
/// from the content ratings the submitter ticked (nudity hides, skimpy
/// attire warns, crude language still shows).
fn sensitive(record: &Value) -> bool {
    matches!(
        record.get("_sInitialVisibility").and_then(Value::as_str),
        Some("warn" | "hide")
    )
}

fn file_from(value: &Value) -> Option<GbFile> {
    Some(GbFile {
        id: value.get("_idRow")?.as_u64()?,
        name: value.get("_sFile")?.as_str()?.to_string(),
        size: value.get("_nFilesize").and_then(Value::as_u64).unwrap_or(0),
        url: value.get("_sDownloadUrl")?.as_str()?.to_string(),
        md5: value
            .get("_sMd5Checksum")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        added: value
            .get("_tsDateAdded")
            .and_then(Value::as_i64)
            .unwrap_or(0),
    })
}

fn thumb_url(media: Option<&Value>) -> Option<String> {
    let image = media?.get("_aImages")?.as_array()?.first()?;
    let base = image.get("_sBaseUrl")?.as_str()?;
    let file = image
        .get("_sFile220")
        .and_then(Value::as_str)
        .or_else(|| image.get("_sFile").and_then(Value::as_str))?;
    Some(format!("{base}/{file}"))
}

fn image_urls(media: Option<&Value>) -> Vec<String> {
    media
        .and_then(|media| media.get("_aImages"))
        .and_then(Value::as_array)
        .map(|images| {
            images
                .iter()
                .filter_map(|image| {
                    let base = image.get("_sBaseUrl")?.as_str()?;
                    let file = image.get("_sFile")?.as_str()?;
                    Some(format!("{base}/{file}"))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Strip tags and the usual entities, collapse whitespace.
fn strip_html(input: &str) -> String {
    let mut text = String::with_capacity(input.len());
    let mut tag = String::new();
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let name: String = tag
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect::<String>()
                    .to_ascii_lowercase();
                // Blocks and line breaks keep the paragraphs apart.
                let breaks = matches!(
                    name.as_str(),
                    "br" | "p" | "div" | "li" | "ul" | "ol" | "h1" | "h2" | "h3" | "h4" | "hr"
                );
                text.push(if breaks { '\n' } else { ' ' });
            }
            _ if in_tag => tag.push(ch),
            _ => text.push(ch),
        }
    }
    let text = text
        .replace("&nbsp;", " ")
        .replace('\u{a0}', " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    let text = text.replace("&amp;", "&");
    // Spaces collapse inside a line; empty lines go.
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    /// A download slower than the API timeout must still finish.
    /// Slow (~21 s): `cargo test slow_download -- --ignored`.
    #[test]
    #[ignore]
    fn slow_download_finishes() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\n")
                .unwrap();
            for byte in b"abcdefgh" {
                stream.write_all(&[*byte]).unwrap();
                stream.flush().unwrap();
                thread::sleep(Duration::from_secs(3));
            }
        });
        let tmp = tempfile::tempdir().unwrap();
        let file = GbFile {
            id: 1,
            name: "slow.zip".into(),
            size: 8,
            url: format!("http://127.0.0.1:{port}/slow.zip"),
            md5: String::new(),
            added: 0,
        };
        let dest = tmp.path().join("slow.zip");
        download(&file, &dest, &mut |_, _| true).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"abcdefgh");
    }

    #[test]
    fn parses_list_fixture() {
        let list = parse_list(include_str!("../tests/fixtures/gb_list.json")).unwrap();
        assert!(!list.is_empty());
        for summary in &list {
            assert!(summary.id > 0);
            assert!(!summary.name.is_empty());
            assert!(summary.updated > 0);
        }
        assert!(list.iter().any(|s| s.thumb.is_some()));
        assert!(list.iter().any(|s| !s.category.is_empty()));
        assert!(list.iter().any(|s| s.author == "civo"));
        assert_eq!(
            parse_total(include_str!("../tests/fixtures/gb_list.json")),
            7451
        );
        assert_eq!(parse_total("[]"), 0);
    }

    #[test]
    fn parses_search_fixture() {
        let list = parse_list(include_str!("../tests/fixtures/gb_search.json")).unwrap();
        assert!(list.len() >= 5);
        assert!(list.iter().any(|s| s.name.to_lowercase().contains("haze")));
        // A real answer: two "warn" and two "hide" among the records.
        assert_eq!(list.iter().filter(|s| s.sensitive).count(), 4);
    }

    #[test]
    fn parses_profile_files() {
        let profile = parse_profile(include_str!("../tests/fixtures/gb_profile.json")).unwrap();
        assert_eq!(profile.summary.id, 691764);
        assert_eq!(profile.summary.category, "Skins");
        assert!(!profile.files.is_empty());
        for file in &profile.files {
            assert!(file.url.starts_with("https://"));
            assert_eq!(file.md5.len(), 32);
            assert!(file.size > 0);
        }
        assert!(!profile.images.is_empty());
    }

    #[test]
    fn warned_and_hidden_mods_are_sensitive() {
        let list = parse_list(
            r#"{"_aRecords": [
                {"_idRow": 1, "_sName": "a", "_sInitialVisibility": "show"},
                {"_idRow": 2, "_sName": "b", "_sInitialVisibility": "warn"},
                {"_idRow": 3, "_sName": "c", "_sInitialVisibility": "hide"},
                {"_idRow": 4, "_sName": "d"}
            ]}"#,
        )
        .unwrap();
        let flags: Vec<bool> = list.iter().map(|s| s.sensitive).collect();
        assert_eq!(flags, [false, true, true, false]);
    }

    #[test]
    fn parses_categories_fixture() {
        let categories =
            parse_categories(include_str!("../tests/fixtures/categories.json")).unwrap();
        assert_eq!(categories.len(), 8);
        assert!(categories.iter().any(|(_, name)| name == "Skins"));
    }

    #[test]
    fn strips_html() {
        assert_eq!(
            strip_html("<p>Hello <b>haze</b>&nbsp;skin &amp; more</p>"),
            "Hello haze skin & more"
        );
        assert_eq!(
            strip_html(
                "Intro<br><br>Install:<ul><li>one</li><li>two <i>2</i></li></ul><p>a &lt; b</p>"
            ),
            "Intro\nInstall:\none\ntwo 2\na < b"
        );
    }

    #[test]
    fn cancelled_download_leaves_nothing() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            let body = vec![7u8; 1 << 20];
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
            stream.write_all(head.as_bytes()).unwrap();
            let _ = stream.write_all(&body);
        });
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("mod.zip");
        let file = GbFile {
            id: 1,
            name: "mod.zip".into(),
            size: 1 << 20,
            url: format!("http://{addr}/mod.zip"),
            md5: String::new(),
            added: 0,
        };
        let mut calls = 0;
        let result = download(&file, &dest, &mut |_, _| {
            calls += 1;
            calls < 3
        });
        assert_eq!(result, Err(CANCELLED.to_string()));
        assert_eq!(calls, 3, "stops at the chunk that asked");
        assert!(!dest.exists() && !dest.with_extension("part").exists());
    }

    #[test]
    fn download_far_larger_than_announced_is_cut_and_leaves_nothing() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
            let chunk = [0u8; 64 * 1024];
            // 20 MiB, against an announced 1 KiB (limit: 2 KiB + 16 MiB).
            for _ in 0..320 {
                if stream.write_all(&chunk).is_err() {
                    return;
                }
            }
        });
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("mod.zip");
        let file = GbFile {
            id: 1,
            name: "mod.zip".into(),
            size: 1024,
            url: format!("http://{addr}/mod.zip"),
            md5: String::new(),
            added: 0,
        };
        let mut progress = |_, _| true;
        let err = download(&file, &dest, &mut progress).unwrap_err();
        assert!(err.contains("larger"), "{err}");
        assert!(!dest.exists() && !dest.with_extension("part").exists());
    }

    #[test]
    fn download_bad_md5_leaves_nothing() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let payload = b"not a real skin".to_vec();
        let body = payload.clone();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        });

        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("mod.zip");
        let file = GbFile {
            id: 1,
            name: "mod.zip".into(),
            size: payload.len() as u64,
            url: format!("http://{addr}/mod.zip"),
            md5: "00000000000000000000000000000000".into(),
            added: 0,
        };
        let mut progress = |_, _| true;
        assert!(download(&file, &dest, &mut progress).is_err());
        assert!(!dest.exists());
        assert!(!dest.with_extension("part").exists());
    }

    #[test]
    fn sound_ids_never_collide_with_mods() {
        let list = parse_list(r#"{"_aRecords":[{"_idRow":84658,"_sModelName":"Sound","_sName":"a"},{"_idRow":84658,"_sModelName":"Mod","_sName":"b"}]}"#).unwrap();
        assert_eq!(list[0].id, SOUND_BASE + 84658);
        assert_eq!(model(list[0].id), ("Sound", 84658));
        assert_eq!(model(list[1].id), ("Mod", 84658));
        assert_eq!(web_url(list[0].id), "https://gamebanana.com/sounds/84658");
        assert_eq!(web_url(list[1].id), "https://gamebanana.com/mods/84658");
    }

    #[test]
    fn parses_download_counts() {
        let text = r#"[{"downloads": 474272}, {"downloads": null}, {"downloads": 3025}]"#;
        assert_eq!(parse_downloads(text), vec![474272, 0, 3025]);
        assert!(parse_downloads("error").is_empty());
    }

    #[test]
    #[ignore = "network"]
    fn search_stays_in_a_heros_skins() {
        let find =
            |list: &[(u64, String)], name: &str| list.iter().find(|c| c.1 == name).unwrap().0;
        let skins = find(&categories().unwrap(), "Skins");
        let haze = find(&subcategories(skins).unwrap(), "Haze");
        let (found, total) = search("hair", 1, Sort::Popular, Some(haze), false).unwrap();
        assert!(total > 0 && total < 30, "{total}");
        assert!(found.iter().all(|m| m.name.to_lowercase().contains("hair")));
    }
}
