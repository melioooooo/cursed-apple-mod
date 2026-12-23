//! Store screen: GameBanana browsing, mod detail and the install pipeline.
//!
//! Network and disk work runs on plain threads; results come back to the UI
//! thread through `crate::on_ui`, which hands over the window and the app state.

mod downloads;
mod page;
mod sheet;

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::DownloadRow;
use crate::gamebanana::{GbFile, ModProfile, ModSummary};

pub(crate) use downloads::{Prepared, fetch_and_extract};
pub use downloads::{UpdateNeed, check_one, check_updates_now, forget, update_one};
pub(crate) use page::{category_kind, day, refresh_veils, show_cards};
pub use page::{start, wire};
pub(crate) use sheet::mod_veiled;
pub(crate) use sheet::veiled;
pub use sheet::{one_click, open, sheet_backdrop};

const SKINS: &str = "Skins";
const DETAIL_IMAGES: usize = 8;
/// A list seen this recently is shown again without asking GameBanana.
const LIST_LIFE: Duration = Duration::from_secs(10 * 60);
/// Thumbnails fetched at the same time.
const THUMB_WORKERS: usize = 6;

/// What GameBanana was asked for: words, sort, category, audio section.
type ListKey = (String, i32, Option<u64>, bool);

/// A list as read so far.
struct List {
    found: Vec<ModSummary>,
    page: u32,
    total: u64,
    ended: bool,
    since: Instant,
}

impl List {
    fn new() -> Self {
        List {
            found: Vec::new(),
            page: 0,
            total: 0,
            ended: false,
            since: Instant::now(),
        }
    }

    /// Add the next page; returns the mods it brought.
    fn add(&mut self, page: Vec<ModSummary>, total: u64) -> Vec<ModSummary> {
        // Popularity shifts between pages: skip what we have.
        let have: HashSet<u64> = self.found.iter().map(|s| s.id).collect();
        let new: Vec<ModSummary> = page.into_iter().filter(|s| !have.contains(&s.id)).collect();
        self.page += 1;
        self.total = total;
        self.ended = new.is_empty();
        self.found.extend(new.iter().cloned());
        new
    }
}

#[derive(Default)]
pub struct StoreState {
    /// Thumbnails on their way: card id, veiled or not.
    pub(super) loading: std::cell::RefCell<std::collections::HashSet<(i32, bool)>>,
    sort: i32,
    category: u64,
    hero: usize,
    query: String,
    /// The audio section (GameBanana "Sounds").
    audio: bool,
    hide_installed: bool,
    /// Cards that keep a thumbnail: those on screen plus one row above and
    /// below, as the grid reports them (`from..to`, card indices).
    view: (usize, usize),
    /// Tiles to a row, as the grid reports it: sections start on a new row.
    cols: usize,
    /// Bumped when the list restarts, so late results are dropped.
    generation: u64,
    /// Same for the mod page being read.
    detail: u64,
    categories: Vec<(u64, String)>,
    /// The category and hero lists are being fetched.
    categories_loading: bool,
    skins_id: Option<u64>,
    heroes: Vec<(u64, String)>,
    /// A hero asked for by the library before the hero list arrived.
    wanted_hero: Option<String>,
    summaries: Vec<ModSummary>,
    /// Lists already read, installed mods included.
    lists: HashMap<ListKey, List>,
    /// Sensitive mods the player chose to see anyway, until the app closes.
    revealed: HashSet<u64>,
    profile: Option<ModProfile>,
    checked: Vec<bool>,
    downloads: Vec<DownloadRow>,
    /// A 1-click link waiting for its mod page: `(mod id, file id)`.
    one_click: Option<(u64, u64)>,
    /// Stop flags of the running downloads, by mod id.
    cancels: HashMap<u64, Arc<AtomicBool>>,
    /// GameBanana mod ids whose installed files left the mod page, with the
    /// page profile fetched for them.
    pub updates: HashMap<u64, (ModProfile, UpdateNeed)>,
    /// A check of the installed mods is running (launch or the My mods button).
    pub updates_checking: bool,
    /// Mods waiting for their turn (one after another for "Update all").
    queue: VecDeque<(ModProfile, Vec<GbFile>)>,
    /// Downloads currently running on background threads.
    active_downloads: usize,
    /// Sound preview being played, and the watch for its end.
    player: Option<std::process::Child>,
    watch: slint::Timer,
}

impl StoreState {
    /// The list the filters ask for.
    fn list_key(&self) -> ListKey {
        let category = match (self.hero, self.skins_id == Some(self.category)) {
            (h, true) if h > 0 => self.heroes.get(h - 1).map(|(id, _)| *id),
            _ => (self.category != 0).then_some(self.category),
        };
        (self.query.clone(), self.sort, category, self.audio)
    }

    /// Waiting for its turn, or downloading now.
    fn busy(&self, id: u64) -> bool {
        self.cancels.contains_key(&id) || self.queue.iter().any(|(p, _)| p.summary.id == id)
    }

    /// Stop `id`'s download, or take it out of the queue, and drop its row.
    fn cancel(&mut self, id: u64) {
        // The thread stops at its next chunk; the row goes now.
        if let Some(flag) = self.cancels.remove(&id) {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.queue.retain(|(p, _)| p.summary.id != id);
        self.downloads.retain(|d| d.id != id as i32);
    }

    /// Whether to fetch the category and hero lists now; marks them on the way.
    fn claim_categories(&mut self) -> bool {
        let missing = self.categories.is_empty() || self.heroes.is_empty();
        let claim = missing && !self.categories_loading;
        self.categories_loading |= claim;
        claim
    }

    pub fn stop_audio(&mut self) {
        self.watch.stop();
        if let Some(mut child) = self.player.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(id: u64) -> ModProfile {
        ModProfile {
            summary: ModSummary {
                id,
                name: "Same name".into(),
                thumb: None,
                category: String::new(),
                subcategory: String::new(),
                downloads: 0,
                likes: 0,
                updated: 0,
                added: 0,
                author: String::new(),
                sensitive: false,
            },
            text: String::new(),
            images: Vec::new(),
            files: Vec::new(),
            audio: None,
        }
    }

    /// `id` downloading, with its row.
    fn running(s: &mut StoreState, id: u64) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        s.cancels.insert(id, flag.clone());
        s.downloads.push(DownloadRow {
            id: id as i32,
            name: "Same name".into(),
            ..Default::default()
        });
        flag
    }

    #[test]
    fn mods_with_the_same_name_cancel_apart() {
        let mut s = StoreState::default();
        let (one, two) = (running(&mut s, 1), running(&mut s, 2));
        s.cancel(1);
        assert!(one.load(std::sync::atomic::Ordering::Relaxed));
        assert!(!two.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(s.downloads.len(), 1);
        assert_eq!(s.downloads[0].id, 2);
        assert!(s.cancels.contains_key(&2));
    }

    #[test]
    fn a_deleted_mod_stops_downloading_but_keeps_its_update_for_undo() {
        let mut s = StoreState::default();
        // The flag also stops a download that ended but was not added yet.
        let flag = running(&mut s, 1);
        s.queue.push_back((profile(2), Vec::new()));
        for id in [1, 2] {
            s.updates.insert(id, (profile(id), UpdateNeed::Choose));
            s.cancel(id);
        }
        assert!(flag.load(std::sync::atomic::Ordering::Relaxed));
        assert!(s.queue.is_empty() && s.downloads.is_empty());
        assert!(s.cancels.is_empty());
        assert_eq!(s.updates.len(), 2);
    }

    #[test]
    fn a_queued_or_running_mod_is_busy() {
        let mut s = StoreState::default();
        assert!(!s.busy(1));
        running(&mut s, 1);
        s.queue.push_back((profile(2), Vec::new()));
        assert!(s.busy(1) && s.busy(2) && !s.busy(3));
    }

    #[test]
    fn a_list_grows_by_pages_without_repeats_then_ends() {
        let page = |ids: &[u64]| {
            ids.iter()
                .map(|id| profile(*id).summary)
                .collect::<Vec<_>>()
        };
        let ids = |l: &[ModSummary]| l.iter().map(|s| s.id).collect::<Vec<_>>();
        let mut l = List::new();
        assert_eq!(ids(&l.add(page(&[1, 2]), 3)), [1, 2]);
        assert_eq!(ids(&l.add(page(&[2, 3]), 3)), [3]);
        assert!(!l.ended);
        assert!(l.add(page(&[]), 3).is_empty());
        assert_eq!((ids(&l.found), l.page, l.ended), (vec![1, 2, 3], 3, true));
    }

    #[test]
    fn each_filter_has_its_own_list() {
        let mut s = StoreState {
            skins_id: Some(5),
            heroes: vec![(50, "Abrams".into())],
            ..Default::default()
        };
        let all = s.list_key();
        s.category = 5;
        let skins = s.list_key();
        s.hero = 1;
        assert_eq!(s.list_key().2, Some(50));
        s.hero = 0;
        assert!(s.list_key() == skins && skins != all);
        s.sort = 1;
        assert!(s.list_key() != skins);
    }

    #[test]
    fn categories_are_asked_once_at_a_time() {
        let mut s = StoreState::default();
        assert!(s.claim_categories());
        assert!(!s.claim_categories());
        s.categories_loading = false;
        assert!(s.claim_categories());
    }
}
