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

use crate::DownloadRow;
use crate::gamebanana::{GbFile, ModProfile};

pub(crate) use downloads::{Prepared, fetch_and_extract};
pub use downloads::{UpdateNeed, check_one, check_updates_now, update_one};
pub(crate) use page::{category_kind, day, refresh_veils};
pub use page::{start, wire};
pub(crate) use sheet::mod_veiled;
pub(crate) use sheet::veiled;
pub use sheet::{one_click, open, sheet_backdrop};

const SKINS: &str = "Skins";
const DETAIL_IMAGES: usize = 8;
/// Thumbnails fetched at the same time.
const THUMB_WORKERS: usize = 6;

#[derive(Default)]
pub struct StoreState {
    /// Thumbnails on their way: card id, veiled or not.
    pub(super) loading: std::cell::RefCell<std::collections::HashSet<(i32, bool)>>,
    sort: i32,
    category: u64,
    hero: usize,
    query: String,
    page: u32,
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
    skins_id: Option<u64>,
    heroes: Vec<(u64, String)>,
    /// A hero asked for by the library before the hero list arrived.
    wanted_hero: Option<String>,
    summaries: Vec<crate::gamebanana::ModSummary>,
    /// Sensitive mods the player chose to see anyway, until the app closes.
    revealed: HashSet<u64>,
    profile: Option<ModProfile>,
    checked: Vec<bool>,
    downloads: Vec<DownloadRow>,
    /// A 1-click link waiting for its mod page: `(mod id, file id)`.
    one_click: Option<(u64, u64)>,
    /// Stop flags of the running downloads, by row name.
    cancels: HashMap<String, Arc<AtomicBool>>,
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
    pub fn stop_audio(&mut self) {
        self.watch.stop();
        if let Some(mut child) = self.player.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
