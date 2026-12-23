//! The player's games from deadlock-api.com, a community site, once they chose
//! it on My games. The only thing sent is their Steam account number. The list
//! brings every game's end score; the match files behind the latest ones are
//! the same as those the game downloads, and `matches` reads them.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use crate::matches::{self, Match};

pub const API: &str = "https://api.deadlock-api.com/v1";
/// How far back the files are asked for.
const DETAILS: usize = 100;
/// A file nobody has two days after the game will not come.
const LATE: u64 = 2 * 24 * 3600;
const LIST_MAX: u64 = 64 << 20;

/// The player's public page on a stats site, opened in their browser.
pub fn page(account: u32) -> String {
    format!("https://statlocker.gg/profile/{account}")
}

#[derive(Debug, PartialEq)]
pub enum Trouble {
    /// Too many requests, or the site is down for a moment: later.
    Busy,
    /// The site does not have it, or was asked not to give it.
    Nothing,
    Failed(String),
}

impl Trouble {
    fn of(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(429 | 503) => Self::Busy,
            ureq::Error::StatusCode(403 | 404) => Self::Nothing,
            error => Self::Failed(error.to_string()),
        }
    }
}

/// One line of the list. Signed fields are the site's: -1 is "unknown".
#[derive(Deserialize)]
struct Played {
    match_id: u64,
    start_time: u32,
    match_duration_s: u32,
    game_mode: i32,
    match_mode: i32,
    hero_id: u32,
    hero_level: u32,
    player_kills: u32,
    player_deaths: u32,
    player_assists: u32,
    net_worth: u32,
    last_hits: u32,
    denies: u32,
    player_match_outcome: i32,
}

fn get(url: &str, max: u64) -> Result<Vec<u8>, Trouble> {
    let mut answer = crate::gamebanana::agent()
        .get(url)
        .call()
        .map_err(Trouble::of)?;
    let body = answer.body_mut().with_config().limit(max).read_to_vec();
    body.map_err(Trouble::of)
}

fn list(api: &str, account: u32) -> Result<Vec<Match>, Trouble> {
    let body = get(&format!("{api}/players/{account}/match-history"), LIST_MAX)?;
    let played: Vec<Played> =
        serde_json::from_slice(&body).map_err(|e| Trouble::Failed(e.to_string()))?;
    let positive = |n: i32| u32::try_from(n).unwrap_or_default();
    Ok(played
        .into_iter()
        .map(|p| Match {
            id: p.match_id,
            account,
            start: p.start_time,
            duration: p.match_duration_s,
            mode: positive(p.game_mode),
            match_mode: positive(p.match_mode),
            hero: p.hero_id,
            won: match p.player_match_outcome {
                1 => Some(true),
                2 => Some(false),
                _ => None,
            },
            kills: p.player_kills,
            deaths: p.player_deaths,
            assists: p.player_assists,
            souls: p.net_worth,
            last_hits: p.last_hits,
            denies: p.denies,
            level: p.hero_level,
            partial: true,
            ..Match::default()
        })
        .collect())
}

/// Brings `data` up to date. `told(done, total)` is called once the list is
/// kept, then after each file; false stops there.
pub fn sync(
    api: &str,
    account: u32,
    data: &Path,
    mut told: impl FnMut(usize, usize) -> bool,
) -> Result<(), Trouble> {
    let before = matches::load_scores(data);
    let gone: HashSet<u64> = before.iter().filter(|m| m.gone).map(|m| m.id).collect();
    let mut games = list(api, account)?;
    for game in &mut games {
        game.gone = gone.contains(&game.id);
    }
    // Another account of this PC, or games the site no longer lists.
    let listed: HashSet<u64> = games.iter().map(|m| m.id).collect();
    games.extend(before.into_iter().filter(|m| !listed.contains(&m.id)));
    games.sort_by_key(|m| std::cmp::Reverse((m.start, m.id)));
    matches::save_scores(data, &games);

    let wanted: Vec<usize> = games
        .iter()
        .enumerate()
        .filter(|(_, m)| m.account == account)
        .take(DETAILS)
        .filter(|(_, m)| !m.gone && !matches::kept(data, m.id))
        .map(|(i, _)| i)
        .collect();
    let mut result = Ok(());
    let mut go_on = told(0, wanted.len());
    for (done, i) in wanted.iter().enumerate() {
        if !go_on {
            break;
        }
        let game = &mut games[*i];
        // `disable_steam`: only the files the site already has, its Steam
        // quota is for others.
        let url = format!("{api}/matches/{}/metadata/raw?disable_steam=true", game.id);
        match get(&url, matches::FILE_MAX) {
            Ok(body) => game.gone = !matches::keep_body(game.id, &body, &[account], data),
            Err(Trouble::Nothing) => game.gone = late(game),
            Err(trouble) => {
                result = Err(trouble);
                break;
            }
        }
        go_on = told(done + 1, wanted.len());
    }
    matches::save_scores(data, &games);
    result
}

fn late(game: &Match) -> bool {
    crate::library::now_unix().saturating_sub(u64::from(game.start)) > LATE
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    use matches::tests::ME;

    type Answers = BTreeMap<String, (u16, Vec<u8>)>;

    /// A stand-in for the site; every path asked for is written down.
    fn site(answers: Answers) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = format!("http://{}/v1", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut request = [0u8; 4096];
                let n = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..n]).into_owned();
                let path = request.split(' ').nth(1).unwrap_or_default().to_string();
                let (status, body) = answers.get(&path).cloned().unwrap_or((404, Vec::new()));
                log.lock().unwrap().push(path);
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        (api, asked)
    }

    fn line(id: u64, start: u64, outcome: i32) -> String {
        format!(
            r#"{{"match_id":{id},"account_id":4242,"start_time":{start},"match_duration_s":1800,
            "game_mode":1,"match_mode":1,"hero_id":13,"hero_level":30,"player_kills":7,
            "player_deaths":2,"player_assists":9,"net_worth":41000,"last_hits":120,"denies":4,
            "player_match_outcome":{outcome},"ranked_delta":null}}"#
        )
    }

    fn file(id: u64) -> String {
        format!("/v1/matches/{id}/metadata/raw?disable_steam=true")
    }

    #[test]
    fn the_list_comes_first_then_the_files_the_site_has() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path();
        let now = crate::library::now_unix();
        let list = format!(
            "[{},{},{}]",
            line(3, now, 1),
            line(2, 1_700_000_000, 2),
            line(1, 1_600_000_000, 5)
        );
        let (api, asked) = site(BTreeMap::from([
            (
                "/v1/players/4242/match-history".into(),
                (200, list.into_bytes()),
            ),
            (file(1), (200, matches::tests::body(1))),
        ]));
        let mut steps = Vec::new();
        let told = |done, total| {
            steps.push((done, total, matches::load(data).len()));
            true
        };
        sync(&api, ME, data, told).unwrap();
        // The three scores were readable before the first file was asked for.
        assert_eq!(steps, [(0, 3, 3), (1, 3, 3), (2, 3, 3), (3, 3, 3)]);
        let games = matches::load(data);
        let game = |id| games.iter().find(|m| m.id == id).unwrap();
        assert_eq!((game(3).partial, game(3).won), (true, Some(true)));
        assert_eq!((game(2).partial, game(2).won), (true, Some(false)));
        let of = game(3);
        assert_eq!((of.kills, of.souls, of.hero), (7, 41000, 13));
        // The full one replaced its score.
        assert!(!game(1).partial && !game(1).points.is_empty());

        // Again: the old game nobody has is not asked for twice, the one that
        // just ended is.
        asked.lock().unwrap().clear();
        sync(&api, ME, data, |_, _| true).unwrap();
        assert_eq!(
            *asked.lock().unwrap(),
            ["/v1/players/4242/match-history".to_string(), file(3)]
        );
        assert_eq!(matches::load(data).len(), 3);
    }

    #[test]
    fn a_refusal_or_a_stop_keeps_what_is_there() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path();
        let list = format!(
            "[{},{}]",
            line(2, 1_700_000_000, 1),
            line(1, 1_600_000_000, 1)
        );
        let history = "/v1/players/4242/match-history".to_string();
        let (api, asked) = site(BTreeMap::from([
            (history.clone(), (200, list.into_bytes())),
            (file(2), (429, Vec::new())),
        ]));
        assert_eq!(sync(&api, ME, data, |_, _| true), Err(Trouble::Busy));
        assert_eq!(
            (matches::load(data).len(), asked.lock().unwrap().len()),
            (2, 2)
        );
        // Switched off in the middle: nothing more is asked.
        assert_eq!(sync(&api, ME, data, |_, _| false), Ok(()));
        assert_eq!(asked.lock().unwrap().len(), 3);

        assert_eq!(sync(&api, 7, data, |_, _| true), Err(Trouble::Nothing));
        let (api, _) = site(BTreeMap::from([(history, (200, b"<html>".to_vec()))]));
        assert!(matches!(
            sync(&api, ME, data, |_, _| true),
            Err(Trouble::Failed(_))
        ));
        assert_eq!(matches::load(data).len(), 2);
        assert_eq!(page(42), "https://statlocker.gg/profile/42");
    }
}
