//! The player's own Deadlock games, read from the match files the game leaves
//! in Steam's HTTP cache. Files only: never the game's memory, never the
//! network (`online` is what asks a site, when the player chose it). One small JSON per match is kept under `data/matches/`, with the
//! player's own numbers and team totals; nothing about anybody else.
//!
//! A cache file is Steam's header (host, `/1422450/<match>_<salt>.meta.bz2`,
//! HTTP headers), the body's size on 4 bytes (little-endian), the body. The
//! body is Zstandard in spite of its name; bzip2 is read too. Inside is
//! Valve's `CMsgMatchMetaData` (citadel_gcmessages_common.proto).
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Steam's header before the body, and the largest file and match we read.
const HEADER: usize = 16 * 1024;
pub const FILE_MAX: u64 = 32 << 20;
const MATCH_MAX: u64 = 64 << 20;
/// One hero over the player's real games: averages per game.
#[derive(Debug, Clone, PartialEq)]
pub struct HeroGames {
    pub hero: u32,
    pub games: usize,
    /// Percent won, of the games with a result.
    pub win_rate: Option<u32>,
    pub kills: f32,
    pub deaths: f32,
    pub assists: f32,
}

/// The heroes played, the most played first.
pub fn heroes(all: &[Match]) -> Vec<HeroGames> {
    let mut by_hero: BTreeMap<u32, Vec<&Match>> = BTreeMap::new();
    for m in all.iter().filter(|m| m.real()) {
        by_hero.entry(m.hero).or_default().push(m);
    }
    let mut out: Vec<HeroGames> = by_hero
        .into_iter()
        .map(|(hero, games)| {
            let mean = |f: fn(&Match) -> u32| {
                games.iter().map(|m| f(m) as f32).sum::<f32>() / games.len() as f32
            };
            let results: Vec<bool> = games.iter().filter_map(|m| m.won).collect();
            let won = results.iter().filter(|w| **w).count();
            HeroGames {
                hero,
                games: games.len(),
                win_rate: (!results.is_empty())
                    .then(|| (won as f32 * 100.0 / results.len() as f32).round() as u32),
                kills: mean(|m| m.kills),
                deaths: mean(|m| m.deaths),
                assists: mean(|m| m.assists),
            }
        })
        .collect();
    out.sort_by_key(|h| std::cmp::Reverse(h.games));
    out
}

/// Averages say something from this many other games on.
pub const ENOUGH: usize = 10;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Point {
    pub t: u32,
    pub souls: u32,
    /// Mean of the other players of the match.
    pub others: u32,
    /// Whole teams, the player's first.
    pub team: u32,
    pub enemy: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Buy {
    pub t: u32,
    pub item: u32,
    /// 0: kept to the end.
    pub sold: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Death {
    pub t: u32,
    /// Seconds out of the game.
    pub out: u32,
    pub killer_hero: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Match {
    pub id: u64,
    /// The Steam account that played it.
    pub account: u32,
    pub start: u32,
    pub duration: u32,
    pub mode: u32,
    pub match_mode: u32,
    pub hero: u32,
    /// `None`: a draw, an error, a game that does not count.
    pub won: Option<bool>,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub souls: u32,
    pub last_hits: u32,
    pub denies: u32,
    pub level: u32,
    pub damage: u32,
    pub objective_damage: u32,
    pub healing: u32,
    pub hits: u32,
    pub misses: u32,
    pub points: Vec<Point>,
    pub buys: Vec<Buy>,
    pub died: Vec<Death>,
    /// Only the end score is known, from the site's list.
    pub partial: bool,
    /// And nobody has the rest: it is not asked for again.
    pub gone: bool,
}

impl Match {
    /// Not a bot match (`match_mode` 3) nor a private lobby (2): only these
    /// go into the averages and the win rate.
    pub fn real(&self) -> bool {
        !matches!(self.match_mode, 2 | 3)
    }
    fn per_minute(&self, value: u32) -> f32 {
        value as f32 * 60.0 / self.duration.max(1) as f32
    }
    pub fn souls_per_minute(&self) -> f32 {
        self.per_minute(self.souls)
    }
    /// Share of shots that hit, 0..1.
    pub fn accuracy(&self) -> Option<f32> {
        let shots = self.hits + self.misses;
        (shots > 0).then(|| self.hits as f32 / shots as f32)
    }
    /// Souls at `t` seconds, between the two nearest records.
    fn souls_at(&self, t: u32) -> Option<f32> {
        if self.duration < t {
            return None;
        }
        let after = self.points.iter().position(|p| p.t >= t)?;
        let b = &self.points[after];
        let (t0, s0) = match after.checked_sub(1) {
            Some(i) => (self.points[i].t, self.points[i].souls),
            None => (0, 0),
        };
        let part = (t - t0) as f32 / (b.t - t0).max(1) as f32;
        Some(s0 as f32 + (b.souls as f32 - s0 as f32) * part)
    }
}

// ---- Protobuf, just what is needed: a message is a list of (field, value).

#[derive(Clone, Copy)]
enum Value<'a> {
    Int(u64),
    Bytes(&'a [u8]),
    Float(f32),
}

fn varint(data: &mut &[u8]) -> Option<u64> {
    let mut out = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = data.split_first()?;
        *data = rest;
        out |= u64::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return Some(out);
        }
    }
    None
}

fn take<'a>(data: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (head, rest) = data.split_at_checked(len)?;
    *data = rest;
    Some(head)
}

struct Message<'a>(Vec<(u32, Value<'a>)>);

impl<'a> Message<'a> {
    fn read(mut data: &'a [u8]) -> Option<Self> {
        let mut fields = Vec::new();
        while !data.is_empty() {
            let key = varint(&mut data)?;
            let value = match key & 7 {
                0 => Value::Int(varint(&mut data)?),
                1 => {
                    take(&mut data, 8)?;
                    continue;
                }
                2 => {
                    let len = usize::try_from(varint(&mut data)?).ok()?;
                    Value::Bytes(take(&mut data, len)?)
                }
                5 => Value::Float(f32::from_le_bytes(take(&mut data, 4)?.try_into().ok()?)),
                _ => return None,
            };
            fields.push((u32::try_from(key >> 3).ok()?, value));
        }
        Some(Self(fields))
    }
    /// The last one wins, as protobuf asks; absent is 0.
    fn int(&self, field: u32) -> u64 {
        self.0
            .iter()
            .rev()
            .find_map(|(f, v)| match v {
                Value::Int(n) if *f == field => Some(*n),
                _ => None,
            })
            .unwrap_or(0)
    }
    fn num(&self, field: u32) -> u32 {
        u32::try_from(self.int(field)).unwrap_or(0)
    }
    fn float(&self, field: u32) -> f32 {
        self.0
            .iter()
            .rev()
            .find_map(|(f, v)| match v {
                Value::Float(n) if *f == field && n.is_finite() => Some(*n),
                _ => None,
            })
            .unwrap_or(0.0)
    }
    fn bytes(&self, field: u32) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.0.iter().filter_map(move |(f, v)| match v {
            Value::Bytes(b) if *f == field => Some(*b),
            _ => None,
        })
    }
    fn messages(&self, field: u32) -> impl Iterator<Item = Message<'a>> + '_ {
        self.bytes(field).filter_map(Message::read)
    }
}

// ---- From a cache file to a match

/// `(match id, body)` of a Steam cache file; `None` for anything else, or a
/// body Steam has not finished writing.
fn split_cache(file: &[u8]) -> Option<(u64, &[u8])> {
    let head = &file[..file.len().min(HEADER)];
    let mark = b"/1422450/";
    let at = head.windows(mark.len()).position(|w| w == mark)? + mark.len();
    let name = &head[at..head.len().min(at + 80)];
    let digits = name.iter().take_while(|b| b.is_ascii_digit()).count();
    let id = std::str::from_utf8(&name[..digits]).ok()?.parse().ok()?;
    let end = name
        .iter()
        .position(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.')))
        .unwrap_or(name.len());
    if !name[..end].windows(5).any(|w| w == b".meta") {
        return None; // a replay, not the match's numbers
    }
    // The body starts where its magic follows its own size.
    (at..head.len().saturating_sub(8)).find_map(|i| {
        let body = &file[i + 4..];
        let size = u32::from_le_bytes(file[i..i + 4].try_into().ok()?) as usize;
        let known = body.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) || body.starts_with(b"BZh");
        (known && size > 0 && size <= body.len()).then(|| (id, &body[..size]))
    })
}

fn unpack(body: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    if body.starts_with(b"BZh") {
        bzip2::read::BzDecoder::new(body)
            .take(MATCH_MAX)
            .read_to_end(&mut out)
            .ok()?;
    } else {
        zstd::stream::read::Decoder::new(body)
            .ok()?
            .take(MATCH_MAX)
            .read_to_end(&mut out)
            .ok()?;
    }
    Some(out)
}

/// The game as the first of `accounts` that played it saw it.
fn parse(raw: &[u8], accounts: &[u32]) -> Option<Match> {
    let outer = Message::read(raw)?;
    let details = outer.bytes(2).next()?;
    let details = Message::read(details)?;
    // Valve's file puts the match in field 2; older ones were seen with 1.
    let info = [2, 1]
        .into_iter()
        .flat_map(|f| details.messages(f).collect::<Vec<_>>())
        .find(|m| m.bytes(4).next().is_some())?;
    let players: Vec<Message> = info.messages(4).collect();
    let me = accounts
        .iter()
        .find_map(|a| players.iter().position(|p| p.num(1) == *a && *a != 0))?;
    let mine = &players[me];
    let team = mine.int(6);
    let hero_of: HashMap<u32, u32> = players.iter().map(|p| (p.num(2), p.num(12))).collect();

    // Souls over time, everybody's records being taken at the same moments.
    let mut sums: BTreeMap<u32, [u64; 4]> = BTreeMap::new(); // others, how many, team, enemy
    for (i, p) in players.iter().enumerate() {
        for s in p.messages(5) {
            let row = sums.entry(s.num(1)).or_default();
            let souls = s.int(2);
            if i != me {
                row[0] += souls;
                row[1] += 1;
            }
            row[if p.int(6) == team { 2 } else { 3 }] += souls;
        }
    }
    let mut points: Vec<Point> = mine
        .messages(5)
        .map(|s| {
            let row = sums.get(&s.num(1)).copied().unwrap_or_default();
            let small = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
            Point {
                t: s.num(1),
                souls: s.num(2),
                others: small(row[0] / row[1].max(1)),
                team: small(row[2]),
                enemy: small(row[3]),
            }
        })
        .collect();
    points.sort_by_key(|p| p.t);
    points.dedup_by_key(|p| p.t);
    let last = mine.messages(5).max_by_key(|s| s.num(1));
    let end = |field| last.as_ref().map_or(0, |s| s.num(field));

    let mut buys: Vec<Buy> = mine
        .messages(4)
        .filter(|b| item(b.num(2)).is_some()) // the rest are ability points
        .map(|b| Buy {
            t: b.num(1),
            item: b.num(2),
            sold: b.num(4),
        })
        .collect();
    buys.sort_by_key(|b| b.t);
    let mut died: Vec<Death> = mine
        .messages(3)
        .map(|d| {
            let place = d.messages(10).next();
            Death {
                t: d.num(1),
                out: d.num(12),
                killer_hero: hero_of.get(&d.num(9)).copied().unwrap_or(0),
                x: place.as_ref().map_or(0.0, |p| p.float(1)),
                y: place.as_ref().map_or(0.0, |p| p.float(2)),
            }
        })
        .collect();
    died.sort_by_key(|d| d.t);

    let id = match info.int(6) {
        0 => outer.int(3),
        id => id,
    };
    let counts = info.int(2) == 0 && info.int(27) == 0;
    (id != 0).then_some(Match {
        id,
        account: mine.num(1),
        start: info.num(5),
        duration: info.num(1),
        mode: info.num(9),
        match_mode: info.num(10),
        hero: mine.num(12),
        won: counts.then_some(info.int(3) == team),
        kills: mine.num(8),
        deaths: mine.num(9),
        assists: mine.num(10),
        souls: mine.num(11),
        last_hits: mine.num(13),
        denies: mine.num(14),
        level: mine.num(18),
        damage: end(21),
        objective_damage: end(23),
        healing: end(25),
        hits: end(32),
        misses: end(33),
        points,
        buys,
        died,
        partial: false,
        gone: false,
    })
}

// ---- Finding and keeping them

/// Accounts that signed in to Steam on this PC, the latest first.
fn accounts_in(vdf: &str) -> Vec<u32> {
    const BASE: u64 = 76_561_197_960_265_728;
    let mut found: Vec<(bool, u32)> = Vec::new();
    for line in vdf.lines() {
        let words: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
        match words.as_slice() {
            [id] => {
                if let Some(account) = id.parse::<u64>().ok().and_then(|n| n.checked_sub(BASE)) {
                    found.extend(u32::try_from(account).ok().map(|a| (false, a)));
                }
            }
            [key, "1"] if key.eq_ignore_ascii_case("MostRecent") => {
                if let Some(last) = found.last_mut() {
                    last.0 = true;
                }
            }
            _ => {}
        }
    }
    found.sort_by_key(|(recent, _)| !recent);
    found.into_iter().map(|(_, account)| account).collect()
}

/// The Steam accounts of this PC, the one signed in last first.
pub fn accounts(roots: &[PathBuf]) -> Vec<u32> {
    let mut all = Vec::new();
    for root in roots {
        let vdf = std::fs::read_to_string(root.join("config/loginusers.vdf")).unwrap_or_default();
        for account in accounts_in(&vdf) {
            if !all.contains(&account) {
                all.push(account);
            }
        }
    }
    all
}

fn dir(data: &Path) -> PathBuf {
    data.join("matches")
}

/// Cache files already looked at, so a new look only opens new ones.
#[derive(Default)]
pub struct Seen(HashMap<PathBuf, (u64, Option<SystemTime>)>);

/// Copies the matches Steam still has into `data`; how many are new.
pub fn collect(steam: &[PathBuf], data: &Path, seen: &mut Seen) -> usize {
    let mut new = 0;
    // `.steam/steam`, `.steam/root` and `.local/share/Steam` are often one folder.
    let mut roots: Vec<PathBuf> = steam.iter().filter_map(|r| r.canonicalize().ok()).collect();
    roots.sort();
    roots.dedup();
    for root in roots {
        let Ok(vdf) = std::fs::read_to_string(root.join("config/loginusers.vdf")) else {
            continue;
        };
        let accounts = accounts_in(&vdf);
        let mut folders = vec![(root.join("appcache/httpcache"), 0)];
        while let Some((folder, depth)) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let (path, Ok(meta)) = (entry.path(), entry.metadata()) else {
                    continue;
                };
                if meta.is_dir() && depth < 3 {
                    folders.push((path, depth + 1));
                    continue;
                }
                let stamp = (meta.len(), meta.modified().ok());
                if !meta.is_file() || meta.len() > FILE_MAX || seen.0.get(&path) == Some(&stamp) {
                    continue;
                }
                new += usize::from(keep(&path, &accounts, data));
                seen.0.insert(path, stamp);
            }
        }
    }
    new
}

/// Keeps one cache file's match; false when it is none, or already kept.
fn keep(path: &Path, accounts: &[u32], data: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut bytes = Vec::new();
    // The header tells: most of the cache is pictures.
    if file
        .by_ref()
        .take(HEADER as u64)
        .read_to_end(&mut bytes)
        .is_err()
        || !bytes.windows(9).any(|w| w == b"/1422450/")
        || file.take(FILE_MAX).read_to_end(&mut bytes).is_err()
    {
        return false;
    }
    let Some((id, body)) = split_cache(&bytes) else {
        return false;
    };
    !kept(data, id) && keep_body(id, body, accounts, data)
}

fn target(data: &Path, id: u64) -> PathBuf {
    dir(data).join(format!("{id}.json"))
}

/// The whole match is there, not only its score.
pub fn kept(data: &Path, id: u64) -> bool {
    target(data, id).exists()
}

/// Keeps a match file as the game downloads it; false when it is not one, or
/// not a game of these accounts.
pub fn keep_body(id: u64, body: &[u8], accounts: &[u32], data: &Path) -> bool {
    let Some(found) = unpack(body).and_then(|raw| parse(&raw, accounts)) else {
        crate::log::line(&format!(
            "match {id}: not readable, or not played by this PC's accounts"
        ));
        return false;
    };
    let saved = std::fs::create_dir_all(dir(data)).and_then(|()| {
        crate::config::write_atomic(
            &target(data, id),
            &serde_json::to_vec(&found).map_err(std::io::Error::other)?,
        )
    });
    if let Err(e) = &saved {
        crate::log::line(&format!("match {id}: {e}"));
    }
    saved.is_ok()
}

const SCORES: &str = "matches-online.json";

/// The end scores a site gave, whole matches included.
pub fn load_scores(data: &Path) -> Vec<Match> {
    std::fs::read(data.join(SCORES))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_scores(data: &Path, games: &[Match]) {
    let saved = serde_json::to_vec(games)
        .map_err(std::io::Error::other)
        .and_then(|b| crate::config::write_replace(&data.join(SCORES), &b));
    if let Err(e) = saved {
        crate::log::line(&format!("{SCORES}: {e}"));
    }
}

/// Every kept match, the latest first. A damaged file is left out.
pub fn load(data: &Path) -> Vec<Match> {
    let mut all: Vec<Match> = std::fs::read_dir(dir(data))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok())
        .collect();
    let whole: HashSet<u64> = all.iter().map(|m| m.id).collect();
    let scores = load_scores(data).into_iter();
    all.extend(scores.filter(|m| !whole.contains(&m.id)));
    all.sort_by_key(|m: &Match| std::cmp::Reverse((m.start, m.id)));
    all
}

// ---- Names

/// The hero's name as the rest of the app writes it; empty when unknown.
pub fn hero(id: u32) -> &'static str {
    match id {
        1 => "infernus",
        2 => "seven",
        3 => "vindicta",
        4 => "lady geist",
        6 => "abrams",
        7 => "wraith",
        8 => "mcginnis",
        10 => "paradox",
        11 => "dynamo",
        12 => "kelvin",
        13 => "haze",
        14 => "holliday",
        15 => "bebop",
        16 => "calico",
        17 => "grey talon",
        18 => "mo & krill",
        19 => "shiv",
        20 => "ivy",
        25 => "warden",
        27 => "yamato",
        31 => "lash",
        35 => "viscous",
        50 => "pocket",
        52 => "mirage",
        58 => "vyper",
        60 => "sinclair",
        63 => "mina",
        64 => "drifter",
        65 => "venator",
        66 => "victor",
        67 => "paige",
        69 => "doorman",
        72 => "billy",
        76 => "graves",
        77 => "apollo",
        78 => "deadman danny",
        79 => "rem",
        80 => "silver",
        81 => "celeste",
        84 => "rat king",
        85 => "solomon",
        86 => "violet",
        87 => "nurse harrow",
        88 => "baba",
        _ => "",
    }
}

/// Name and picture (`weapon/basic_magazine`) of a shop item. The table is a copy of the game's: an item
/// newer than this version is simply not listed.
pub fn item(id: u32) -> Option<(&'static str, &'static str)> {
    static ITEMS: std::sync::OnceLock<HashMap<u32, (&'static str, &'static str)>> =
        std::sync::OnceLock::new();
    ITEMS
        .get_or_init(|| {
            include_str!("match_items.tsv")
                .lines()
                .filter_map(|line| {
                    let mut cells = line.split('\t');
                    let id = cells.next()?.parse().ok()?;
                    Some((id, (cells.next()?, cells.next()?)))
                })
                .collect()
        })
        .get(&id)
        .copied()
}

// ---- What a game says next to the player's others

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// Translated by the page.
    pub code: &'static str,
    pub good: bool,
    pub a: String,
    pub b: String,
}

/// The player's other games `game` can be compared with.
fn comparable<'a>(game: &Match, all: &'a [Match]) -> Vec<&'a Match> {
    all.iter()
        .filter(|m| m.id != game.id && m.mode == game.mode && m.account == game.account)
        .filter(|m| game.real() && m.real() && !game.partial && !m.partial)
        .collect()
}

/// How many more games before `findings` compares this one.
pub fn missing(game: &Match, all: &[Match]) -> usize {
    if !game.real() || game.partial {
        // Never compared, so no number of games to promise.
        return 0;
    }
    ENOUGH.saturating_sub(comparable(game, all).len())
}

/// At most three things worth telling, the most unusual first. Only against
/// the player's own games in the same mode, and only once there are enough.
pub fn findings(game: &Match, all: &[Match]) -> Vec<Finding> {
    let others = comparable(game, all);
    if others.len() < ENOUGH {
        return Vec::new();
    }
    let mut out: Vec<(f32, Finding)> = Vec::new();
    // How far from usual, in standard deviations: 1 is where it gets a line.
    let mut against =
        |code, more_is_better: bool, value: fn(&Match) -> Option<f32>, show: fn(f32) -> String| {
            let known: Vec<f32> = others.iter().filter_map(|m| value(m)).collect();
            let Some(now) = value(game) else { return };
            if known.len() < ENOUGH {
                return;
            }
            let mean = known.iter().sum::<f32>() / known.len() as f32;
            let spread =
                (known.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / known.len() as f32).sqrt();
            let far = (now - mean) / spread.max(mean.abs() * 0.05).max(0.001);
            if far.abs() >= 1.0 && show(now) != show(mean) {
                out.push((
                    far.abs(),
                    Finding {
                        code,
                        good: (far > 0.0) == more_is_better,
                        a: show(now),
                        b: show(mean),
                    },
                ));
            }
        };
    let tenth = |v: f32| format!("{v:.1}").trim_end_matches(".0").to_string();
    let whole = |v: f32| format!("{v:.0}");
    against("souls-10", true, |m| m.souls_at(600), whole);
    against("souls-minute", true, |m| Some(m.souls_per_minute()), whole);
    against(
        "early-deaths",
        false,
        |m| Some(m.died.iter().filter(|d| d.t < 600).count() as f32),
        tenth,
    );
    against(
        "time-dead",
        false,
        |m| {
            Some(
                m.died.iter().map(|d| d.out).sum::<u32>() as f32 * 100.0 / m.duration.max(1) as f32,
            )
        },
        whole,
    );
    against("accuracy", true, |m| m.accuracy().map(|a| a * 100.0), whole);
    against(
        "last-hits",
        true,
        |m| Some(m.per_minute(m.last_hits)),
        tenth,
    );
    against(
        "objectives",
        true,
        |m| Some(m.per_minute(m.objective_damage)),
        whole,
    );

    if let Some((from, to)) = lead_lost(game) {
        out.push((
            1.8,
            Finding {
                code: "lead-lost",
                good: false,
                a: (from / 60).to_string(),
                b: (to / 60).to_string(),
            },
        ));
    }
    let same = same_spot(&game.died);
    if same >= 3 {
        out.push((
            0.8 + same as f32 * 0.3,
            Finding {
                code: "same-spot",
                good: false,
                a: same.to_string(),
                b: game.died.len().to_string(),
            },
        ));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Both say the same thing about souls: the more unusual one is enough.
    let mut souls = false;
    out.retain(|(_, f)| !f.code.starts_with("souls") || !std::mem::replace(&mut souls, true));
    out.truncate(3);
    out.into_iter().map(|(_, f)| f).collect()
}

/// From when to when the team went from clearly ahead (5 %) to behind.
fn lead_lost(game: &Match) -> Option<(u32, u32)> {
    let lead = |p: &Point| i64::from(p.team) - i64::from(p.enemy);
    let (top, best) = game
        .points
        .iter()
        .enumerate()
        .max_by_key(|(_, p)| lead(p))?;
    let behind = game.points[top..].iter().find(|p| lead(p) < 0)?;
    let stayed = game.points.last().is_some_and(|p| lead(p) < 0);
    (stayed && lead(best) * 20 >= i64::from(best.enemy) && best.t > 0).then_some((best.t, behind.t))
}

/// The most deaths within one spot of the map (about a street's length).
fn same_spot(died: &[Death]) -> usize {
    const NEAR: f32 = 1200.0;
    let placed: Vec<&Death> = died.iter().filter(|d| d.x != 0.0 || d.y != 0.0).collect();
    placed
        .iter()
        .map(|a| {
            placed
                .iter()
                .filter(|b| (a.x - b.x).hypot(a.y - b.y) <= NEAR)
                .count()
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const ME: u32 = 4242;
    const VDF: &str = "\"users\"\n{\n\t\"76561197960265729\"\n\t{\n\t\t\"MostRecent\"\t\t\"0\"\n\t}\n\t\"76561197960269970\"\n\t{\n\t\t\"AccountName\"\t\t\"me\"\n\t\t\"MostRecent\"\t\t\"1\"\n\t}\n}\n";

    fn vint(mut n: u64, out: &mut Vec<u8>) {
        while n > 0x7f {
            out.push(n as u8 | 0x80);
            n >>= 7;
        }
        out.push(n as u8);
    }
    fn int(field: u64, n: u64) -> Vec<u8> {
        let mut out = Vec::new();
        vint(field << 3, &mut out);
        vint(n, &mut out);
        out
    }
    fn sub(field: u64, body: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        vint(field << 3 | 2, &mut out);
        vint(body.len() as u64, &mut out);
        out.extend(body);
        out
    }
    fn float(field: u64, v: f32) -> Vec<u8> {
        let mut out = Vec::new();
        vint(field << 3 | 5, &mut out);
        out.extend(v.to_le_bytes());
        out
    }

    /// Two against two; the player is on team 1, which wins.
    fn raw(id: u64, wrap: u64) -> Vec<u8> {
        let (extended, _) = ITEM;
        let player = |account: u64, slot: u64, team: u64, souls: u64| {
            let mut p = [
                int(1, account),
                int(2, slot),
                int(6, team),
                int(12, slot),
                int(8, 7),
                int(9, 2),
                int(10, 9),
                int(11, souls * 2),
            ]
            .concat();
            for t in [300, 600] {
                p.extend(sub(
                    5,
                    &[
                        int(1, t),
                        int(2, souls * t / 300),
                        int(21, 5000),
                        int(32, 30),
                        int(33, 70),
                    ]
                    .concat(),
                ));
            }
            p.extend(sub(4, &[int(1, 90), int(2, u64::from(extended))].concat()));
            p.extend(sub(4, &[int(1, 95), int(2, 12)].concat())); // an ability point
            let place = [float(1, -500.0), float(2, 250.5), float(3, 9.0)].concat();
            p.extend(sub(
                3,
                &[int(1, 400), int(9, 1), int(12, 25), sub(10, &place)].concat(),
            ));
            sub(4, &p)
        };
        let info = [
            int(1, 1800),
            int(3, 1),
            int(5, 1_796_000_000),
            int(6, id),
            int(9, 1),
            player(11, 1, 0, 1000),
            player(12, 2, 0, 3000),
            player(u64::from(ME), 3, 1, 4000),
            player(14, 4, 1, 2000),
        ]
        .concat();
        [int(1, 1), sub(2, &sub(wrap, &info)), int(3, id)].concat()
    }
    /// A match file of `ME`, as the game downloads it.
    pub fn body(id: u64) -> Vec<u8> {
        zstd::encode_all(raw(id, 2).as_slice(), 0).unwrap()
    }
    const ITEM: (u32, &str) = (1_548_066_885, "Extended Magazine");

    fn cache_file(id: u64, body: &[u8]) -> Vec<u8> {
        let mut out = format!("\0\u{1}replay404.valve.net\0/1422450/{id}_937530290.meta.bz2\0HTTP/1.1 200 OK\r\nContent-Type: x\r\n\0").into_bytes();
        out.extend((body.len() as u32).to_le_bytes());
        out.extend(body);
        out
    }

    #[test]
    fn bots_and_private_lobbies_stay_out_of_the_averages() {
        let game = |id, match_mode| Match {
            id,
            match_mode,
            ..Default::default()
        };
        let all = [game(1, 0), game(2, 3), game(3, 2), game(4, 4)];
        let ids: Vec<u64> = comparable(&all[0], &all).iter().map(|m| m.id).collect();
        assert_eq!(ids, [4]);
        assert!(comparable(&all[1], &all).is_empty());
        assert_eq!(missing(&all[1], &all), 0);
    }

    #[test]
    fn heroes_are_summed_over_real_games_the_most_played_first() {
        let game = |hero, won, kills, match_mode| Match {
            hero,
            won,
            kills,
            match_mode,
            ..Default::default()
        };
        let all = [
            game(1, Some(true), 9, 0),
            game(2, Some(true), 4, 0),
            game(2, Some(false), 8, 0),
            game(2, None, 0, 0),
            game(1, Some(true), 90, 3),
            game(1, Some(true), 90, 3),
            game(3, None, 1, 0),
        ];
        let found = heroes(&all);
        let short: Vec<_> = found
            .iter()
            .map(|h| (h.hero, h.games, h.win_rate, h.kills))
            .collect();
        assert_eq!(
            short,
            [
                (2, 3, Some(50), 4.0),
                (1, 1, Some(100), 9.0),
                (3, 1, None, 1.0)
            ]
        );
    }

    #[test]
    fn a_cached_match_becomes_the_players_own_record() {
        let tmp = tempfile::tempdir().unwrap();
        let (steam, data) = (tmp.path().join("Steam"), tmp.path().join("data"));
        let cache = steam.join("appcache/httpcache/ab");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::create_dir_all(steam.join("config")).unwrap();
        std::fs::write(steam.join("config/loginusers.vdf"), VDF).unwrap();
        let packed = zstd::encode_all(&raw(77, 2)[..], 3).unwrap();
        std::fs::write(cache.join("one"), cache_file(77, &packed)).unwrap();
        let mut bz = Vec::new();
        bzip2::read::BzEncoder::new(&raw(78, 1)[..], bzip2::Compression::fast())
            .read_to_end(&mut bz)
            .unwrap();
        std::fs::write(cache.join("two"), cache_file(78, &bz)).unwrap();
        // Half written, a replay, a picture: left alone.
        let half = cache_file(79, &packed);
        std::fs::write(cache.join("half"), &half[..half.len() - 20]).unwrap();
        std::fs::write(
            cache.join("dem"),
            String::from_utf8_lossy(&cache_file(80, b"BZh9")).replace(".meta", ".dem"),
        )
        .unwrap();
        std::fs::write(cache.join("png"), [7u8; 9000]).unwrap();

        let mut seen = Seen::default();
        assert_eq!(
            collect(&[steam.clone(), steam.clone()], &data, &mut seen),
            2
        );
        assert_eq!(collect(std::slice::from_ref(&steam), &data, &mut seen), 0);
        // Finished later: picked up.
        std::fs::write(
            cache.join("half"),
            cache_file(79, &zstd::encode_all(&raw(79, 2)[..], 3).unwrap()),
        )
        .unwrap();
        assert_eq!(collect(&[steam], &data, &mut seen), 1);

        let all = load(&data);
        assert_eq!(all.iter().map(|m| m.id).collect::<Vec<_>>(), [79, 78, 77]);
        let m = &all[2];
        assert_eq!(
            (m.account, m.won, m.kills, m.deaths, m.assists, m.souls),
            (ME, Some(true), 7, 2, 9, 8000)
        );
        assert_eq!(
            (m.start, m.duration, hero(m.hero)),
            (1_796_000_000, 1800, "vindicta")
        );
        assert_eq!(
            m.points[1],
            Point {
                t: 600,
                souls: 8000,
                others: 4000,
                team: 12000,
                enemy: 8000
            }
        );
        assert_eq!(
            m.buys,
            [Buy {
                t: 90,
                item: ITEM.0,
                sold: 0
            }]
        );
        assert_eq!(item(ITEM.0).unwrap().0, ITEM.1);
        assert_eq!(
            m.died,
            [Death {
                t: 400,
                out: 25,
                killer_hero: 1,
                x: -500.0,
                y: 250.5
            }]
        );
        assert_eq!(m.souls_at(450), Some(6000.0));
        assert_eq!(m.accuracy(), Some(0.3));
        // Nobody else's account is written down.
        let text = std::fs::read_to_string(dir(&data).join("77.json")).unwrap();
        assert!(!text.contains("\"account\":11") && text.matches("account").count() == 1);
    }

    #[test]
    fn damaged_matches_never_panic() {
        let good = raw(5, 2);
        for cut in 0..good.len() {
            let _ = parse(&good[..cut], &[ME]);
            let mut bad = good.clone();
            bad[cut] ^= 0xff;
            let _ = parse(&bad, &[ME]);
        }
        assert!(parse(&good, &[99]).is_none());
        assert!(parse(&good, &[0]).is_none());
    }

    #[test]
    fn the_latest_account_comes_first() {
        assert_eq!(accounts_in(VDF), [4242, 1]);
    }

    #[test]
    fn every_hero_is_one_the_app_knows() {
        let mut names: Vec<&str> = (0..200).map(hero).filter(|n| !n.is_empty()).collect();
        names.sort_unstable();
        assert_eq!(names, crate::classify::HEROES);
    }

    #[test]
    fn findings_wait_for_enough_games_and_compare_with_them() {
        let usual = |id: u64| Match {
            id,
            mode: 1,
            duration: 1800,
            souls: 30_000 + id as u32 * 10,
            hits: 40,
            misses: 60,
            ..Default::default()
        };
        let mut all: Vec<Match> = (1..=9).map(usual).collect();
        let spot = |t| Death {
            t,
            out: 20,
            x: 100.0,
            y: 100.0,
            ..Default::default()
        };
        let bad = Match {
            id: 99,
            souls: 15_000,
            died: vec![spot(100), spot(200), spot(300)],
            points: vec![
                Point {
                    t: 600,
                    team: 60_000,
                    enemy: 50_000,
                    ..Default::default()
                },
                Point {
                    t: 1200,
                    team: 90_000,
                    enemy: 95_000,
                    ..Default::default()
                },
            ],
            ..usual(0)
        };
        all.push(bad.clone());
        assert!(
            findings(&bad, &all).is_empty(),
            "nine others are not enough"
        );
        all.push(usual(10));
        let found = findings(&bad, &all);
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|f| !f.good));
        let minute = found.iter().find(|f| f.code == "souls-minute").unwrap();
        assert_eq!((minute.a.as_str(), minute.b.as_str()), ("500", "1002"));
        assert_eq!(lead_lost(&bad), Some((600, 1200)));
        assert_eq!(same_spot(&bad.died), 3);
        assert!(
            findings(&all[0], &all)
                .iter()
                .all(|f| f.code != "same-spot")
        );
    }
}
