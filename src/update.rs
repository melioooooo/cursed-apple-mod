//! Find, download and install newer releases. Only the app's own binary is
//! replaced, and a download must match the release's SHA-256 checksum before
//! it can touch anything.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

const REPO: &str = "https://api.github.com/repos/melioooooo/cursed-apple-mod";
const SUMS: &str = "SHA256SUMS";

/// Where `/latest` and `/tags/vX` live. In debug builds `CURSED_UPDATE_API`
/// points the app at a local mock (dev aid and end-to-end tests), e.g.
/// `http://127.0.0.1:8000`; a published build ignores it.
fn api_root() -> String {
    #[cfg(debug_assertions)]
    if let Ok(root) = std::env::var("CURSED_UPDATE_API") {
        return root.trim_end_matches('/').to_string();
    }
    format!("{REPO}/releases")
}

/// Only GitHub may serve an update (the API, the release page, the
/// downloads). A debug build with a mock API accepts any host.
fn trusted_host(url: &str) -> bool {
    #[cfg(debug_assertions)]
    if std::env::var_os("CURSED_UPDATE_API").is_some() {
        return true;
    }
    // The tests' own mock servers.
    #[cfg(test)]
    if url.starts_with("http://127.0.0.1:") {
        return true;
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    // A `user@host`, `host:port` or escaped form is never one of GitHub's.
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
    {
        return false;
    }
    ["github.com", "githubusercontent.com"]
        .iter()
        .any(|ok| host == *ok || host.ends_with(&format!(".{ok}")))
}

/// The raw binary attached to releases for this platform (the one the
/// updater downloads in place). Installers have other names.
pub fn asset_name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("cursed-apple-mod-linux-x86_64"),
        ("windows", "x86_64") => Some("cursed-apple-mod-windows-x86_64.exe"),
        _ => None,
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize, Clone, Debug)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// A newer release, with the files the updater needs for this platform.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub version: String,
    pub page_url: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub sums_url: Option<String>,
}

fn find_asset(assets: &[Asset], name: &str) -> Option<String> {
    assets
        .iter()
        .find(|a| a.name == name)
        .map(|a| a.browser_download_url.clone())
}

/// The newest release as an [`Offer`] when it is newer than `current`, or
/// `None`. Network or parse failures just mean "nothing new".
pub fn latest() -> Option<Offer> {
    if !trusted_host(&api_root()) {
        return None;
    }
    let text = crate::gamebanana::agent()
        .get(&format!("{}/latest", api_root()))
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;
    parse_release(&text, env!("CARGO_PKG_VERSION"))
}

/// Pure part of [`latest`]: a release JSON body for `current`.
pub fn parse_release(text: &str, current: &str) -> Option<Offer> {
    let release: Release = serde_json::from_str(text).ok()?;
    if !is_newer(&release.tag_name, current) {
        return None;
    }
    let asset_name = asset_name().map(str::to_string);
    Some(Offer {
        version: release.tag_name.trim_start_matches('v').to_string(),
        page_url: release.html_url,
        asset_url: asset_name
            .as_deref()
            .and_then(|name| find_asset(&release.assets, name)),
        sums_url: find_asset(&release.assets, SUMS),
        asset_name,
    })
}

/// Show the release notes when the app starts on a version newer than the one
/// last launched. Never on the very first launch (onboarding is enough).
pub fn should_show(last_seen: Option<&str>, current: &str, first_run: bool) -> bool {
    !first_run && last_seen.is_some_and(|last| is_newer(current, last))
}

/// Release notes for `version` as plain text, or `None` when offline or empty.
pub fn notes(version: &str, french: bool) -> Option<String> {
    let text = crate::gamebanana::agent()
        .get(&format!("{}/tags/v{version}", api_root()))
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;
    let release: ReleaseBody = serde_json::from_str(&text).ok()?;
    let plain = plain_notes(in_language(release.body.as_deref()?, french));
    (!plain.is_empty()).then_some(plain)
}

#[derive(Deserialize)]
struct ReleaseBody {
    #[serde(default)]
    body: Option<String>,
}

/// Notes hold an English part, then a French one under `## Nouveautés…`. Older
/// releases have one language only: they are shown whole.
fn in_language(body: &str, french: bool) -> &str {
    match body.find("\n## Nouveautés") {
        Some(at) if french => &body[at..],
        Some(at) => &body[..at],
        None => body,
    }
}

/// GitHub release Markdown reduced to what the window shows: headings lose
/// their `#`, `*` and `-` list items become `•`, `**bold**` and `` `code` ``
/// lose their marks.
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
        lines.push(line.replace("**", "").replace('`', ""));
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

// --- SHA-256 (FIPS 180-4) -------------------------------------------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Streaming SHA-256. No dependency needed just to check one download.
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffered: usize,
    length: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buffer: [0; 64],
            buffered: 0,
            length: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.length = self.length.wrapping_add(data.len() as u64);
        if self.buffered > 0 {
            let take = (64 - self.buffered).min(data.len());
            self.buffer[self.buffered..self.buffered + take].copy_from_slice(&data[..take]);
            self.buffered += take;
            data = &data[take..];
            if self.buffered == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffered = 0;
            }
        }
        while data.len() >= 64 {
            let (head, rest) = data.split_at(64);
            let block: [u8; 64] = head.try_into().unwrap();
            self.compress(&block);
            data = rest;
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffered = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bits = self.length.wrapping_mul(8);
        self.buffer[self.buffered] = 0x80;
        self.buffered += 1;
        if self.buffered > 56 {
            for b in &mut self.buffer[self.buffered..] {
                *b = 0;
            }
            let block = self.buffer;
            self.compress(&block);
            self.buffered = 0;
        }
        for b in &mut self.buffer[self.buffered..56] {
            *b = 0;
        }
        self.buffer[56..64].copy_from_slice(&bits.to_be_bytes());
        let block = self.buffer;
        self.compress(&block);
        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
}

#[cfg(test)]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    crate::gamebanana::hex(&hasher.finalize())
}

// --- Download and install -------------------------------------------------

/// `SHA256SUMS` lines: `<64 hex>  <name>` (or ` *<name>`). Bad lines skipped.
pub fn parse_sums(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((hash, name)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let hash = hash.trim();
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let name = name.trim_start().trim_start_matches('*');
        if name.is_empty() {
            continue;
        }
        out.push((name.to_string(), hash.to_ascii_lowercase()));
    }
    out
}

fn part_path(dest: &Path) -> PathBuf {
    let mut name = dest
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".part");
    dest.with_file_name(name)
}

/// Download the platform binary of `offer` to `dest`, after checking its
/// SHA-256 against the release's `SHA256SUMS`. `progress(done, total)` gets
/// `total == 0` when the server does not say the size. No file is left
/// behind on error.
pub fn download(
    offer: &Offer,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(), String> {
    let name = offer
        .asset_name
        .as_deref()
        .ok_or("no automatic update for this platform")?;
    let asset_url = offer
        .asset_url
        .as_deref()
        .ok_or("the release has no update file for this platform")?;
    let sums_url = offer
        .sums_url
        .as_deref()
        .ok_or("the release has no checksum file")?;
    if !trusted_host(asset_url) || !trusted_host(sums_url) {
        return Err("the update is not hosted on GitHub".into());
    }
    let sums = crate::gamebanana::agent()
        .get(sums_url)
        .header("Accept", "application/octet-stream")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let expected = parse_sums(&sums)
        .into_iter()
        .find(|(entry, _)| entry == name)
        .map(|(_, hash)| hash)
        .ok_or_else(|| format!("no checksum for {name} in {SUMS}"))?;
    let part = part_path(dest);
    match download_to(asset_url, &part, &expected, progress) {
        Ok(()) => fs::rename(&part, dest).map_err(|e| {
            let _ = fs::remove_file(&part);
            format!("could not save the update: {e}")
        }),
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

fn download_to(
    url: &str,
    part: &Path,
    expected: &str,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(), String> {
    // As for mod downloads: the 15 s budget of the shared agent would cut a
    // slow line, so only give up after 30 s without any data.
    let mut response = crate::gamebanana::agent()
        .get(url)
        .config()
        .timeout_global(None)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .call()
        .map_err(|e| e.to_string())?;
    let total = response.body().content_length().unwrap_or(0);
    let mut reader = response.body_mut().as_reader();
    let mut out = fs::File::create(part).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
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
        progress(done, total);
    }
    drop(out);
    let actual = crate::gamebanana::hex(&hasher.finalize());
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(format!(
            "checksum mismatch for the update: expected {expected}, got {actual}"
        ));
    }
    Ok(())
}

/// Put `downloaded` in place of `exe` (Linux: atomic rename) and make sure
/// the app starts again after this process (`pid`) exits.
pub fn install(downloaded: &Path, exe: &Path, pid: u32) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        replace_binary(downloaded, exe)?;
        spawn_restart_linux(exe, pid)?;
        Ok(())
    }
    #[cfg(windows)]
    {
        spawn_restart_windows(downloaded, exe, pid)?;
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = (downloaded, exe, pid);
        Err("automatic update is not supported on this system".into())
    }
}

/// Unix replacement: executable permissions, then a rename over the running
/// binary (allowed: the old file stays alive until the process exits).
#[cfg(unix)]
fn replace_binary(downloaded: &Path, exe: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(downloaded, fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("could not make the update executable: {e}"))?;
    fs::rename(downloaded, exe).map_err(|e| format!("could not replace {}: {e}", exe.display()))
}

/// Wait for this process to exit (it holds the single-instance port), then
/// start the new binary. Detached: no inherited pipes or terminal.
#[cfg(target_os = "linux")]
fn spawn_restart_linux(exe: &Path, pid: u32) -> Result<(), String> {
    use std::process::{Command, Stdio};
    let script = r#"i=0; while kill -0 "$1" 2>/dev/null && [ "$i" -lt 300 ]; do sleep 0.1; i=$((i+1)); done; exec "$2""#;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("sh")
        .arg(pid.to_string())
        .arg(exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|e| format!("could not restart the app: {e}"))
}

/// What a failed Windows update left in `dir` (the script runs after the app
/// has quit, so this is the next launch's job). The file is removed.
pub fn take_failed_install(dir: &Path) -> Option<String> {
    // Only the Windows updater writes these files.
    if cfg!(windows) {
        failed_install_in(dir)
    } else {
        None
    }
}

fn failed_install_in(dir: &Path) -> Option<String> {
    use std::io::Read;
    let mut found = None;
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // `DirEntry::file_type` does not follow symlinks.
        let plain = entry.file_type().is_ok_and(|t| t.is_file());
        if plain && name.starts_with("cursed-apple-mod-update-") && name.ends_with(".err") {
            let mut text = String::new();
            if let Ok(f) = fs::File::open(entry.path()) {
                let mut bytes = Vec::new();
                let _ = f.take(4096).read_to_end(&mut bytes);
                text = String::from_utf8_lossy(&bytes).into_owned();
            }
            let _ = fs::remove_file(entry.path());
            found = found.or(Some(text.trim().to_string()));
        }
    }
    found
}

/// Windows refuses to overwrite a running `.exe`: a hidden PowerShell script
/// waits for this process to exit, moves the download into place and starts
/// it. On failure it leaves the error next to the script (and the old exe is
/// untouched).
#[cfg(windows)]
fn spawn_restart_windows(downloaded: &Path, exe: &Path, pid: u32) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let ps1 = std::env::temp_dir().join(format!("cursed-apple-mod-update-{pid}.ps1"));
    let err = ps1.with_extension("err");
    let quote = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let (ps1q, errq, newq, exeq) = (quote(&ps1), quote(&err), quote(downloaded), quote(exe));
    let script = format!(
        "$ErrorActionPreference = 'Stop'\r\n\
         try {{\r\n\
         \x20 $deadline = (Get-Date).AddSeconds(30)\r\n\
         \x20 while ((Get-Process -Id {pid} -ErrorAction SilentlyContinue) -and ((Get-Date) -lt $deadline)) {{ Start-Sleep -Milliseconds 100 }}\r\n\
         \x20 Start-Sleep -Milliseconds 250\r\n\
         \x20 Move-Item -LiteralPath '{newq}' -Destination '{exeq}' -Force\r\n\
         \x20 Start-Process -FilePath '{exeq}'\r\n\
         }} catch {{\r\n\
         \x20 Set-Content -LiteralPath '{errq}' -Value $_.Exception.Message\r\n\
         }}\r\n\
         Remove-Item -LiteralPath '{ps1q}' -Force -ErrorAction SilentlyContinue\r\n"
    );
    // With a BOM: PowerShell 5 reads a bare UTF-8 script as ANSI, which breaks
    // a path like C:\Users\Élio.
    fs::write(&ps1, format!("\u{feff}{script}"))
        .map_err(|e| format!("could not write the update script: {e}"))?;
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&ps1)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
        .map_err(|e| format!("could not restart the app: {e}"))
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
    fn only_github_hosts_may_serve_an_update() {
        assert!(trusted_host("https://api.github.com/repos/a/b/releases"));
        assert!(trusted_host(
            "https://github.com/a/b/releases/download/v1/x"
        ));
        assert!(trusted_host("https://objects.githubusercontent.com/x?y=1"));
        assert!(!trusted_host("http://github.com/x"));
        assert!(!trusted_host("https://evilgithub.com/x"));
        assert!(!trusted_host("https://github.com.evil.test/x"));
        assert!(!trusted_host("https://github.com@evil.test/x"));
        assert!(!trusted_host("https://example.test/x"));
        assert!(!trusted_host("https://evil.test\\.github.com/x"));
        assert!(!trusted_host("https://evil%2F.github.com/x"));
        assert!(!trusted_host("https://user@github.com/x"));
    }

    #[test]
    fn a_failed_install_is_reported_once() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(failed_install_in(tmp.path()), None);
        fs::write(tmp.path().join("other.err"), "x").unwrap();
        let err = tmp.path().join("cursed-apple-mod-update-42.err");
        fs::write(&err, "Access denied\r\n").unwrap();
        assert_eq!(
            failed_install_in(tmp.path()).as_deref(),
            Some("Access denied")
        );
        assert!(!err.exists());
        assert_eq!(failed_install_in(tmp.path()), None);
    }

    #[test]
    fn shows_notes_after_an_update_only() {
        assert!(!should_show(None, "0.2.0", false));
        assert!(should_show(Some("0.1.5"), "0.2.0", false));
        assert!(!should_show(Some("0.2.0"), "0.2.0", false));
        assert!(!should_show(Some("0.1.5"), "0.2.0", true));
    }

    #[test]
    fn notes_come_in_the_player_s_language() {
        let both = "## What's new in v1\n- Faster\n\n## Nouveautés de la v1\n- Plus rapide";
        assert_eq!(
            plain_notes(in_language(both, false)),
            "What's new in v1\n• Faster"
        );
        assert_eq!(
            plain_notes(in_language(both, true)),
            "Nouveautés de la v1\n• Plus rapide"
        );
        let one = "## Nouveautés de la v0\n- Corrigé";
        assert_eq!(in_language(one, false), one);
    }

    #[test]
    fn plain_notes_on_a_sample_body() {
        let body = "# v0.2.0\r\n\r\n## Highlights\r\n- Profiles: keep a setup per mood\r\n* Trash: undo a removal\r\n\r\n   - indented note\r\nFixed the updater.  \r\n";
        assert_eq!(
            plain_notes(body),
            "v0.2.0\n\nHighlights\n• Profiles: keep a setup per mood\n• Trash: undo a removal\n\n   • indented note\nFixed the updater."
        );
        assert_eq!(plain_notes("\n\n"), "");
        assert_eq!(
            plain_notes("**Tes données**\n- `library.json` est gardé"),
            "Tes données\n• library.json est gardé"
        );
    }

    #[test]
    fn sha256_matches_known_answers() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // One byte at a time exercises buffering across block boundaries.
        let million = vec![b'a'; 1_000_000];
        let mut streaming = Sha256::new();
        for chunk in million.chunks(7) {
            streaming.update(chunk);
        }
        assert_eq!(
            crate::gamebanana::hex(&streaming.finalize()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn parses_sha256sums_lines() {
        let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let text = format!(
            "# comment\n{hash}  cursed-apple-mod-linux-x86_64\n{hash} *other-file\nnot a line\n{}\n",
            "z".repeat(64)
        );
        let sums = parse_sums(&text);
        assert_eq!(
            sums,
            vec![
                (
                    "cursed-apple-mod-linux-x86_64".to_string(),
                    hash.to_string()
                ),
                ("other-file".to_string(), hash.to_string()),
            ]
        );
    }

    #[test]
    fn release_offer_picks_the_platform_binary_and_sums() {
        let name = asset_name().expect("tests run on a supported platform");
        let json = format!(
            r#"{{
                "tag_name": "v0.9.0",
                "html_url": "https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.9.0",
                "assets": [
                    {{"name": "cursed-apple-mod-setup-windows-x86_64.exe", "browser_download_url": "https://example.test/setup"}},
                    {{"name": "{name}", "browser_download_url": "https://example.test/bin"}},
                    {{"name": "SHA256SUMS", "browser_download_url": "https://example.test/sums"}}
                ]
            }}"#
        );
        let offer = parse_release(&json, "0.2.3").unwrap();
        assert_eq!(offer.version, "0.9.0");
        assert_eq!(
            offer.page_url,
            "https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.9.0"
        );
        assert_eq!(offer.asset_name.as_deref(), Some(name));
        assert_eq!(offer.asset_url.as_deref(), Some("https://example.test/bin"));
        assert_eq!(offer.sums_url.as_deref(), Some("https://example.test/sums"));
        assert_eq!(parse_release(&json, "0.9.0"), None);
        assert_eq!(parse_release(&json, "1.0.0"), None);
        let no_sums = json.replace("SHA256SUMS", "something-else");
        assert_eq!(parse_release(&no_sums, "0.2.3").unwrap().sums_url, None);
        assert_eq!(parse_release("not json", "0.2.3"), None);
    }

    /// Tiny one-shot-per-route HTTP server for the download tests.
    fn serve(routes: Vec<(&'static str, Vec<u8>)>) -> (String, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            for (path, body) in routes {
                let (mut stream, _) = listener.accept().unwrap();
                let mut seen = Vec::new();
                let mut buf = [0u8; 512];
                while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = stream.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    seen.extend_from_slice(&buf[..n]);
                }
                let seen = String::from_utf8_lossy(&seen);
                assert!(seen.starts_with(&format!("GET {path} ")), "{seen}");
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(head.as_bytes()).unwrap();
                stream.write_all(&body).unwrap();
                let _ = stream.flush();
            }
        });
        (format!("http://127.0.0.1:{port}"), handle)
    }

    fn offer_for(base: &str) -> Offer {
        let name = asset_name().expect("tests run on a supported platform");
        Offer {
            version: "0.9.0".into(),
            page_url: "https://example.test/release".into(),
            asset_name: Some(name.to_string()),
            asset_url: Some(format!("{base}/download")),
            sums_url: Some(format!("{base}/sums")),
        }
    }

    fn part_of(dest: &Path) -> PathBuf {
        part_path(dest)
    }

    #[test]
    fn download_verifies_hash_and_reports_progress() {
        let asset = b"a brand new binary".to_vec();
        let name = asset_name().unwrap();
        let sums = format!("{}  {name}\n", sha256_hex(&asset)).into_bytes();
        let (base, server) = serve(vec![("/sums", sums), ("/download", asset.clone())]);
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("update.bin");
        let mut seen = Vec::new();
        let mut progress = |done: u64, total: u64| seen.push((done, total));
        download(&offer_for(&base), &dest, &mut progress).unwrap();
        server.join().unwrap();
        assert_eq!(fs::read(&dest).unwrap(), asset);
        assert!(!part_of(&dest).exists());
        assert_eq!(seen.last(), Some(&(asset.len() as u64, asset.len() as u64)));
    }

    #[test]
    fn download_refuses_a_bad_checksum_and_leaves_nothing() {
        let asset = b"tampered binary".to_vec();
        let name = asset_name().unwrap();
        let sums = format!("{}  {name}\n", "0".repeat(64)).into_bytes();
        let (base, server) = serve(vec![("/sums", sums), ("/download", asset)]);
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("update.bin");
        let err = download(&offer_for(&base), &dest, &mut |_, _| {}).unwrap_err();
        server.join().unwrap();
        assert!(err.contains("checksum mismatch"), "{err}");
        assert!(!dest.exists());
        assert!(!part_of(&dest).exists());
    }

    #[test]
    fn download_refuses_when_the_checksum_is_missing() {
        let sums =
            b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  other\n".to_vec();
        let (base, server) = serve(vec![("/sums", sums)]);
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("update.bin");
        let err = download(&offer_for(&base), &dest, &mut |_, _| {}).unwrap_err();
        server.join().unwrap();
        assert!(err.contains("no checksum"), "{err}");
        assert!(!dest.exists());
    }

    #[cfg(unix)]
    #[test]
    fn replace_binary_swaps_the_file_and_makes_it_executable() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("cursed-apple-mod");
        let new = tmp.path().join("cursed-apple-mod.new");
        fs::write(&exe, b"old").unwrap();
        fs::write(&new, b"new").unwrap();
        replace_binary(&new, &exe).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"new");
        assert!(!new.exists());
        let mode = fs::metadata(&exe).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
    }

    /// Network: `cargo test update::tests::real -- --ignored`.
    #[test]
    #[ignore]
    fn real_release_is_readable() {
        let text = crate::gamebanana::agent()
            .get(&format!("{REPO}/releases/latest"))
            .call()
            .unwrap()
            .body_mut()
            .read_to_string()
            .unwrap();
        let release: Release = serde_json::from_str(&text).unwrap();
        assert!(release.tag_name.starts_with('v'), "{}", release.tag_name);
        assert!(release.html_url.starts_with("https://github.com/"));
        assert!(!release.assets.is_empty());
    }
}
