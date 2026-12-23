//! Installed mods: store copies, addons `pakNN` slots, conflicts.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::classify::Kind;
use crate::game::GamePaths;
use crate::vpk;

const STORE: &str = "store";
const TRASH: &str = "trash";
/// The files chosen one by one, gathered in one VPK.
const PICKS: &str = "picks";
/// Start of the names of files copied ahead into `addons/`.
const AHEAD: &str = "cursed-";
const TRASH_ENTRY: &str = "entry.json";
const TRASH_REMOVING: &str = ".removing";
const TRASH_RESTORING: &str = ".restoring";
const INDEX: &str = "library.json";
const BACKUP: &str = "library.json.bak";
const ADD_JOURNAL: &str = ".add.json";
const UPDATE_JOURNAL: &str = ".update.json";
const MAX_SLOT: u8 = 99;
pub const TRASH_DAYS: u64 = 7;
const DAY_SECS: u64 = 24 * 60 * 60;

#[cfg(test)]
thread_local! {
    static FAULT: std::cell::RefCell<Option<&'static str>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
struct FaultGuard;

#[cfg(test)]
impl Drop for FaultGuard {
    fn drop(&mut self) {
        FAULT.with(|slot| *slot.borrow_mut() = None);
    }
}

/// Run `f` with a failure injected at `point` (tests only).
#[cfg(test)]
pub(crate) fn with_fault<T>(point: &'static str, f: impl FnOnce() -> T) -> T {
    FAULT.with(|slot| *slot.borrow_mut() = Some(point));
    let _guard = FaultGuard;
    f()
}

#[cfg(test)]
fn fault(point: &'static str) -> io::Result<()> {
    let hit = FAULT.with(|slot| *slot.borrow() == Some(point));
    if hit {
        Err(io::Error::other(format!("injected fault at {point}")))
    } else {
        Ok(())
    }
}

#[cfg(not(test))]
#[inline]
fn fault(_point: &'static str) -> io::Result<()> {
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum Source {
    #[serde(rename = "gamebanana")]
    GameBanana {
        mod_id: u64,
        file_ids: Vec<u64>,
        version: i64,
    },
    #[serde(rename = "local")]
    Local,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InstalledVpk {
    pub stored: PathBuf,
    pub files: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InstalledMod {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub hero: Option<String>,
    pub source: Source,
    pub vpks: Vec<InstalledVpk>,
    pub enabled: bool,
    pub order: u32,
    /// GameBanana preview picture; empty when the mod has none.
    #[serde(default)]
    pub image: Option<String>,
    /// GameBanana marks it adult or suggestive; `None` until its page is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensitive: Option<bool>,
    /// Since when no profile uses it (Unix seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_since: Option<u64>,
}

/// The game reads 99 numbered paks at most.
pub const NO_SLOT: &str = "no free pak slot (1..=99)";

#[derive(Serialize, Deserialize, Clone, Debug)]
struct TrashEntry {
    #[serde(rename = "mod")]
    mod_entry: InstalledMod,
    /// Names of profiles where the mod was enabled.
    profiles: Vec<String>,
    /// Position of the mod in each profile's enabled list.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    positions: BTreeMap<String, usize>,
    removed_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrashItem {
    pub id: String,
    pub name: String,
    pub removed_at: u64,
    /// Days before `purge_trash` drops it, at least 1.
    pub days_left: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    /// Enabled mod ids, in load order.
    pub enabled: Vec<String>,
}

/// Cheap identity of one file on disk. `inode` is only available on Unix.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    modified: Option<(u64, u32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inode: Option<u64>,
}

impl FileStamp {
    fn of(meta: &fs::Metadata) -> Option<Self> {
        if !meta.is_file() {
            return None;
        }
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| (d.as_secs(), d.subsec_nanos()));
        #[cfg(unix)]
        let inode = Some(std::os::unix::fs::MetadataExt::ino(meta));
        #[cfg(not(unix))]
        let inode = None;
        Some(Self {
            len: meta.len(),
            modified,
            inode,
        })
    }

    /// True when `meta` still describes the exact file this stamp recorded.
    fn matches(&self, meta: &fs::Metadata) -> bool {
        if !meta.is_file() || meta.len() != self.len {
            return false;
        }
        if self.modified.is_some() {
            let now = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| (d.as_secs(), d.subsec_nanos()));
            if now != self.modified {
                return false;
            }
        }
        #[cfg(unix)]
        if let Some(inode) = self.inode
            && std::os::unix::fs::MetadataExt::ino(meta) != inode
        {
            return false;
        }
        true
    }
}

/// What the stored VPK looked like when it was placed in a slot, so a later
/// `sync` can tell an untouched file from a changed or foreign one, even when
/// the stored file itself is gone (mod removed or updated).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct SlotMeta {
    len: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    modified: Option<(u64, u32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inode: Option<u64>,
    /// False while the journal is written before this slot's file is placed.
    #[serde(default = "default_true")]
    placed: bool,
    /// Identity of the destination file we placed (or inherited) in this slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dest: Option<FileStamp>,
}

impl SlotMeta {
    /// Same stored source: the fields copied from `fingerprint`.
    fn same_source(&self, other: &SlotMeta) -> bool {
        self.len == other.len && self.modified == other.modified && self.inode == other.inode
    }
}

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct MovedFile {
    from: PathBuf,
    name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct AddJournal {
    id: String,
    moved: Vec<MovedFile>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct ExpectedVpk {
    name: String,
    files: Vec<String>,
    stamp: SlotMeta,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct UpdateMarker {
    mod_id: u64,
    file_ids: Vec<u64>,
    version: i64,
    files: Vec<MovedFile>,
    /// What the new store files must look like once the update is saved.
    #[serde(default)]
    expected: Vec<ExpectedVpk>,
}

#[derive(Serialize, Deserialize, Default)]
struct Index {
    #[serde(default)]
    mods: Vec<InstalledMod>,
    #[serde(default)]
    slots: BTreeMap<u8, PathBuf>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    slot_meta: BTreeMap<u8, SlotMeta>,
    #[serde(default)]
    profiles: Vec<Profile>,
    #[serde(default)]
    active: usize,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    choices: BTreeMap<String, String>,
}

#[derive(Clone)]
pub struct Library {
    pub mods: Vec<InstalledMod>,
    slots: BTreeMap<u8, PathBuf>,
    slot_meta: BTreeMap<u8, SlotMeta>,
    profiles: Vec<Profile>,
    active: usize,
    /// File shared by several mods -> the mod it is taken from, whatever the
    /// load order.
    choices: BTreeMap<String, String>,
    data: PathBuf,
    /// The window is up: `sync` never copies files itself, it lists them in
    /// `waiting` when the game is on another drive than the store.
    pub defer_copies: bool,
    /// `(stored file, its copy on the game's drive)`, for `copy_ahead`.
    waiting: Vec<(PathBuf, PathBuf)>,
    /// For one run of the game (a mod tried alone, the search for a faulty
    /// one): these mods go in `addons/` whatever is on. Never saved, so the
    /// next launch puts all back.
    pub only: Option<BTreeSet<String>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Conflict {
    pub path: String,
    pub winner: String,
    pub losers: Vec<String>,
    /// The player decided this one.
    pub chosen: bool,
}

impl Library {
    /// Empty library rooted at `data`, used when `library.json` is unreadable.
    pub fn new(data: &Path) -> Self {
        Self {
            mods: Vec::new(),
            slots: BTreeMap::new(),
            slot_meta: BTreeMap::new(),
            profiles: vec![Profile {
                name: "Principal".to_string(),
                enabled: Vec::new(),
            }],
            active: 0,
            choices: BTreeMap::new(),
            data: data.to_path_buf(),
            defer_copies: false,
            waiting: Vec::new(),
            only: None,
        }
    }

    fn from_index(data: &Path, index: Index) -> Self {
        let Index {
            mut mods,
            slots,
            mut slot_meta,
            mut profiles,
            active,
            choices,
        } = index;
        // Older libraries stored codenames: one name per hero.
        for m in &mut mods {
            m.hero = m.hero.as_deref().map(hero_name);
            // Mods adopted from DMM before 0.1.4 had no version, so
            // they were never checked for updates.
            if let Source::GameBanana { version, .. } = &mut m.source
                && *version == 0
            {
                *version = m.vpks.first().map_or(0, |v| file_date(&v.stored));
            }
        }
        // Libraries written before slot metadata existed: take it from the
        // stored files still present.
        slot_meta.retain(|nn, _| slots.contains_key(nn));
        for (nn, from) in &slots {
            if !slot_meta.contains_key(nn)
                && let Some(meta) = fingerprint(from)
            {
                slot_meta.insert(*nn, meta);
            }
        }
        if profiles.is_empty() {
            profiles.push(Profile {
                name: "Principal".to_string(),
                enabled: enabled_ids(&mods),
            });
        }
        let active = active.min(profiles.len() - 1);
        Self {
            mods,
            slots,
            slot_meta,
            profiles,
            active,
            choices,
            data: data.to_path_buf(),
            defer_copies: false,
            waiting: Vec::new(),
            only: None,
        }
    }

    fn parse_index(data: &Path, bytes: &[u8]) -> io::Result<Self> {
        let index: Index = serde_json::from_slice(bytes).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("library.json: {e}"))
        })?;
        Ok(Self::from_index(data, index))
    }

    pub fn load(data: &Path) -> io::Result<Self> {
        let file = data.join(INDEX);
        match fs::read(&file) {
            Ok(bytes) => Self::parse_index(data, &bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                Ok(Self::from_index(data, Index::default()))
            }
            Err(e) => Err(e),
        }
    }

    /// True when a previous quarantine kept `library.json.corrupt-*` next to
    /// the data, so a missing index is not a first run.
    pub fn quarantined_index_exists(data: &Path) -> bool {
        let Ok(entries) = fs::read_dir(data) else {
            return false;
        };
        entries.flatten().any(|item| {
            item.file_name()
                .to_str()
                .is_some_and(|name| name.starts_with("library.json.corrupt-"))
        })
    }

    /// True when the previous index kept next to `library.json` parses.
    pub fn backup_readable(data: &Path) -> bool {
        fs::read(data.join(BACKUP))
            .ok()
            .and_then(|bytes| Self::parse_index(data, &bytes).ok())
            .is_some()
    }

    /// Parse `library.json.bak` like `load`, without touching the broken
    /// current file and without quarantining the backup.
    pub fn load_backup(data: &Path) -> io::Result<Self> {
        let bytes = fs::read(data.join(BACKUP))?;
        Self::parse_index(data, &bytes)
    }

    /// Rebuild a list from `store/<id>/` folders when `library.json` and its
    /// backup are both unreadable. Every mod starts disabled.
    pub fn rebuild_from_store(data: &Path) -> io::Result<Self> {
        // Recover interrupted store work first, with the entries the store
        // still holds as context, then list what actually remains.
        let mut scratch = Self::scan_store(data)?;
        if let Err(e) = scratch.recover_store() {
            crate::log::line(&format!("store recovery before rebuild failed: {e}"));
        }
        let mut lib = Self::scan_store(data)?;
        lib.save()?;
        Ok(lib)
    }

    fn scan_store(data: &Path) -> io::Result<Self> {
        let store = data.join(STORE);
        let mut dirs: Vec<(String, PathBuf)> = Vec::new();
        if let Ok(entries) = fs::read_dir(&store) {
            for item in entries.flatten() {
                let path = item.path();
                if !path.is_dir() {
                    continue;
                }
                let Some(name) = item.file_name().to_str().map(str::to_string) else {
                    continue;
                };
                if name.ends_with(".new") || name.ends_with(".old") {
                    continue;
                }
                dirs.push((name, path));
            }
        }
        dirs.sort_by(|a, b| a.0.cmp(&b.0));
        let mut lib = Self::new(data);
        let mut order = 0u32;
        for (id, dir) in dirs {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            let mut files: Vec<PathBuf> = entries
                .flatten()
                .map(|item| item.path())
                .filter(|path| path.is_file())
                .collect();
            files.sort();
            let mut vpks = Vec::new();
            let mut paths = Vec::new();
            let mut valid = true;
            for file in files {
                match vpk::list_paths(&file) {
                    Ok(list) => {
                        paths.extend(list.iter().cloned());
                        vpks.push(InstalledVpk {
                            stored: file,
                            files: list,
                        });
                    }
                    Err(_) => {
                        valid = false;
                        break;
                    }
                }
            }
            if !valid || vpks.is_empty() {
                continue;
            }
            let kind = crate::classify::kind_from_paths(&paths);
            let hero = crate::classify::hero_from_paths(&paths);
            let source = match id.strip_prefix("gb-").and_then(|n| n.parse::<u64>().ok()) {
                Some(mod_id) => Source::GameBanana {
                    mod_id,
                    file_ids: Vec::new(),
                    version: vpks.first().map_or(0, |v| file_date(&v.stored)),
                },
                None => Source::Local,
            };
            order += 1;
            lib.mods.push(InstalledMod {
                id: id.clone(),
                name: id,
                kind,
                hero,
                source,
                vpks,
                enabled: false,
                order,
                image: None,
                sensitive: None,
                off_since: None,
            });
        }
        Ok(lib)
    }

    /// Forget the slots we placed without touching any file. Used when the
    /// game folder changes so a stale map never deletes files in the new one.
    pub fn clear_slots(&mut self) {
        if self.slots.is_empty() && self.slot_meta.is_empty() {
            return;
        }
        self.slots.clear();
        self.slot_meta.clear();
        let _ = self.save();
    }

    pub fn save(&mut self) -> io::Result<()> {
        self.sync_active_profile();
        self.date_unused();
        fs::create_dir_all(&self.data)?;
        let index = Index {
            mods: self.mods.clone(),
            slots: self.slots.clone(),
            slot_meta: self.slot_meta.clone(),
            profiles: self.profiles.clone(),
            active: self.active,
            choices: self.choices.clone(),
        };
        let json = serde_json::to_vec_pretty(&index)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        crate::config::write_atomic(&self.data.join(INDEX), &json)
    }

    /// True when `id` is not used by an installed mod, a trash folder or a
    /// leftover store folder, so local ids never collide with a removed mod.
    fn id_free(&self, id: &str) -> bool {
        if self.mods.iter().any(|m| m.id == id) {
            return false;
        }
        let store = self.data.join(STORE);
        let trash = self.data.join(TRASH);
        !trash.join(id).exists()
            && !store.join(id).exists()
            && !store.join(format!("{id}.new")).exists()
            && !store.join(format!("{id}.old")).exists()
            && !store.join(format!("{id}{ADD_JOURNAL}")).exists()
            && !store.join(format!("{id}{UPDATE_JOURNAL}")).exists()
            && !read_trash(&self.data)
                .iter()
                .any(|(_, entry)| entry.mod_entry.id == id)
    }

    /// Move VPK files into the store and register the mod (disabled). The
    /// move is staged with a journal so a failure or a stop never leaves a
    /// half-added mod or loses the incoming file.
    pub fn add(
        &mut self,
        name: &str,
        kind: Kind,
        hero: Option<&str>,
        source: Source,
        vpk_files: Vec<PathBuf>,
    ) -> io::Result<String> {
        let id = match &source {
            Source::GameBanana { mod_id, .. } => format!("gb-{mod_id}"),
            Source::Local => {
                let mut n = 1u32;
                loop {
                    let id = format!("local-{n}");
                    if self.id_free(&id) {
                        break id;
                    }
                    n += 1;
                }
            }
        };
        if self.mods.iter().any(|m| m.id == id) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("mod {id} is already installed"),
            ));
        }
        let store = self.data.join(STORE);
        fs::create_dir_all(&store)?;
        let dir = store.join(&id);
        if dir.exists() {
            // No library entry points here (checked above): a list rebuilt or
            // started empty kept the old store folder. Preserve it in the
            // trash so reinstalling the same fixed GameBanana id can proceed.
            self.preserve_orphan_store(&id, &dir)?;
        }
        let staging = store.join(format!("{id}.new"));
        let journal_path = store.join(format!("{id}{ADD_JOURNAL}"));
        let _ = fs::remove_dir_all(&staging);

        let mut moved = Vec::with_capacity(vpk_files.len());
        for file in &vpk_files {
            let file_name = file
                .file_name()
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "VPK path has no file name")
                })?
                .to_string_lossy()
                .into_owned();
            moved.push(MovedFile {
                from: file.clone(),
                name: file_name,
            });
        }
        write_json(
            &journal_path,
            &AddJournal {
                id: id.clone(),
                moved: moved.clone(),
            },
        )?;

        let staged: io::Result<Vec<InstalledVpk>> = (|| {
            fs::create_dir_all(&staging)?;
            for item in &moved {
                move_file(&item.from, &staging.join(&item.name))?;
            }
            let mut vpks = Vec::with_capacity(moved.len());
            for item in &moved {
                let files = vpk::list_paths(&staging.join(&item.name))?;
                vpks.push(InstalledVpk {
                    stored: dir.join(&item.name),
                    files,
                });
            }
            Ok(vpks)
        })();
        let vpks = match staged {
            Ok(vpks) => vpks,
            Err(e) => {
                rollback_moved(&staging, &moved);
                let _ = fs::remove_dir_all(&staging);
                let _ = fs::remove_file(&journal_path);
                return Err(e);
            }
        };
        if let Err(e) = fs::rename(&staging, &dir) {
            rollback_moved(&staging, &moved);
            let _ = fs::remove_dir_all(&staging);
            let _ = fs::remove_file(&journal_path);
            return Err(e);
        }

        let mods_before = self.mods.clone();
        let profiles_before = self.profiles.clone();
        let order = self.mods.iter().map(|m| m.order).max().unwrap_or(0) + 1;
        // Choices made for a mod that had this id before.
        self.choices.retain(|_, chosen| *chosen != id);
        self.mods.push(InstalledMod {
            id: id.clone(),
            name: name.to_string(),
            kind,
            hero: hero.map(hero_name),
            source,
            vpks,
            enabled: false,
            order,
            image: None,
            sensitive: None,
            off_since: None,
        });
        if let Err(e) = fault("add.before_save").and_then(|()| self.save()) {
            self.mods = mods_before;
            self.profiles = profiles_before;
            rollback_moved(&dir, &moved);
            let _ = fs::remove_dir_all(&dir);
            let _ = fs::remove_file(&journal_path);
            return Err(e);
        }
        let _ = fs::remove_file(&journal_path);
        Ok(id)
    }

    /// True when every enabled mod sits in a slot of `addons/`, same size,
    /// and nothing we placed is left over.
    pub fn synced(&self, game: &GamePaths) -> bool {
        let wanted = self.wanted();
        wanted.len() == self.slots.len()
            && wanted.iter().all(|stored| {
                self.slots.iter().any(|(slot, from)| {
                    let size = |p: &Path| fs::metadata(p).map(|m| m.len()).ok();
                    from == stored
                        && size(&game.addons().join(pak_name(*slot)))
                            .is_some_and(|n| Some(n) == size(stored))
                })
            })
    }

    /// Folder holding `library.json` and the stored mods.
    pub fn data(&self) -> &Path {
        &self.data
    }

    /// Our `pakNN` slots in `addons/` and the stored VPK each one holds.
    pub fn placed(&self) -> &BTreeMap<u8, PathBuf> {
        &self.slots
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    pub fn active(&self) -> usize {
        self.active
    }

    /// Copy the current on/off state into a new profile, named uniquely.
    pub fn create_profile(&mut self, name: &str) -> io::Result<usize> {
        self.sync_active_profile();
        let enabled = self.current_enabled();
        self.create_profile_with(name, enabled)
    }

    /// Create a profile with an explicit set of enabled ids (used by import).
    pub fn create_profile_with(&mut self, name: &str, enabled: Vec<String>) -> io::Result<usize> {
        let base = name.trim();
        if base.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "profile name is empty",
            ));
        }
        let name = self.unique_name(base);
        self.profiles.push(Profile { name, enabled });
        let index = self.profiles.len() - 1;
        self.save()?;
        Ok(index)
    }

    pub fn rename_profile(&mut self, index: usize, name: &str) -> io::Result<()> {
        if index >= self.profiles.len() {
            return Err(profile_not_found(index));
        }
        let base = name.trim();
        if base.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "profile name is empty",
            ));
        }
        let name = self.unique_name_excluding(base, Some(index));
        self.profiles[index].name = name;
        self.save()
    }

    pub fn delete_profile(&mut self, index: usize, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        if index >= self.profiles.len() {
            return Err(profile_not_found(index));
        }
        if self.profiles.len() == 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "cannot delete the last profile",
            ));
        }
        self.sync_active_profile();
        self.profiles.remove(index);
        if index < self.active {
            self.active -= 1;
            self.save()
        } else if index == self.active {
            self.active = 0;
            let enabled = self.profiles[0].enabled.clone();
            self.apply_enabled(&enabled, game)
        } else {
            self.save()
        }
    }

    pub fn switch_profile(&mut self, index: usize, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        self.switch_profile_checked(index, game)
    }

    /// `switch_profile` for a caller that already checked that Deadlock is
    /// closed.
    pub fn switch_profile_checked(&mut self, index: usize, game: &GamePaths) -> io::Result<()> {
        if index >= self.profiles.len() {
            return Err(profile_not_found(index));
        }
        self.sync_active_profile();
        let enabled = self.profiles[index].enabled.clone();
        self.active = index;
        self.apply_enabled(&enabled, game)
    }

    fn apply_enabled_state(&mut self, enabled: &[String]) {
        let mut chosen: Vec<String> = Vec::new();
        let mut rank = 0u32;
        for id in enabled {
            let Some(m) = self.mods.iter().find(|m| &m.id == id) else {
                continue;
            };
            if m.kind == Kind::Skin
                && let Some(hero) = &m.hero
                && chosen.iter().any(|c| {
                    self.mods.iter().find(|m| &m.id == c).is_some_and(|o| {
                        o.kind == Kind::Skin
                            && o.hero
                                .as_deref()
                                .is_some_and(|h| h.eq_ignore_ascii_case(hero))
                    })
                })
            {
                continue;
            }
            chosen.push(id.clone());
            rank += 1;
            if let Some(m) = self.mods.iter_mut().find(|m| &m.id == id) {
                m.enabled = true;
                m.order = rank;
            }
        }
        let mut rest: Vec<(u32, String)> = self
            .mods
            .iter()
            .filter(|m| !chosen.contains(&m.id))
            .map(|m| (m.order, m.id.clone()))
            .collect();
        rest.sort();
        for (_, id) in rest {
            if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
                m.enabled = false;
                rank += 1;
                m.order = rank;
            }
        }
    }

    fn apply_enabled(&mut self, enabled: &[String], game: &GamePaths) -> io::Result<()> {
        self.apply_enabled_state(enabled);
        self.save()?;
        self.sync_checked(game)
    }

    pub fn unique_name(&self, base: &str) -> String {
        self.unique_name_excluding(base, None)
    }

    fn unique_name_excluding(&self, base: &str, skip: Option<usize>) -> String {
        let taken = |name: &str| {
            self.profiles
                .iter()
                .enumerate()
                .any(|(i, p)| Some(i) != skip && p.name == name)
        };
        if !taken(base) {
            return base.to_string();
        }
        (2..)
            .map(|n| format!("{base} ({n})"))
            .find(|name| !taken(name))
            .unwrap()
    }

    fn current_enabled(&self) -> Vec<String> {
        enabled_ids(&self.mods)
    }

    /// Keep the active profile's enabled list in step with the mods.
    fn sync_active_profile(&mut self) {
        let enabled = self.current_enabled();
        if let Some(profile) = self.profiles.get_mut(self.active) {
            profile.enabled = enabled;
        }
    }

    fn date_unused(&mut self) {
        let used: HashSet<&String> = self.profiles.iter().flat_map(|p| &p.enabled).collect();
        for m in &mut self.mods {
            if used.contains(&m.id) {
                m.off_since = None;
            } else if m.off_since.is_none() {
                m.off_since = Some(now_unix());
            }
        }
    }

    /// The mods no profile uses and their size, the biggest first.
    pub fn unused(&self) -> Vec<(&InstalledMod, u64)> {
        let used: HashSet<&String> = self.profiles.iter().flat_map(|p| &p.enabled).collect();
        let size = |m: &InstalledMod| {
            let files = m.vpks.iter().filter_map(|v| fs::metadata(&v.stored).ok());
            files.map(|f| f.len()).sum()
        };
        let mut out: Vec<(&InstalledMod, u64)> = self
            .mods
            .iter()
            .filter(|m| !m.enabled && !used.contains(&m.id))
            .map(|m| (m, size(m)))
            .collect();
        out.sort_by_key(|(_, size)| std::cmp::Reverse(*size));
        out
    }

    pub fn set_image(&mut self, id: &str, url: String, sensitive: bool) -> io::Result<()> {
        if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
            m.image = Some(url);
            m.sensitive = Some(sensitive);
        }
        self.save()
    }

    /// Switch a mod off without touching the game folder (the next `sync` does).
    pub fn disable(&mut self, id: &str) {
        if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
            m.enabled = false;
        }
    }

    /// Swap a mod's files for a newer version, keeping its place and state.
    /// Files move through `.new`, the old folder is kept as `.old` and a
    /// marker records what to roll back if the app stops before the save.
    pub fn update(
        &mut self,
        id: &str,
        vpk_files: Vec<PathBuf>,
        file_ids: Vec<u64>,
        version: i64,
        game: &GamePaths,
    ) -> io::Result<()> {
        crate::game::ensure_closed()?;
        let mod_id = match self.get(id)?.source {
            Source::GameBanana { mod_id, .. } => mod_id,
            Source::Local => return Err(not_found(id)),
        };
        let store = self.data.join(STORE);
        let dir = store.join(id);
        let old = store.join(format!("{id}.old"));
        let staging = store.join(format!("{id}.new"));
        let marker_path = store.join(format!("{id}{UPDATE_JOURNAL}"));
        let _ = fs::remove_dir_all(&staging);

        let mut files = Vec::with_capacity(vpk_files.len());
        for file in &vpk_files {
            let name = file
                .file_name()
                .ok_or_else(|| not_found(id))?
                .to_string_lossy()
                .into_owned();
            files.push(MovedFile {
                from: file.clone(),
                name,
            });
        }
        let mut marker = UpdateMarker {
            mod_id,
            file_ids: file_ids.clone(),
            version,
            files: files.clone(),
            expected: Vec::new(),
        };
        write_json(&marker_path, &marker)?;

        let staged: io::Result<(Vec<InstalledVpk>, Vec<ExpectedVpk>)> = (|| {
            fs::create_dir_all(&staging)?;
            for item in &files {
                move_file(&item.from, &staging.join(&item.name))?;
            }
            let mut vpks = Vec::with_capacity(files.len());
            let mut expected = Vec::with_capacity(files.len());
            for item in &files {
                let path = staging.join(&item.name);
                let files_in = vpk::list_paths(&path)?;
                let stamp = fingerprint(&path).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::NotFound, "staged update file vanished")
                })?;
                expected.push(ExpectedVpk {
                    name: item.name.clone(),
                    files: files_in.clone(),
                    stamp,
                });
                vpks.push(InstalledVpk {
                    stored: dir.join(&item.name),
                    files: files_in,
                });
            }
            Ok((vpks, expected))
        })();
        let (vpks, expected) = match staged {
            Ok(vpks) => vpks,
            Err(e) => {
                rollback_moved(&staging, &files);
                let _ = fs::remove_dir_all(&staging);
                let _ = fs::remove_file(&marker_path);
                return Err(e);
            }
        };
        // The marker now names the exact files the save must point at, so a
        // crash before the swap cannot be mistaken for a finished update.
        marker.expected = expected;
        if let Err(e) = write_json(&marker_path, &marker) {
            rollback_moved(&staging, &files);
            let _ = fs::remove_dir_all(&staging);
            let _ = fs::remove_file(&marker_path);
            return Err(e);
        }
        if let Err(e) = fs::rename(&dir, &old) {
            rollback_moved(&staging, &files);
            let _ = fs::remove_dir_all(&staging);
            let _ = fs::remove_file(&marker_path);
            return Err(e);
        }
        if let Err(e) = fs::rename(&staging, &dir) {
            let _ = fs::rename(&old, &dir);
            rollback_moved(&staging, &files);
            let _ = fs::remove_dir_all(&staging);
            let _ = fs::remove_file(&marker_path);
            return Err(e);
        }
        if let Err(e) = fault("update.mid_swap") {
            rollback_update_swap(&dir, &old, &staging, &marker_path, &files);
            return Err(e);
        }

        let mods_before = self.mods.clone();
        let profiles_before = self.profiles.clone();
        if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
            m.vpks = vpks;
            m.source = Source::GameBanana {
                mod_id,
                file_ids,
                version,
            };
        }
        if let Err(e) = fault("update.before_save").and_then(|()| self.save()) {
            self.mods = mods_before;
            self.profiles = profiles_before;
            rollback_update_swap(&dir, &old, &staging, &marker_path, &files);
            return Err(e);
        }
        let _ = fs::remove_dir_all(&old);
        let _ = fs::remove_file(&marker_path);
        self.sync_checked(game)
    }

    /// Enable or disable a mod. Enabling a skin disables other skins of the
    /// same hero. Always re-syncs the addons folder.
    /// Returns the names of the skins it switched off.
    pub fn set_enabled(&mut self, id: &str, on: bool, game: &GamePaths) -> io::Result<Vec<String>> {
        crate::game::ensure_closed()?;
        let (kind, hero) = {
            let m = self.get(id)?;
            (m.kind, m.hero.clone())
        };
        let mut off = Vec::new();
        if on
            && kind == Kind::Skin
            && let Some(hero) = &hero
        {
            let same_hero: Vec<String> = self
                .mods
                .iter()
                .filter(|m| {
                    m.id != id
                        && m.enabled
                        && m.kind == Kind::Skin
                        && m.hero
                            .as_deref()
                            .is_some_and(|h| h.eq_ignore_ascii_case(hero))
                })
                .map(|m| m.id.clone())
                .collect();
            for other in same_hero {
                if let Some(m) = self.mods.iter_mut().find(|m| m.id == other) {
                    m.enabled = false;
                    off.push(m.name.clone());
                }
            }
        }
        self.get_mut(id)?.enabled = on;
        self.save()?;
        self.sync_checked(game)?;
        Ok(off)
    }

    /// Load `id` before every other mod so it wins all its conflicts, keeping
    /// the others in their order, then place the files again.
    pub fn put_first(&mut self, id: &str, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        self.get(id)?;
        let mut ids: Vec<(u32, String)> = self
            .mods
            .iter()
            .map(|m| (if m.id == id { 0 } else { m.order + 1 }, m.id.clone()))
            .collect();
        ids.sort();
        for (rank, (_, mod_id)) in ids.iter().enumerate() {
            self.get_mut(mod_id)?.order = rank as u32 + 1;
        }
        for conflict in self.conflicts() {
            if conflict.winner == id || conflict.losers.iter().any(|loser| loser == id) {
                self.choices.insert(conflict.path, id.to_string());
            }
        }
        self.save()?;
        self.sync_checked(game)
    }

    /// Take these shared files from `id`, whatever the load order.
    pub fn choose(&mut self, paths: &[String], id: &str, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        self.get(id)?;
        let before = self.choices.clone();
        for path in paths {
            self.choices.insert(path.clone(), id.to_string());
        }
        if let Err(e) = self.build_picks().and_then(|_| self.save()) {
            self.choices = before;
            return Err(e);
        }
        self.sync_checked(game)
    }

    /// The shown name only: files keep theirs, and `update` leaves it alone.
    pub fn set_name(&mut self, id: &str, name: &str) -> io::Result<()> {
        let name: String = name.trim().chars().take(80).collect();
        if name.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "mod name is empty",
            ));
        }
        self.get_mut(id)?.name = name;
        self.save()
    }

    pub fn set_kind(&mut self, id: &str, kind: Kind) -> io::Result<()> {
        self.get_mut(id)?.kind = kind;
        self.save()
    }

    /// Returns the trash key, which `restore` takes back.
    pub fn remove(&mut self, id: &str, game: &GamePaths) -> io::Result<String> {
        crate::game::ensure_closed()?;
        let index = self
            .mods
            .iter()
            .position(|m| m.id == id)
            .ok_or_else(|| not_found(id))?;
        let removed = self.mods[index].clone();
        let mut profiles = Vec::new();
        let mut positions = BTreeMap::new();
        let mut new_profiles = self.profiles.clone();
        for profile in &mut new_profiles {
            if let Some(pos) = profile.enabled.iter().position(|enabled| enabled == id) {
                profiles.push(profile.name.clone());
                positions.insert(profile.name.clone(), pos);
                profile.enabled.remove(pos);
            }
        }
        let (key, trash_dir) = self.fresh_trash_dir(&removed.id)?;
        let entry = TrashEntry {
            mod_entry: removed.clone(),
            profiles,
            positions,
            removed_at: now_unix(),
        };
        let marker = trash_dir.join(TRASH_REMOVING);
        let store_dir = self.data.join(STORE).join(&removed.id);
        let cleanup = |trash_dir: &Path| {
            let _ = fs::remove_file(trash_dir.join(TRASH_ENTRY));
            let _ = fs::remove_file(trash_dir.join(TRASH_REMOVING));
            let _ = fs::remove_dir(trash_dir);
        };
        if let Err(e) = write_json(&marker, &()) {
            cleanup(&trash_dir);
            return Err(e);
        }
        if let Err(e) = write_trash_entry(&trash_dir, &entry) {
            cleanup(&trash_dir);
            return Err(e);
        }
        if let Err(e) = fault("remove.after_entry") {
            cleanup(&trash_dir);
            return Err(e);
        }

        let mut moved_names: Vec<String> = Vec::new();
        let move_res: io::Result<()> = (|| {
            if store_dir.exists() {
                for item in fs::read_dir(&store_dir)? {
                    let item = item?;
                    let name = item.file_name();
                    move_file(&item.path(), &trash_dir.join(&name))?;
                    moved_names.push(name.to_string_lossy().into_owned());
                }
            }
            Ok(())
        })();
        if let Err(e) = move_res {
            move_back_to_store(&trash_dir, &store_dir, &moved_names);
            cleanup(&trash_dir);
            return Err(e);
        }

        let mods_before = self.mods.clone();
        let profiles_before = self.profiles.clone();
        self.mods.remove(index);
        self.profiles = new_profiles;
        if let Err(e) = fault("remove.before_save").and_then(|()| self.save()) {
            self.mods = mods_before;
            self.profiles = profiles_before;
            move_back_to_store(&trash_dir, &store_dir, &moved_names);
            cleanup(&trash_dir);
            return Err(e);
        }
        let _ = fs::remove_file(&marker);
        let _ = fs::remove_dir(&store_dir);
        self.sync_checked(game)?;
        Ok(key)
    }

    /// Removed mods, newest first. The id is the folder holding the entry;
    /// it differs from the mod id when an older copy is still in the trash.
    pub fn trash(&self) -> Vec<TrashItem> {
        let mut items = read_trash(&self.data)
            .into_iter()
            .map(|(dir, entry)| TrashItem {
                id: dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                name: entry.mod_entry.name,
                removed_at: entry.removed_at,
                days_left: (entry.removed_at + TRASH_DAYS * DAY_SECS)
                    .saturating_sub(now_unix())
                    .div_ceil(DAY_SECS)
                    .clamp(1, TRASH_DAYS),
            })
            .collect::<Vec<_>>();
        items.sort_by_key(|item| std::cmp::Reverse(item.removed_at));
        items
    }

    pub fn trash_size(&self) -> u64 {
        let files = read_trash(&self.data)
            .into_iter()
            .filter_map(|(dir, _)| fs::read_dir(dir).ok())
            .flat_map(|files| files.flatten());
        files
            .filter_map(|f| f.metadata().ok())
            .map(|f| f.len())
            .sum()
    }

    /// Delete for good what is in the trash.
    pub fn empty_trash(&self) -> io::Result<()> {
        for (dir, _) in read_trash(&self.data) {
            fs::remove_dir_all(dir)?;
        }
        Ok(())
    }

    pub fn restore(&mut self, id: &str, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        let trash_dir = self.data.join(TRASH).join(id);
        let raw = fs::read(trash_dir.join(TRASH_ENTRY))?;
        let mut entry: TrashEntry = serde_json::from_slice(&raw).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("{TRASH_ENTRY}: {e}"))
        })?;
        let mod_id = entry.mod_entry.id.clone();
        if self.mods.iter().any(|m| m.id == mod_id) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("mod {mod_id} is already installed"),
            ));
        }
        for vpk in &entry.mod_entry.vpks {
            let name = vpk.stored.file_name().ok_or_else(|| not_found(&mod_id))?;
            if !trash_dir.join(name).exists() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("trash entry {id} is missing {}", name.to_string_lossy()),
                ));
            }
        }
        let store_dir = self.data.join(STORE).join(&mod_id);
        let marker = trash_dir.join(TRASH_RESTORING);
        if store_dir.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("store folder {mod_id} is already there"),
            ));
        }
        write_json(&marker, &())?;

        let mut moved_names: Vec<String> = Vec::new();
        let move_res: io::Result<()> = (|| {
            fs::create_dir_all(&store_dir)?;
            for vpk in &mut entry.mod_entry.vpks {
                let name = vpk.stored.file_name().ok_or_else(|| not_found(id))?;
                let target = store_dir.join(name);
                move_file(&trash_dir.join(name), &target)?;
                moved_names.push(name.to_string_lossy().into_owned());
                vpk.stored = target;
            }
            Ok(())
        })();
        if let Err(e) = move_res {
            if move_back_to_trash(&trash_dir, &store_dir, &moved_names) {
                let _ = fs::remove_file(&marker);
            }
            return Err(e);
        }
        if let Err(e) = fault("restore.mid_move") {
            if move_back_to_trash(&trash_dir, &store_dir, &moved_names) {
                let _ = fs::remove_file(&marker);
            }
            return Err(e);
        }

        let mods_before = self.mods.clone();
        let profiles_before = self.profiles.clone();
        let slots_before = self.slots.clone();
        let slot_meta_before = self.slot_meta.clone();
        self.mods.push(entry.mod_entry.clone());
        for name in &entry.profiles {
            let Some(profile) = self.profiles.iter_mut().find(|p| &p.name == name) else {
                continue;
            };
            if profile.enabled.iter().any(|enabled| enabled == &mod_id) {
                continue;
            }
            let pos = entry
                .positions
                .get(name)
                .copied()
                .unwrap_or(profile.enabled.len())
                .min(profile.enabled.len());
            profile.enabled.insert(pos, mod_id.clone());
        }
        let enabled = self.profiles[self.active].enabled.clone();
        self.apply_enabled_state(&enabled);
        if let Err(e) = fault("restore.before_save").and_then(|()| self.save()) {
            self.mods = mods_before;
            self.profiles = profiles_before;
            self.slots = slots_before;
            self.slot_meta = slot_meta_before;
            if move_back_to_trash(&trash_dir, &store_dir, &moved_names) {
                let _ = fs::remove_file(&marker);
            }
            return Err(e);
        }
        // The list now holds the mod: only then is the trash entry dropped.
        // If this fails, the `.restoring` marker lets the next launch drop it.
        if let Err(e) = fs::remove_dir_all(&trash_dir) {
            crate::log::line(&format!("could not clear trash {id}: {e}"));
        }
        self.sync_checked(game)
    }

    /// Finish or undo file work left by a stop during add, remove, restore
    /// or update. Runs at launch before anything is placed in `addons/`.
    pub fn recover_store(&mut self) -> io::Result<()> {
        let store = self.data.join(STORE);
        let mut changed = false;
        let entries: Vec<PathBuf> = fs::read_dir(&store)
            .map(|rd| rd.flatten().map(|item| item.path()).collect())
            .unwrap_or_default();

        // Update markers: commit when library.json already holds the new
        // version and the store holds exactly its files; roll back to `.old`
        // (or leave the old folder alone before the swap) otherwise.
        for path in &entries {
            if !path.exists() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(id) = name.strip_suffix(UPDATE_JOURNAL) else {
                continue;
            };
            if !path.is_file() {
                continue;
            }
            let Ok(raw) = fs::read(path) else {
                continue;
            };
            let Ok(marker) = serde_json::from_slice::<UpdateMarker>(&raw) else {
                let _ = fs::remove_file(path);
                continue;
            };
            let dir = store.join(id);
            let old = store.join(format!("{id}.old"));
            let staging = store.join(format!("{id}.new"));
            let current = self.mods.iter().find(|m| m.id == id);
            let metadata_ok = current.is_some_and(|m| {
                matches!(
                    &m.source,
                    Source::GameBanana { mod_id, file_ids, version }
                        if *mod_id == marker.mod_id
                            && *file_ids == marker.file_ids
                            && *version == marker.version
                )
            });
            // The library entry alone is not proof: the same file ids and
            // version may already be in the old entry while the swap is
            // half-done. The saved entry must also match the files the marker
            // says were staged, and `dir` must hold those exact files.
            let committed = metadata_ok
                && !marker.expected.is_empty()
                && current.is_some_and(|m| {
                    m.vpks.len() == marker.expected.len()
                        && m.vpks.iter().zip(&marker.expected).all(|(vpk, ex)| {
                            vpk.stored.file_name().and_then(|n| n.to_str())
                                == Some(ex.name.as_str())
                                && vpk.files == ex.files
                        })
                })
                && marker
                    .expected
                    .iter()
                    .all(|ex| fingerprint(&dir.join(&ex.name)).as_ref() == Some(&ex.stamp));
            if committed {
                let _ = fs::remove_dir_all(&staging);
                let _ = fs::remove_dir_all(&old);
                let _ = fs::remove_file(path);
                continue;
            }
            if old.exists() {
                // The swap started: new files are in `dir` or still staging.
                // Give them back to the caller, then put the old store back.
                give_back(&marker.files, &[&dir, &staging]);
                let _ = fs::remove_dir_all(&dir);
                let _ = fs::remove_dir_all(&staging);
                // Put the previous version back even when the library has no
                // entry for the mod (empty or rebuilt list): keeping the old
                // store folder loses nothing, while deleting it would.
                if let Err(e) = fs::rename(&old, &dir) {
                    crate::log::line(&format!("could not restore old store folder {id}: {e}"));
                    // Keep the marker so the next launch retries instead of
                    // treating `.old` as an unmarked folder.
                    continue;
                }
            } else {
                // Stopped before `dir -> .old`: `dir` is still the old store,
                // only staged files were moved.
                give_back(&marker.files, &[&staging]);
                let _ = fs::remove_dir_all(&staging);
            }
            let _ = fs::remove_file(path);
        }

        // Add journals: keep the added mod when the library already has it,
        // otherwise give staged or stored files back to their source paths.
        for path in &entries {
            if !path.exists() || !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(file_id) = name.strip_suffix(ADD_JOURNAL) else {
                continue;
            };
            let Ok(raw) = fs::read(path) else {
                continue;
            };
            let Ok(journal) = serde_json::from_slice::<AddJournal>(&raw) else {
                let _ = fs::remove_file(path);
                continue;
            };
            let id = if journal.id.is_empty() {
                file_id.to_string()
            } else {
                journal.id.clone()
            };
            let dir = store.join(&id);
            let staging = store.join(format!("{id}.new"));
            if self.mods.iter().any(|m| m.id == id) {
                let _ = fs::remove_dir_all(&staging);
                let _ = fs::remove_file(path);
                continue;
            }
            for item in journal.moved.iter().rev() {
                for base in [&staging, &dir] {
                    let src = base.join(&item.name);
                    if src.exists() {
                        if let Some(parent) = item.from.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        let _ = move_file(&src, &item.from);
                    }
                }
            }
            let _ = fs::remove_dir_all(&staging);
            let _ = fs::remove_dir_all(&dir);
            let _ = fs::remove_file(path);
        }

        // A staging folder with neither journal is an abandoned add/update.
        for path in &entries {
            if !path.exists() || !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(id) = name.strip_suffix(".new") else {
                continue;
            };
            let has_journal = store.join(format!("{id}{ADD_JOURNAL}")).exists()
                || store.join(format!("{id}{UPDATE_JOURNAL}")).exists();
            if !has_journal {
                let _ = fs::remove_dir_all(path);
            }
        }

        // A `.old` folder without a marker comes from an older update that
        // stopped: restore it unless the library clearly points at new files.
        for path in &entries {
            if !path.exists() || !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(id) = name.strip_suffix(".old") else {
                continue;
            };
            if store.join(format!("{id}{UPDATE_JOURNAL}")).exists() {
                continue;
            }
            let dir = store.join(id);
            let expected_there = self.mods.iter().find(|m| m.id == id).is_some_and(|m| {
                !m.vpks.is_empty()
                    && m.vpks
                        .iter()
                        .all(|v| v.stored.file_name().is_some_and(|n| dir.join(n).is_file()))
            });
            if expected_there {
                let _ = fs::remove_dir_all(path);
            } else if self.mods.iter().any(|m| m.id == id) {
                let _ = fs::remove_dir_all(&dir);
                if let Err(e) = fs::rename(path, &dir) {
                    crate::log::line(&format!("could not restore old store folder {id}: {e}"));
                }
            } else if !dir.exists() {
                // The library has no entry for this mod, so the old folder is
                // the only copy: put it back instead of deleting it.
                if let Err(e) = fs::rename(path, &dir) {
                    crate::log::line(&format!("could not keep old store folder {id}: {e}"));
                }
            } else {
                // Current store files exist but nothing verifies they replace
                // this old folder: keep it rather than risk the only old copy.
                crate::log::line(&format!("kept unverified old store folder for {id}"));
            }
        }

        // Trash folders: markers tell an interrupted remove (complete it)
        // from an interrupted restore (roll it back or drop the used entry).
        let trash_root = self.data.join(TRASH);
        let trash_dirs: Vec<PathBuf> = fs::read_dir(&trash_root)
            .map(|rd| rd.flatten().map(|item| item.path()).collect())
            .unwrap_or_default();
        let mut finish_removing: Vec<PathBuf> = Vec::new();
        for dir in trash_dirs {
            if !dir.is_dir() {
                continue;
            }
            let removing = dir.join(TRASH_REMOVING);
            let restoring = dir.join(TRASH_RESTORING);
            let entry_path = dir.join(TRASH_ENTRY);
            let parsed = fs::read(&entry_path)
                .ok()
                .and_then(|raw| serde_json::from_slice::<TrashEntry>(&raw).ok());
            let Some(entry) = parsed else {
                // A marker without readable metadata is ours, but never wipe
                // files a real entry could still need: drop the marker and
                // remove the folder only when nothing but metadata remains.
                if !removing.exists() && !restoring.exists() {
                    continue;
                }
                let _ = fs::remove_file(&removing);
                let _ = fs::remove_file(&restoring);
                let payload = fs::read_dir(&dir).is_ok_and(|items| {
                    items.flatten().any(|item| {
                        let name = item.file_name();
                        let name = name.to_string_lossy();
                        name != TRASH_ENTRY
                            && !name.starts_with(TRASH_REMOVING)
                            && !name.starts_with(TRASH_RESTORING)
                            && !name.ends_with(".tmp")
                    })
                });
                if !payload {
                    let _ = fs::remove_file(&entry_path);
                    let _ = fs::remove_dir(&dir);
                }
                continue;
            };
            let mod_id = entry.mod_entry.id.clone();
            let store_dir = store.join(&mod_id);
            let mod_present = self.mods.iter().any(|m| m.id == mod_id);
            if restoring.exists() {
                if mod_present {
                    // Restore was saved: the trash entry is spent.
                    let _ = fs::remove_dir_all(&dir);
                } else {
                    let mut all_back = true;
                    for vpk in &entry.mod_entry.vpks {
                        let Some(name) = vpk.stored.file_name() else {
                            continue;
                        };
                        let src = store_dir.join(name);
                        if src.exists() {
                            let moved = fs::create_dir_all(&dir)
                                .and_then(|()| move_file(&src, &dir.join(name)));
                            if let Err(e) = moved {
                                all_back = false;
                                crate::log::line(&format!(
                                    "could not move restored file {} back to trash: {e}",
                                    name.to_string_lossy()
                                ));
                            }
                        }
                    }
                    if all_back {
                        match fs::remove_dir(&store_dir) {
                            Ok(()) => {
                                let _ = fs::remove_file(&restoring);
                            }
                            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                                let _ = fs::remove_file(&restoring);
                            }
                            Err(e) => {
                                crate::log::line(&format!(
                                    "could not remove restored store folder: {e}"
                                ));
                            }
                        }
                    }
                }
            } else if mod_present && removing.exists() {
                // Remove stopped before saving: finish moving files to the
                // trash, then drop the mod from the library. The marker stays
                // until the new library.json is on disk.
                if store_dir.exists() {
                    if let Ok(items) = fs::read_dir(&store_dir) {
                        for item in items.flatten() {
                            let name = item.file_name();
                            let dest = dir.join(&name);
                            if !dest.exists() {
                                let _ = move_file(&item.path(), &dest);
                            } else {
                                let _ = fs::remove_file(item.path());
                            }
                        }
                    }
                    let _ = fs::remove_dir_all(&store_dir);
                }
                self.mods.retain(|m| m.id != mod_id);
                for profile in &mut self.profiles {
                    profile.enabled.retain(|enabled| enabled != &mod_id);
                }
                finish_removing.push(removing);
                changed = true;
            } else if !mod_present && removing.exists() {
                // Remove was saved before the marker was cleared.
                let _ = fs::remove_file(&removing);
            }
        }
        if changed {
            self.save()?;
            for marker in finish_removing {
                let _ = fs::remove_file(marker);
            }
        }
        Ok(())
    }

    /// Drop trash entries older than seven days.
    pub fn purge_trash(&self, now: u64) {
        let max_age = TRASH_DAYS * DAY_SECS;
        for (dir, entry) in read_trash(&self.data) {
            if now.saturating_sub(entry.removed_at) > max_age {
                let _ = fs::remove_dir_all(dir);
            }
        }
    }

    /// Take our `pakNN` files out of the game so it starts unmodded. Mods
    /// keep their on/off state; the next `sync` puts them back.
    pub fn unplace(&mut self, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        self.waiting.clear();
        self.remove_placed(&game.addons())?;
        self.save()
    }

    fn remove_placed(&mut self, addons: &Path) -> io::Result<()> {
        let slots = self.slots.clone();
        let meta = self.slot_meta.clone();
        for nn in slots.keys() {
            let dest = addons.join(pak_name(*nn));
            if slot_is_ours(&slots, &meta, addons, *nn) {
                remove_file(&dest)?;
            } else if dest.exists() {
                crate::log::line(&format!("pak{nn:02} is not the file we placed: left alone"));
            }
        }
        self.slots.clear();
        self.slot_meta.clear();
        Ok(())
    }

    /// Files to copy to the game's drive before `sync` can finish.
    pub fn waiting(&self) -> &[(PathBuf, PathBuf)] {
        &self.waiting
    }

    /// Give up on the copies: the next `sync` lists them again.
    pub fn stop_waiting(&mut self) {
        self.waiting.clear();
    }

    /// The mods the game must load.
    fn loaded(&self) -> impl Iterator<Item = &InstalledMod> {
        self.mods.iter().filter(|m| match &self.only {
            Some(only) => only.contains(&m.id),
            None => m.enabled,
        })
    }

    /// The stored VPKs of the mods to load, in load order, after the files
    /// chosen one by one.
    fn wanted(&self) -> Vec<PathBuf> {
        let mut enabled: Vec<&InstalledMod> = self.loaded().collect();
        enabled.sort_by_key(|m| m.order);
        let picks = self.picks_file(&self.picks()).filter(|p| p.is_file());
        picks
            .into_iter()
            .chain(
                enabled
                    .into_iter()
                    .flat_map(|m| m.vpks.iter().map(|v| v.stored.clone())),
            )
            .collect()
    }

    /// The files chosen from a mod that others go before, and the VPK each
    /// one comes from.
    fn picks(&self) -> Vec<(&str, &Path)> {
        if self.choices.is_empty() {
            return Vec::new();
        }
        owners(self.loaded())
            .into_iter()
            .filter_map(|(path, owners)| {
                let id = self.choices.get(path)?;
                let (_, vpk) = owners.iter().skip(1).find(|(m, _)| m.id == *id)?;
                Some((path, *vpk))
            })
            .collect()
    }

    /// Where those files are gathered; the name follows what is in it.
    fn picks_file(&self, picks: &[(&str, &Path)]) -> Option<PathBuf> {
        use std::hash::{Hash, Hasher};
        let mut hash = std::hash::DefaultHasher::new();
        for (path, vpk) in picks {
            let stamp = FileStamp::of(&fs::metadata(vpk).ok()?)?;
            (path, vpk, stamp.len, stamp.modified).hash(&mut hash);
        }
        let name = format!("{:016x}.vpk", hash.finish());
        (!picks.is_empty()).then(|| self.data.join(PICKS).join(name))
    }

    fn build_picks(&self) -> io::Result<Option<PathBuf>> {
        let picks = self.picks();
        let file = self.picks_file(&picks);
        if let Some(file) = &file
            && !file.is_file()
        {
            fs::create_dir_all(self.data.join(PICKS))?;
            vpk::gather(file, &picks)?;
        }
        Ok(file)
    }

    /// Put the enabled VPKs in `addons/`, in load order, touching only what
    /// changed: an unchanged file keeps its slot, its inode and its mtime.
    ///
    /// The planned slots are written to `library.json` before any file is
    /// placed (a stop leaves a map the next `sync` repairs, never a file
    /// nobody knows about). Each file is linked or copied to a `.tmp` name,
    /// then renamed, so a failed copy never leaves a truncated `pakNN`.
    pub fn sync(&mut self, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        self.sync_checked(game)
    }

    /// `sync` for a caller that already refused to run while Deadlock is
    /// open. On Windows each check starts `tasklist`, so one action checks
    /// the game once. Only the slot journal is saved here: a caller that
    /// changed mods, profiles or order saves that itself first.
    pub fn sync_checked(&mut self, game: &GamePaths) -> io::Result<()> {
        let addons = game.addons();
        fs::create_dir_all(&addons)?;
        sweep_tmp(&addons);
        self.waiting.clear();

        let previous_slots = self.slots.clone();
        let previous_meta = self.slot_meta.clone();
        // One unreadable file must not keep every mod out of the game.
        let picks = self.build_picks().unwrap_or_else(|e| {
            crate::log::line(&format!("the chosen files could not be gathered: {e}"));
            None
        });
        let wanted = self.wanted();
        let planned = match self.plan_slots(&wanted, &addons, &previous_slots, &previous_meta) {
            // Reordering after the kept slots would push the new slots past
            // the old maximum (put_first creeping towards 99): renumber
            // compactly instead. Adding or removing a mod at the end or in a
            // free gap stays within these bounds and keeps its old slots.
            Ok(planned) => {
                let previous_max = previous_slots.keys().next_back().copied().unwrap_or(0);
                let limit = previous_max.max(wanted.len().min(MAX_SLOT as usize) as u8);
                if planned.keys().next_back().copied().unwrap_or(0) > limit {
                    self.plan_fresh(&wanted, &addons, &previous_slots, &previous_meta)?
                } else {
                    planned
                }
            }
            Err(e) if e.kind() == io::ErrorKind::StorageFull => {
                self.plan_fresh(&wanted, &addons, &previous_slots, &previous_meta)?
            }
            Err(e) => return Err(e),
        };
        if self.defer_copies {
            let missing: Vec<(PathBuf, PathBuf)> = planned
                .iter()
                .filter(|(nn, from)| {
                    !slot_unchanged(&previous_slots, &previous_meta, &addons, **nn, from)
                })
                .filter_map(|(_, from)| Some((from.clone(), ahead_path(from, &addons)?)))
                .filter(|(_, ready)| !ready.is_file())
                .collect();
            if let Some((from, _)) = missing.first()
                && !can_link(from, &addons)
            {
                // Nothing has moved yet: the old files stay until the copies are there.
                self.waiting = missing;
                return Ok(());
            }
        }
        let planned_meta: BTreeMap<u8, SlotMeta> = planned
            .iter()
            .filter_map(|(nn, stored)| {
                if slot_unchanged(&previous_slots, &previous_meta, &addons, *nn, stored) {
                    return previous_meta.get(nn).cloned().map(|meta| (*nn, meta));
                }
                let mut meta = fingerprint(stored).or_else(|| {
                    if previous_slots.get(nn).is_some_and(|from| from == stored) {
                        previous_meta.get(nn).cloned()
                    } else {
                        None
                    }
                })?;
                // Written before this slot's file is placed: a stop or a
                // failed placement leaves the journal so the next sync knows
                // the slot still needs the new file.
                meta.placed = false;
                meta.dest =
                    destination_stamp_if_ours(&previous_slots, &previous_meta, &addons, *nn);
                Some((*nn, meta))
            })
            .collect();

        // Our files the new plan does not use go first. A stop between here
        // and the journal leaves the old map, so the next sync puts them back
        // rather than leaving a file nobody knows about.
        for nn in previous_slots.keys() {
            if planned.contains_key(nn) {
                continue;
            }
            let dest = addons.join(pak_name(*nn));
            if slot_is_ours(&previous_slots, &previous_meta, &addons, *nn) {
                remove_file(&dest)?;
            } else if dest.exists() {
                crate::log::line(&format!("pak{nn:02} is not the file we placed: left alone"));
            }
        }

        // Journal: every planned slot is known before its file is there.
        if self.slots != planned || self.slot_meta != planned_meta {
            let old_slots = std::mem::replace(&mut self.slots, planned);
            let old_meta = std::mem::replace(&mut self.slot_meta, planned_meta);
            if let Err(e) = self.save() {
                self.slots = old_slots;
                self.slot_meta = old_meta;
                return Err(e);
            }
        }

        for (nn, from) in &self.slots {
            let dest = addons.join(pak_name(*nn));
            if slot_unchanged(&previous_slots, &previous_meta, &addons, *nn, from) {
                continue;
            }
            place(from, &dest)?;
        }

        // Placement finished: record that every slot now holds the new file,
        // so a later sync treats it as ours and can recognise it if modified.
        let mut finished_meta = self.slot_meta.clone();
        for nn in self.slots.keys() {
            let dest = addons.join(pak_name(*nn));
            let stamp = fs::metadata(&dest).ok().and_then(|m| FileStamp::of(&m));
            if let Some(meta) = finished_meta.get_mut(nn) {
                meta.placed = true;
                meta.dest = stamp;
            }
        }
        if finished_meta != self.slot_meta {
            let old_meta = std::mem::replace(&mut self.slot_meta, finished_meta);
            if let Err(e) = self.save() {
                self.slot_meta = old_meta;
                return Err(e);
            }
        }

        // What earlier choices left behind.
        for old in fs::read_dir(self.data.join(PICKS)).into_iter().flatten() {
            if let Ok(old) = old
                && Some(old.path()) != picks
            {
                let _ = fs::remove_file(old.path());
            }
        }

        if game.gameinfo().is_file() {
            crate::gameinfo::apply_checked(game)?;
        }
        Ok(())
    }

    /// Keep the slots that are already in load order, then give the other
    /// VPKs the lowest slots that keep the order. Fails with `StorageFull`
    /// when that needs a full renumbering, which `plan_fresh` does.
    fn plan_slots(
        &self,
        wanted: &[PathBuf],
        addons: &Path,
        previous_slots: &BTreeMap<u8, PathBuf>,
        previous_meta: &BTreeMap<u8, SlotMeta>,
    ) -> io::Result<BTreeMap<u8, PathBuf>> {
        let mut keep: BTreeMap<usize, u8> = BTreeMap::new();
        let mut last = 0u8;
        for (i, stored) in wanted.iter().enumerate() {
            let existing = previous_slots
                .iter()
                .filter(|(nn, from)| {
                    *from == stored
                        && **nn > last
                        && !keep.values().any(|slot| slot == *nn)
                        && (slot_is_ours(previous_slots, previous_meta, addons, **nn)
                            || !addons.join(pak_name(**nn)).exists())
                })
                .map(|(nn, _)| *nn)
                .min();
            if let Some(nn) = existing {
                keep.insert(i, nn);
                last = nn;
            }
        }
        let kept: HashSet<u8> = keep.values().copied().collect();
        // Ours, not kept, and still the file we placed: they will be removed,
        // so their slots are free. A slot holding something else stays off
        // limits, like a foreign pak.
        let freed: HashSet<u8> = previous_slots
            .keys()
            .copied()
            .filter(|nn| {
                !kept.contains(nn) && slot_is_ours(previous_slots, previous_meta, addons, *nn)
            })
            .collect();

        let mut planned = BTreeMap::new();
        let mut last = 0u8;
        for (i, stored) in wanted.iter().enumerate() {
            let slot = match keep.get(&i) {
                Some(nn) if *nn > last => *nn,
                _ => (last + 1..=MAX_SLOT)
                    .find(|nn| {
                        !planned.contains_key(nn)
                            && !kept.contains(nn)
                            && (freed.contains(nn) || !addons.join(pak_name(*nn)).exists())
                    })
                    .ok_or_else(|| io::Error::new(io::ErrorKind::StorageFull, NO_SLOT))?,
            };
            planned.insert(slot, stored.clone());
            last = slot;
        }
        Ok(planned)
    }

    /// Give every enabled VPK the lowest free slot; our own files count as
    /// free, foreign ones are skipped.
    fn plan_fresh(
        &self,
        wanted: &[PathBuf],
        addons: &Path,
        previous_slots: &BTreeMap<u8, PathBuf>,
        previous_meta: &BTreeMap<u8, SlotMeta>,
    ) -> io::Result<BTreeMap<u8, PathBuf>> {
        let mut planned = BTreeMap::new();
        for stored in wanted {
            let slot = (1..=MAX_SLOT)
                .find(|nn| {
                    if planned.contains_key(nn) {
                        return false;
                    }
                    let dest = addons.join(pak_name(*nn));
                    !dest.exists() || slot_is_ours(previous_slots, previous_meta, addons, *nn)
                })
                .ok_or_else(|| io::Error::new(io::ErrorKind::StorageFull, NO_SLOT))?;
            planned.insert(slot, stored.clone());
        }
        Ok(planned)
    }

    /// Files touched by more than one enabled mod. The winner is the mod the
    /// player chose, or the one placed in the lower `pakNN` slot, i.e. the one
    /// with the lower order.
    pub fn conflicts(&self) -> Vec<Conflict> {
        owners(self.mods.iter().filter(|m| m.enabled))
            .into_iter()
            .filter(|(_, owners)| owners.len() > 1)
            .map(|(path, mut owners)| {
                let chosen = self
                    .choices
                    .get(path)
                    .and_then(|id| owners.iter().position(|(m, _)| m.id == *id));
                if let Some(i) = chosen {
                    owners[..=i].rotate_right(1);
                }
                Conflict {
                    path: path.to_string(),
                    winner: owners[0].0.id.clone(),
                    losers: owners[1..].iter().map(|(m, _)| m.id.clone()).collect(),
                    chosen: chosen.is_some(),
                }
            })
            .collect()
    }

    /// Move an orphan `store/<id>/` folder (no library entry) into a fresh
    /// trash folder, keeping its metadata too when the files still scan as a
    /// mod. Returns the trash key used.
    fn preserve_orphan_store(&mut self, id: &str, dir: &Path) -> io::Result<String> {
        let scanned = Self::scan_store(&self.data)
            .ok()
            .and_then(|lib| lib.mods.into_iter().find(|m| m.id == id));
        let (key, trash_dir) = self.fresh_trash_dir(id)?;
        let marker = trash_dir.join(TRASH_REMOVING);
        let cleanup_dir = |trash_dir: &Path| {
            let _ = fs::remove_file(trash_dir.join(TRASH_ENTRY));
            let _ = fs::remove_file(trash_dir.join(TRASH_REMOVING));
            let _ = fs::remove_dir(trash_dir);
        };
        if let Err(e) = write_json(&marker, &()) {
            cleanup_dir(&trash_dir);
            return Err(e);
        }
        let mut moved: Vec<String> = Vec::new();
        let moved_res: io::Result<()> = (|| {
            for item in fs::read_dir(dir)? {
                let item = item?;
                let name = item.file_name();
                let name_str = name.to_string_lossy().into_owned();
                move_file(&item.path(), &trash_dir.join(&name))?;
                moved.push(name_str);
            }
            Ok(())
        })();
        if let Err(e) = moved_res {
            for name in moved.iter().rev() {
                if let Err(back) = move_file(&trash_dir.join(name), &dir.join(name)) {
                    crate::log::line(&format!(
                        "could not move orphan store file {name} back: {back}"
                    ));
                }
            }
            cleanup_dir(&trash_dir);
            return Err(e);
        }
        if let Some(mut mod_entry) = scanned {
            for vpk in &mut mod_entry.vpks {
                if let Some(name) = vpk.stored.file_name() {
                    vpk.stored = trash_dir.join(name);
                }
            }
            let entry = TrashEntry {
                mod_entry,
                profiles: Vec::new(),
                positions: BTreeMap::new(),
                removed_at: now_unix(),
            };
            if let Err(e) = write_trash_entry(&trash_dir, &entry) {
                for name in moved.iter().rev() {
                    if let Err(back) = move_file(&trash_dir.join(name), &dir.join(name)) {
                        crate::log::line(&format!(
                            "could not move orphan store file {name} back: {back}"
                        ));
                    }
                }
                cleanup_dir(&trash_dir);
                return Err(e);
            }
        } else {
            crate::log::line(&format!(
                "orphan store {id} moved to trash/{key} without readable metadata"
            ));
        }
        let _ = fs::remove_file(&marker);
        let _ = fs::remove_dir(dir);
        Ok(key)
    }

    /// Create a new trash folder for `id`: `<id>`, then `<id>-2`, `<id>-3`…
    /// An existing entry is never overwritten or removed.
    fn fresh_trash_dir(&self, id: &str) -> io::Result<(String, PathBuf)> {
        let root = self.data.join(TRASH);
        fs::create_dir_all(&root)?;
        for n in 1u32.. {
            let key = if n == 1 {
                id.to_string()
            } else {
                format!("{id}-{n}")
            };
            let dir = root.join(&key);
            if !dir.exists() {
                fs::create_dir(&dir)?;
                return Ok((key, dir));
            }
        }
        unreachable!("an unused trash name always exists")
    }

    fn get(&self, id: &str) -> io::Result<&InstalledMod> {
        self.mods
            .iter()
            .find(|m| m.id == id)
            .ok_or_else(|| not_found(id))
    }

    fn get_mut(&mut self, id: &str) -> io::Result<&mut InstalledMod> {
        self.mods
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| not_found(id))
    }
}

/// When the file was written, as a GameBanana-style version (unix seconds);
/// 0 when unknown. Stands in for the version of mods we did not download.
pub fn file_date(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64)
}

fn hero_name(hero: &str) -> String {
    crate::classify::canonical_hero(hero)
        .map(str::to_string)
        .unwrap_or_else(|| hero.to_ascii_lowercase())
}

fn pak_name(slot: u8) -> String {
    format!("pak{slot:02}_dir.vpk")
}

fn not_found(id: &str) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, format!("mod {id} not found"))
}

fn profile_not_found(index: usize) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("profile {index} not found"),
    )
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn write_trash_entry(dir: &Path, entry: &TrashEntry) -> io::Result<()> {
    write_json(&dir.join(TRASH_ENTRY), entry)
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(value)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    crate::config::write_replace(path, &json)
}

/// Move files of a staged add or update back to their original paths.
fn rollback_moved(dir: &Path, moved: &[MovedFile]) {
    for item in moved.iter().rev() {
        let src = dir.join(&item.name);
        if !src.exists() {
            continue;
        }
        if let Some(parent) = item.from.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            crate::log::line(&format!(
                "rollback could not create {}: {e}",
                parent.display()
            ));
            continue;
        }
        if let Err(e) = move_file(&src, &item.from) {
            crate::log::line(&format!(
                "rollback could not move {} back: {e}",
                src.display()
            ));
        }
    }
}

/// Move incoming files found in any of `bases` back to their original paths.
fn give_back(files: &[MovedFile], bases: &[&Path]) {
    for item in files.iter().rev() {
        for base in bases {
            let src = base.join(&item.name);
            if !src.exists() {
                continue;
            }
            let moved = (|| -> io::Result<()> {
                if let Some(parent) = item.from.parent() {
                    fs::create_dir_all(parent)?;
                }
                move_file(&src, &item.from)
            })();
            if let Err(e) = moved {
                crate::log::line(&format!("could not give {} back: {e}", item.from.display()));
            }
        }
    }
}

/// Undo an update swap: new files go back to their source, the old stored
/// folder goes back into `store/<id>`, and the marker disappears.
fn rollback_update_swap(
    dir: &Path,
    old: &Path,
    staging: &Path,
    marker: &Path,
    files: &[MovedFile],
) {
    rollback_moved(dir, files);
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(staging);
    if old.exists()
        && let Err(e) = fs::rename(old, dir)
    {
        crate::log::line(&format!("could not restore old store folder: {e}"));
    }
    let _ = fs::remove_file(marker);
}

fn move_back_to_store(trash_dir: &Path, store_dir: &Path, moved: &[String]) {
    if moved.is_empty() {
        return;
    }
    if let Err(e) = fs::create_dir_all(store_dir) {
        crate::log::line(&format!(
            "rollback could not open {}: {e}",
            store_dir.display()
        ));
        return;
    }
    for name in moved.iter().rev() {
        let src = trash_dir.join(name);
        if !src.exists() {
            continue;
        }
        if let Err(e) = move_file(&src, &store_dir.join(name)) {
            crate::log::line(&format!(
                "rollback could not move {} back to store: {e}",
                src.display()
            ));
        }
    }
}

/// Move files named in `moved` from `store_dir` back to `trash_dir`, then
/// remove the now empty store folder. False when something stayed behind, so
/// the caller keeps the `.restoring` marker for the next launch.
fn move_back_to_trash(trash_dir: &Path, store_dir: &Path, moved: &[String]) -> bool {
    let mut all_back = true;
    for name in moved.iter().rev() {
        let src = store_dir.join(name);
        if !src.exists() {
            continue;
        }
        if let Err(e) = move_file(&src, &trash_dir.join(name)) {
            all_back = false;
            crate::log::line(&format!(
                "rollback could not move {} back to trash: {e}",
                src.display()
            ));
        }
    }
    if all_back
        && let Err(e) = fs::remove_dir(store_dir)
        && e.kind() != io::ErrorKind::NotFound
    {
        crate::log::line(&format!(
            "rollback could not remove store folder {}: {e}",
            store_dir.display()
        ));
        all_back = false;
    }
    all_back
}

/// Who has each file, in load order, and in which of its VPKs.
fn owners<'a>(
    mods: impl Iterator<Item = &'a InstalledMod>,
) -> BTreeMap<&'a str, Vec<(&'a InstalledMod, &'a Path)>> {
    let mut mods: Vec<&InstalledMod> = mods.collect();
    mods.sort_by_key(|m| m.order);
    let mut by_path: BTreeMap<&str, Vec<(&InstalledMod, &Path)>> = BTreeMap::new();
    for m in mods {
        for vpk in &m.vpks {
            // Root files (README.txt, credits) are never loaded by the game.
            for file in vpk.files.iter().filter(|f| f.contains('/')) {
                let owners = by_path.entry(file).or_default();
                if !owners.iter().any(|(owner, _)| owner.id == m.id) {
                    owners.push((m, &vpk.stored));
                }
            }
        }
    }
    by_path
}

/// Delete `pakNN_dir.vpk` files in `addons/` whose contents are exactly one
/// of the files stored under `store/`. Foreign and unrelated files stay.
pub fn remove_orphan_paks(store: &Path, addons: &Path) -> io::Result<usize> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, u64)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for item in entries.flatten() {
            let path = item.path();
            let Ok(kind) = item.file_type() else {
                continue;
            };
            if kind.is_dir() {
                walk(&path, out);
            } else if kind.is_file()
                && let Ok(meta) = fs::symlink_metadata(&path)
                && meta.file_type().is_file()
            {
                out.push((path, meta.len()));
            }
        }
    }
    let mut stored: Vec<(PathBuf, u64)> = Vec::new();
    walk(store, &mut stored);
    walk(&store.with_file_name(PICKS), &mut stored);
    let Ok(entries) = fs::read_dir(addons) else {
        return Ok(0);
    };
    let mut removed = 0usize;
    for item in entries.flatten() {
        let path = item.path();
        if !path.is_file() {
            continue;
        }
        let name = item.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !is_pak_name(name) {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let mut ours = false;
        for (candidate, len) in &stored {
            if *len != meta.len() {
                continue;
            }
            match same_contents(&path, candidate) {
                Ok(true) => {
                    ours = true;
                    break;
                }
                Ok(false) => {}
                Err(e) => {
                    crate::log::line(&format!(
                        "could not compare {} with {}: {e}",
                        path.display(),
                        candidate.display()
                    ));
                }
            }
        }
        if ours {
            fs::remove_file(&path)?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn is_pak_name(name: &str) -> bool {
    name.strip_prefix("pak")
        .and_then(|rest| rest.strip_suffix("_dir.vpk"))
        .is_some_and(|digits| digits.len() == 2 && digits.bytes().all(|b| b.is_ascii_digit()))
}

fn same_contents(a: &Path, b: &Path) -> io::Result<bool> {
    use std::io::Read;
    let mut left = fs::File::open(a)?;
    let mut right = fs::File::open(b)?;
    let mut left_buf = [0u8; 64 * 1024];
    let mut right_buf = [0u8; 64 * 1024];
    loop {
        let n = left.read(&mut left_buf)?;
        let m = right.read(&mut right_buf)?;
        if n != m {
            return Ok(false);
        }
        if n == 0 {
            return Ok(true);
        }
        if left_buf[..n] != right_buf[..m] {
            return Ok(false);
        }
    }
}

fn read_trash(data: &Path) -> Vec<(PathBuf, TrashEntry)> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(data.join(TRASH)) else {
        return out;
    };
    for item in entries.flatten() {
        let dir = item.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(raw) = fs::read(dir.join(TRASH_ENTRY)) else {
            continue;
        };
        let Ok(entry) = serde_json::from_slice::<TrashEntry>(&raw) else {
            continue;
        };
        out.push((dir, entry));
    }
    out
}

fn enabled_ids(mods: &[InstalledMod]) -> Vec<String> {
    let mut enabled: Vec<&InstalledMod> = mods.iter().filter(|m| m.enabled).collect();
    enabled.sort_by_key(|m| m.order);
    enabled.into_iter().map(|m| m.id.clone()).collect()
}

fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(_) => {
            fs::copy(from, to)?;
            fs::remove_file(from)
        }
    }
}

fn link_or_copy(from: &Path, to: &Path) -> io::Result<()> {
    match fs::hard_link(from, to) {
        Ok(()) => Ok(()),
        Err(_) => fs::copy(from, to).map(|_| ()),
    }
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Same file, as far as a cheap check can tell: both exist and have one size.
fn same_size(a: &Path, b: &Path) -> bool {
    let (Ok(a), Ok(b)) = (fs::metadata(a), fs::metadata(b)) else {
        return false;
    };
    a.is_file() && b.is_file() && a.len() == b.len()
}

/// Identity of a stored VPK, kept in the journal next to its slot.
fn fingerprint(path: &Path) -> Option<SlotMeta> {
    let meta = fs::metadata(path).ok()?;
    let stamp = FileStamp::of(&meta)?;
    Some(SlotMeta {
        len: stamp.len,
        modified: stamp.modified,
        inode: stamp.inode,
        placed: true,
        dest: None,
    })
}

/// Current stamp of the destination in `nn`, when that file is still ours:
/// the pending journal entry keeps it so a failed placement can recognise
/// (remove or replace) the old file on the next sync.
fn destination_stamp_if_ours(
    previous_slots: &BTreeMap<u8, PathBuf>,
    previous_meta: &BTreeMap<u8, SlotMeta>,
    addons: &Path,
    nn: u8,
) -> Option<FileStamp> {
    let dest = addons.join(pak_name(nn));
    let meta = fs::metadata(&dest).ok()?;
    if !slot_is_ours(previous_slots, previous_meta, addons, nn) {
        return None;
    }
    FileStamp::of(&meta)
}

/// The slot still holds `stored`, as placed: same journal entry and source,
/// same stored file, destination marked placed and still the file recorded
/// there (or same size for legacy entries with no destination stamp).
fn slot_unchanged(
    previous_slots: &BTreeMap<u8, PathBuf>,
    previous_meta: &BTreeMap<u8, SlotMeta>,
    addons: &Path,
    nn: u8,
    stored: &Path,
) -> bool {
    if previous_slots.get(&nn).is_none_or(|from| from != stored) {
        return false;
    }
    let dest = addons.join(pak_name(nn));
    let Ok(dest_meta) = fs::metadata(&dest) else {
        return false;
    };
    if !dest_meta.is_file() {
        return false;
    }
    match previous_meta.get(&nn) {
        Some(meta) => {
            if !meta.placed || !fingerprint(stored).is_some_and(|fp| fp.same_source(meta)) {
                return false;
            }
            match &meta.dest {
                Some(stamp) => stamp.matches(&dest_meta),
                // Legacy entry: only the size was kept.
                None => dest_meta.len() == meta.len,
            }
        }
        None => same_size(&dest, stored),
    }
}

/// The file in `nn` is the one we placed there: its destination stamp still
/// matches, or on Unix it is a hard link to the recorded stored inode (a
/// stored file modified in place, e.g. a damaged mod). Legacy entries with no
/// destination stamp only knew the size.
fn slot_is_ours(
    previous_slots: &BTreeMap<u8, PathBuf>,
    previous_meta: &BTreeMap<u8, SlotMeta>,
    addons: &Path,
    nn: u8,
) -> bool {
    let dest = addons.join(pak_name(nn));
    let Ok(meta) = fs::metadata(&dest) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    match previous_meta.get(&nn) {
        Some(slot) => {
            if let Some(stamp) = &slot.dest {
                if stamp.matches(&meta) {
                    return true;
                }
                #[cfg(unix)]
                if let Some(inode) = slot.inode
                    && std::os::unix::fs::MetadataExt::ino(&meta) == inode
                    && meta.len() == slot.len
                {
                    return true;
                }
                false
            } else {
                slot.placed && meta.len() == slot.len
            }
        }
        None => previous_slots
            .get(&nn)
            .is_some_and(|from| same_size(&dest, from)),
    }
}

/// Where the copy of `from` waits next to the game's paks. The name holds the
/// file's size and date, so the copy of an older version is never used.
fn ahead_path(from: &Path, addons: &Path) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let stamp = FileStamp::of(&fs::metadata(from).ok()?)?;
    let mut hash = std::hash::DefaultHasher::new();
    (from, stamp.len, stamp.modified).hash(&mut hash);
    Some(addons.join(format!("{AHEAD}{:016x}.ready", hash.finish())))
}

/// Whether `addons` takes hard links to `from` (same drive, and a file system
/// that has them): tried for real, no portable call tells.
fn can_link(from: &Path, addons: &Path) -> bool {
    let probe = addons.join(format!("{AHEAD}probe"));
    let _ = fs::remove_file(&probe);
    let linked = fs::hard_link(from, &probe).is_ok();
    let _ = fs::remove_file(&probe);
    linked
}

/// Copy the files `sync` waits for. Slow: never on the UI thread.
pub fn copy_ahead(files: &[(PathBuf, PathBuf)]) -> io::Result<()> {
    for (from, ready) in files {
        // Gone: deleted while the others were copied, `sync` knows.
        if ready.is_file() || !from.is_file() {
            continue;
        }
        let part = ready.with_extension("part");
        if let Err(e) = fs::copy(from, &part).and_then(|_| fs::rename(&part, ready)) {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
    }
    Ok(())
}

/// A name `ahead_path`, `copy_ahead` or `can_link` makes. Anything else in
/// `addons/` belongs to the player, `cursed-hud.vpk` included.
fn is_ahead_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix(AHEAD) else {
        return false;
    };
    let hash = rest
        .strip_suffix(".ready")
        .or_else(|| rest.strip_suffix(".part"));
    rest == "probe"
        || hash.is_some_and(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Remove copies nobody took: a mod switched off meanwhile, a stop.
pub fn sweep_ahead(addons: &Path) {
    let Ok(entries) = fs::read_dir(addons) else {
        return;
    };
    for item in entries.flatten() {
        if item.file_name().to_str().is_some_and(is_ahead_name) {
            let _ = fs::remove_file(item.path());
        }
    }
}

/// Link or copy to `<dest>.tmp`, then rename over `dest`: a failure never
/// leaves a partial `pakNN_dir.vpk`, and the old `dest` stays until the new
/// copy is ready (`fs::rename` replaces the file on Unix and Windows; any
/// failure removes the temp file).
fn place(from: &Path, dest: &Path) -> io::Result<()> {
    if let Some(ready) = dest.parent().and_then(|addons| ahead_path(from, addons))
        && ready.is_file()
    {
        return fs::rename(ready, dest);
    }
    let mut name = dest.as_os_str().to_os_string();
    name.push(".tmp");
    let temp = PathBuf::from(name);
    let _ = fs::remove_file(&temp);
    if let Err(e) = link_or_copy(from, &temp) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&temp, dest) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    Ok(())
}

/// Remove `pakNN_dir.vpk.tmp` left behind by a stop during placement.
fn sweep_tmp(addons: &Path) {
    let Ok(entries) = fs::read_dir(addons) else {
        return;
    };
    for item in entries.flatten() {
        let path = item.path();
        let name = item.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with("pak") && name.ends_with("_dir.vpk.tmp") && path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ctx {
        tmp: tempfile::TempDir,
        game: GamePaths,
        lib: Library,
    }

    fn setup() -> Ctx {
        let tmp = tempfile::tempdir().unwrap();
        let game = GamePaths {
            root: tmp.path().join("Deadlock"),
        };
        fs::create_dir_all(game.addons()).unwrap();
        let lib = Library::load(&tmp.path().join("data")).unwrap();
        Ctx { tmp, game, lib }
    }

    impl Ctx {
        fn vpk(&self, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
            let dir = self
                .tmp
                .path()
                .join("incoming")
                .join(name.replace(".vpk", ""));
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join(name);
            fs::write(&path, vpk::build(files)).unwrap();
            path
        }

        fn placed(&self, slot: u8) -> PathBuf {
            self.game.addons().join(format!("pak{slot:02}_dir.vpk"))
        }
    }

    #[test]
    fn sweep_ahead_spares_the_players_files() {
        let ctx = setup();
        let addons = ctx.game.addons();
        fs::create_dir_all(&addons).unwrap();
        let ready = ahead_path(&ctx.vpk("a.vpk", &[("a.txt", b"x")]), &addons).unwrap();
        let ours = [
            ready.with_extension("part"),
            ready,
            addons.join("cursed-probe"),
        ];
        let theirs =
            ["cursed-hud.vpk", "cursed-hud.ready", "pak40_dir.vpk"].map(|n| addons.join(n));
        for file in ours.iter().chain(&theirs) {
            fs::write(file, b"x").unwrap();
        }
        sweep_ahead(&addons);
        assert!(ours.iter().all(|f| !f.exists()));
        assert!(theirs.iter().all(|f| f.exists()));
    }

    /// The store on another drive than the game: nothing is copied by `sync`,
    /// the old files stay, and the copies made ahead are then taken as they are.
    #[test]
    #[cfg(target_os = "linux")]
    fn another_drive_never_copies_on_the_callers_thread() {
        let mut ctx = setup();
        let Ok(other) = tempfile::tempdir_in("/dev/shm") else {
            return;
        };
        ctx.game = GamePaths {
            root: other.path().join("Deadlock"),
        };
        let addons = ctx.game.addons();
        fs::create_dir_all(&addons).unwrap();
        let probe = ctx.vpk("probe.vpk", &[("a.txt", b"x")]);
        if can_link(&probe, &addons) {
            return; // One drive here: nothing to test.
        }
        ctx.lib.defer_copies = true;
        let ids = three_mods(&mut ctx);
        let game = ctx.game.clone();
        let names = || {
            let mut names: Vec<String> = fs::read_dir(&addons)
                .unwrap()
                .map(|f| f.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };
        for id in &ids {
            ctx.lib.set_enabled(id, true, &game).unwrap();
        }
        assert_eq!(ctx.lib.waiting().len(), 3);
        assert!(names().is_empty(), "{:?}", names());

        // Switched off while the copies run: the rest is placed, no copy stays.
        let files = ctx.lib.waiting().to_vec();
        copy_ahead(&files).unwrap();
        ctx.lib.set_enabled(&ids[1], false, &game).unwrap();
        assert!(ctx.lib.waiting().is_empty());
        assert!(ctx.lib.synced(&game));
        sweep_ahead(&addons);
        assert_eq!(names().len(), 2);
        assert!(names().iter().all(|n| is_pak_name(n)));

        // Back between the two others, it also moves the last one a slot
        // further: both wait, and the files in place are not touched.
        let before = names();
        ctx.lib.set_enabled(&ids[1], true, &game).unwrap();
        assert_eq!(ctx.lib.waiting().len(), 2);
        assert_eq!(names(), before);
        // One deleted meanwhile does not stop the copy of the others.
        let mut files = ctx.lib.waiting().to_vec();
        files.insert(0, (addons.join("gone"), addons.join("cursed-gone.ready")));
        copy_ahead(&files).unwrap();
        assert!(files[1..].iter().all(|(_, ready)| ready.is_file()));
        sweep_ahead(&addons);
        // Without a window, copied at once.
        ctx.lib.defer_copies = false;
        ctx.lib.sync(&game).unwrap();
        assert!(ctx.lib.waiting().is_empty() && ctx.lib.synced(&game));
    }

    #[test]
    fn a_part_of_the_mods_can_be_loaded_without_switching_any_off() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        let game = ctx.game.clone();
        // No hero, so the three skins stay on together.
        for id in &ids {
            ctx.lib.set_enabled(id, true, &game).unwrap();
        }
        ctx.lib.only = Some([ids[1].clone()].into());
        ctx.lib.sync(&game).unwrap();
        assert!(ctx.lib.synced(&game));
        let from: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(from, [&ctx.lib.get(&ids[1]).unwrap().vpks[0].stored]);
        assert_nothing_orphaned(&ctx);

        // The app stops here: the next launch knows nothing of it.
        let mut again = Library::load(&ctx.tmp.path().join("data")).unwrap();
        assert!(again.mods.iter().all(|m| m.enabled));
        assert!(!again.synced(&game));
        again.sync(&game).unwrap();
        assert_eq!(again.placed().len(), 3);
        assert!(again.synced(&game));
    }

    #[test]
    fn enable_places_pak_files() {
        let mut ctx = setup();
        let files: &[(&str, &[u8])] = &[("materials/models/heroes/haze/haze.vmat_c", b"skin")];
        let src = ctx.vpk("a.vpk", files);
        let id = ctx
            .lib
            .add(
                "Haze skin",
                Kind::Skin,
                Some("haze"),
                Source::Local,
                vec![src],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();

        assert!(ctx.placed(1).is_file());
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), vpk::build(files));
    }

    #[test]
    fn disable_removes_only_ours() {
        let mut ctx = setup();
        let src = ctx.vpk("a.vpk", &[("materials/x.vmat_c", b"a")]);
        let id = ctx
            .lib
            .add("A", Kind::Skin, None, Source::Local, vec![src])
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let stored = ctx.lib.mods[0].vpks[0].stored.clone();

        ctx.lib.set_enabled(&id, false, &ctx.game).unwrap();
        assert!(!ctx.placed(1).exists());
        assert!(stored.is_file());
    }

    #[test]
    fn sync_skips_foreign_slots() {
        let mut ctx = setup();
        fs::write(ctx.placed(1), b"foreign").unwrap();

        let src = ctx.vpk("a.vpk", &[("materials/x.vmat_c", b"ours")]);
        let id = ctx
            .lib
            .add("A", Kind::Skin, None, Source::Local, vec![src])
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), b"foreign");
        assert!(ctx.placed(2).is_file());

        ctx.lib.set_enabled(&id, false, &ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), b"foreign");
        assert!(!ctx.placed(2).exists());
    }

    fn three_mods(ctx: &mut Ctx) -> [String; 3] {
        ["a", "b", "c"].map(|name| {
            // Distinct contents of the same length so a wrong file kept in a
            // reused slot is caught.
            let src = ctx.vpk(
                &format!("{name}.vpk"),
                &[("materials/x.vmat_c", name.as_bytes())],
            );
            ctx.lib
                .add(name, Kind::Skin, None, Source::Local, vec![src])
                .unwrap()
        })
    }

    /// Every `pakNN` in `addons/` belongs to the journal, and no `.tmp` is left.
    fn assert_nothing_orphaned(ctx: &Ctx) {
        for item in fs::read_dir(ctx.game.addons()).unwrap() {
            let name = item.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!name.ends_with(".tmp"), "leftover {name}");
            let nn: u8 = name
                .strip_prefix("pak")
                .and_then(|rest| rest.strip_suffix("_dir.vpk"))
                .expect("unknown file in addons")
                .parse()
                .unwrap();
            assert!(
                ctx.lib.placed().contains_key(&nn),
                "pak{nn:02} is not in the journal"
            );
        }
    }

    #[cfg(unix)]
    fn identity(path: &Path) -> (u64, i64, i64) {
        use std::os::unix::fs::MetadataExt;
        let m = fs::metadata(path).unwrap();
        (m.ino(), m.mtime(), m.mtime_nsec())
    }

    #[cfg(unix)]
    #[test]
    fn sync_with_nothing_to_change_touches_no_file() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        let pak = ctx.placed(1);
        let index = ctx.lib.data.join("library.json");
        let before = (identity(&pak), identity(&index));
        ctx.lib.sync(&ctx.game).unwrap();
        assert_eq!((identity(&pak), identity(&index)), before);
    }

    #[test]
    fn a_failed_placement_leaves_no_unknown_pak_and_the_next_sync_repairs() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        let first = fs::read(&ctx.lib.mods[0].vpks[0].stored).unwrap();
        let stored = ctx.lib.mods[2].vpks[0].stored.clone();
        let bytes = fs::read(&stored).unwrap();
        fs::remove_file(&stored).unwrap();

        let err = ctx.lib.set_enabled(&ids[2], true, &ctx.game).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        // No truncated or unknown pakNN: the failed slot is only in the journal.
        assert!(!ctx.placed(3).exists());
        assert_nothing_orphaned(&ctx);
        assert!(ctx.lib.placed().contains_key(&3));
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), first);
        assert!(!ctx.lib.synced(&ctx.game));

        fs::write(&stored, &bytes).unwrap();
        ctx.lib.sync(&ctx.game).unwrap();
        assert!(ctx.placed(3).is_file());
        assert!(ctx.lib.synced(&ctx.game));
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn the_journal_is_written_before_placing_so_a_stop_is_repaired_at_launch() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        let stored = ctx.lib.mods[2].vpks[0].stored.clone();
        let bytes = fs::read(&stored).unwrap();
        fs::remove_file(&stored).unwrap();
        let _ = ctx.lib.set_enabled(&ids[2], true, &ctx.game);

        // A new process reads the journal: the third mod is known to belong
        // to slot 3 even though its file never arrived.
        let mut reloaded = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(reloaded.placed().get(&3), Some(&stored));
        assert!(!ctx.placed(3).exists());
        assert_nothing_orphaned(&ctx);

        fs::write(&stored, &bytes).unwrap();
        reloaded.sync(&ctx.game).unwrap();
        assert!(ctx.placed(3).is_file());
        assert!(reloaded.synced(&ctx.game));
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn switching_one_mod_off_touches_only_what_must_change() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        for id in &ids {
            ctx.lib.set_enabled(id, true, &ctx.game).unwrap();
        }
        #[cfg(unix)]
        let untouched = (identity(&ctx.placed(1)), identity(&ctx.placed(3)));

        ctx.lib.set_enabled(&ids[1], false, &ctx.game).unwrap();
        assert!(!ctx.placed(2).exists());
        #[cfg(unix)]
        assert_eq!(
            (identity(&ctx.placed(1)), identity(&ctx.placed(3))),
            untouched
        );
        let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(
            order,
            vec![
                &ctx.lib.mods[0].vpks[0].stored,
                &ctx.lib.mods[2].vpks[0].stored
            ]
        );

        // Back on: it takes the free slot between the two, and the order holds.
        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(
            order,
            vec![
                &ctx.lib.mods[0].vpks[0].stored,
                &ctx.lib.mods[1].vpks[0].stored,
                &ctx.lib.mods[2].vpks[0].stored
            ]
        );
        #[cfg(unix)]
        assert_eq!(
            (identity(&ctx.placed(1)), identity(&ctx.placed(3))),
            untouched
        );
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn put_first_keeps_slots_compact() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        for id in &ids {
            ctx.lib.set_enabled(id, true, &ctx.game).unwrap();
        }
        assert_eq!(
            ctx.lib.placed().keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        for (round, id) in [&ids[2], &ids[1], &ids[2], &ids[0]].iter().enumerate() {
            ctx.lib.put_first(id, &ctx.game).unwrap();
            assert_eq!(
                ctx.lib.placed().keys().copied().collect::<Vec<_>>(),
                vec![1, 2, 3],
                "round {round}"
            );
            let mut enabled: Vec<&InstalledMod> =
                ctx.lib.mods.iter().filter(|m| m.enabled).collect();
            enabled.sort_by_key(|m| m.order);
            let expected: Vec<&PathBuf> = enabled.iter().map(|m| &m.vpks[0].stored).collect();
            let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
            assert_eq!(order, expected, "round {round}");
            assert_eq!(
                order[0],
                &ctx.lib.mods.iter().find(|m| m.id == **id).unwrap().vpks[0].stored
            );
            assert!(ctx.lib.synced(&ctx.game));
            assert_nothing_orphaned(&ctx);
        }
    }

    #[test]
    fn switching_profile_replaces_a_same_size_slot() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        let fun = ctx.lib.create_profile("Fun").unwrap();
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], false, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[2], true, &ctx.game).unwrap();
        ctx.lib.switch_profile(0, &ctx.game).unwrap();
        assert_eq!(
            fs::read(ctx.placed(2)).unwrap(),
            vpk::build(&[("materials/x.vmat_c", b"b")])
        );

        // b and c have the same size: slot 2 must still hold c, not b.
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        let c = ctx.lib.mods[2].vpks[0].stored.clone();
        assert_eq!(fs::read(ctx.placed(2)).unwrap(), fs::read(&c).unwrap());
        assert_eq!(
            ctx.lib.placed().values().collect::<Vec<_>>(),
            vec![&ctx.lib.mods[0].vpks[0].stored, &c]
        );
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn failed_same_size_profile_switch_is_repaired_on_the_next_sync() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        let fun = ctx.lib.create_profile("Fun").unwrap();
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], false, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[2], true, &ctx.game).unwrap();
        let b = ctx.lib.mods[1].vpks[0].stored.clone();
        let c = ctx.lib.mods[2].vpks[0].stored.clone();
        assert_eq!(fs::read(ctx.placed(2)).unwrap(), fs::read(&c).unwrap());

        // A directory where `place` writes its temp makes the same-size swap
        // to `b` fail after the journal already names it.
        let blocker = ctx.game.addons().join("pak02_dir.vpk.tmp");
        fs::create_dir(&blocker).unwrap();
        assert!(ctx.lib.switch_profile(0, &ctx.game).is_err());
        assert_eq!(fs::read(ctx.placed(2)).unwrap(), fs::read(&c).unwrap());

        fs::remove_dir(&blocker).unwrap();
        ctx.lib.sync(&ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(2)).unwrap(), fs::read(&b).unwrap());
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn updating_in_place_with_one_size_replaces_the_placed_file() {
        let mut ctx = setup();
        let dir = ctx.tmp.path().join("v1");
        fs::create_dir_all(&dir).unwrap();
        let v1 = dir.join("same.vpk");
        fs::write(&v1, vpk::build(&[("sounds/a.vsnd_c", b"1")])).unwrap();
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                Source::GameBanana {
                    mod_id: 9,
                    file_ids: vec![1],
                    version: 1,
                },
                vec![v1],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let old = fs::read(ctx.placed(1)).unwrap();

        let dir2 = ctx.tmp.path().join("v2");
        fs::create_dir_all(&dir2).unwrap();
        let v2 = dir2.join("same.vpk");
        let bytes = vpk::build(&[("sounds/a.vsnd_c", b"2")]);
        assert_eq!(bytes.len(), old.len());
        fs::write(&v2, &bytes).unwrap();
        ctx.lib
            .update(&id, vec![v2], vec![2], 2, &ctx.game)
            .unwrap();
        assert_ne!(fs::read(ctx.placed(1)).unwrap(), old);
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), bytes);
        assert!(ctx.lib.synced(&ctx.game));
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn state_changes_are_saved_even_when_slots_do_not_move() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        // Reorder disabled mods, remove one, then switch to an empty profile.
        ctx.lib.put_first(&ids[2], &ctx.game).unwrap();
        let reloaded = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(
            reloaded.mods.iter().find(|m| m.id == ids[2]).unwrap().order,
            1
        );

        ctx.lib.remove(&ids[1], &ctx.game).unwrap();
        let reloaded = Library::load(&ctx.lib.data).unwrap();
        assert!(reloaded.mods.iter().all(|m| m.id != ids[1]));

        let fun = ctx.lib.create_profile("Fun").unwrap();
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        let reloaded = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(reloaded.active(), fun);
    }

    #[test]
    fn a_foreign_file_in_a_recorded_slot_is_not_deleted() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        fs::write(ctx.placed(1), b"someone else's pak").unwrap();

        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), b"someone else's pak");
        let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(
            order,
            vec![
                &ctx.lib.mods[0].vpks[0].stored,
                &ctx.lib.mods[1].vpks[0].stored
            ]
        );
        assert!(ctx.placed(2).is_file());
        assert!(ctx.placed(3).is_file());
        assert_eq!(
            fs::read(ctx.placed(2)).unwrap(),
            fs::read(&ctx.lib.mods[0].vpks[0].stored).unwrap()
        );
    }

    #[test]
    fn a_same_size_foreign_file_in_a_recorded_slot_stays_and_ours_moves() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        let stored = ctx.lib.mods[0].vpks[0].stored.clone();
        let bytes = fs::read(&stored).unwrap();
        let mut foreign = bytes.clone();
        *foreign.last_mut().unwrap() ^= 0xFF;
        let tmp = ctx.tmp.path().join("foreign.tmp");
        fs::write(&tmp, &foreign).unwrap();
        fs::remove_file(ctx.placed(1)).unwrap();
        fs::rename(&tmp, ctx.placed(1)).unwrap();

        ctx.lib.sync(&ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), foreign);
        let placed: Vec<(u8, PathBuf)> = ctx
            .lib
            .placed()
            .iter()
            .map(|(nn, stored)| (*nn, stored.clone()))
            .collect();
        assert_eq!(placed.len(), 1);
        let (slot, from) = &placed[0];
        assert_ne!(*slot, 1);
        assert_eq!(from, &stored);
        assert_eq!(fs::read(ctx.placed(*slot)).unwrap(), bytes);
        assert_eq!(fs::read(&stored).unwrap(), bytes);

        ctx.lib.set_enabled(&ids[0], false, &ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), foreign);
        assert!(!ctx.placed(*slot).exists());
    }

    #[test]
    fn a_library_without_slot_metadata_still_syncs() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        let index = ctx.lib.data.join(INDEX);
        let mut json: serde_json::Value =
            serde_json::from_slice(&fs::read(&index).unwrap()).unwrap();
        json.as_object_mut().unwrap().remove("slot_meta");
        fs::write(&index, serde_json::to_vec_pretty(&json).unwrap()).unwrap();

        let mut lib = Library::load(&ctx.lib.data).unwrap();
        lib.set_enabled(&ids[0], false, &ctx.game).unwrap();
        assert!(!ctx.placed(1).exists());
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn a_foreign_pak_keeps_its_slot_through_adds_and_removals() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        fs::write(ctx.placed(2), b"foreign").unwrap();
        ctx.lib.set_enabled(&ids[1], true, &ctx.game).unwrap();
        assert!(ctx.placed(1).is_file());
        assert_eq!(fs::read(ctx.placed(2)).unwrap(), b"foreign");
        assert!(ctx.placed(3).is_file());
        assert_eq!(
            ctx.lib.placed().get(&3),
            Some(&ctx.lib.mods[1].vpks[0].stored)
        );

        ctx.lib.set_enabled(&ids[0], false, &ctx.game).unwrap();
        ctx.lib.set_enabled(&ids[1], false, &ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(2)).unwrap(), b"foreign");
        assert!(!ctx.placed(1).exists());
        assert!(!ctx.placed(3).exists());
    }

    #[test]
    fn codename_and_display_name_are_one_hero() {
        let mut ctx = setup();
        let mut ids = Vec::new();
        for hero in ["atlas_detective_v2", "Abrams"] {
            let vpk = ctx.vpk(&format!("{hero}.vpk"), &[("materials/x.vmat_c", b"x")]);
            let id = ctx
                .lib
                .add(hero, Kind::Skin, Some(hero), Source::Local, vec![vpk]);
            let id = id.unwrap();
            ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
            ids.push(id);
        }
        let enabled: Vec<bool> = ctx.lib.mods.iter().map(|m| m.enabled).collect();
        assert_eq!(enabled, [false, true]);
        // A library written before this rule is renamed when loaded.
        ctx.lib.mods[0].hero = Some("atlas".into());
        ctx.lib.save().unwrap();
        let reloaded = Library::load(&ctx.tmp.path().join("data")).unwrap();
        assert!(
            reloaded
                .mods
                .iter()
                .all(|m| m.hero.as_deref() == Some("abrams"))
        );
    }

    #[test]
    fn one_skin_per_hero() {
        let mut ctx = setup();
        let first = ctx
            .lib
            .add(
                "Haze A",
                Kind::Skin,
                Some("haze"),
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("materials/a.vmat_c", b"a")])],
            )
            .unwrap();
        let second = ctx
            .lib
            .add(
                "Haze B",
                Kind::Skin,
                Some("haze"),
                Source::Local,
                vec![ctx.vpk("b.vpk", &[("materials/b.vmat_c", b"b")])],
            )
            .unwrap();
        let audio = ctx
            .lib
            .add(
                "Sound",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("c.vpk", &[("sounds/c.vsnd_c", b"c")])],
            )
            .unwrap();

        ctx.lib.set_enabled(&first, true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&audio, true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&second, true, &ctx.game).unwrap();

        let state = |id: &str| ctx.lib.mods.iter().find(|m| m.id == id).unwrap().enabled;
        assert!(!state(&first));
        assert!(state(&second));
        assert!(state(&audio));
    }

    #[test]
    fn conflicts_reported() {
        let mut ctx = setup();
        let first = ctx
            .lib
            .add(
                "HUD A",
                Kind::Ui,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("panorama/hud/x.vxml_c", b"a")])],
            )
            .unwrap();
        let second = ctx
            .lib
            .add(
                "HUD B",
                Kind::Ui,
                None,
                Source::Local,
                vec![ctx.vpk("b.vpk", &[("panorama/hud/x.vxml_c", b"b")])],
            )
            .unwrap();
        ctx.lib.set_enabled(&first, true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&second, true, &ctx.game).unwrap();

        let conflicts = ctx.lib.conflicts();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].path, "panorama/hud/x.vxml_c");
        assert_eq!(conflicts[0].winner, first);
        assert_eq!(conflicts[0].losers, vec![second.clone()]);

        // The loser goes first: it now wins, and the game loads it before the
        // other mod (only that mod's file had to move).
        ctx.lib.put_first(&second, &ctx.game).unwrap();
        let conflicts = ctx.lib.conflicts();
        assert_eq!(conflicts[0].winner, second);
        assert_eq!(conflicts[0].losers, vec![first.clone()]);
        assert!(ctx.lib.synced(&ctx.game));
        let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(
            order,
            vec![
                &ctx.lib.get(&second).unwrap().vpks[0].stored,
                &ctx.lib.get(&first).unwrap().vpks[0].stored
            ]
        );
    }

    /// What the game reads for `path`: the first pak that has it.
    fn read_in_game(ctx: &Ctx, path: &str) -> Vec<u8> {
        for nn in ctx.lib.placed().keys() {
            let pak = ctx.game.addons().join(pak_name(*nn));
            let (entries, start) = vpk::read_dir(&pak).unwrap();
            if let Some(entry) = entries.iter().find(|e| e.path == path) {
                return vpk::read_file(&pak, start, entry).unwrap();
            }
        }
        panic!("{path} is in no pak");
    }

    #[test]
    fn a_shared_file_comes_from_the_mod_the_player_chose() {
        let mut ctx = setup();
        let (hud, map) = ("panorama/hud/x.vxml_c", "panorama/map/y.vxml_c");
        let ids = ["a", "b"].map(|name| {
            let bytes = name.as_bytes();
            let file = ctx.vpk(&format!("{name}.vpk"), &[(hud, bytes), (map, bytes)]);
            let source = Source::Local;
            let id = ctx.lib.add(name, Kind::Ui, None, source, vec![file]);
            let id = id.unwrap();
            ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
            id
        });
        let [a, b] = &ids;
        assert_eq!(read_in_game(&ctx, hud), b"a");

        // One file of the second mod, the rest stays with the first.
        ctx.lib.choose(&[hud.into()], b, &ctx.game).unwrap();
        assert_eq!(
            (read_in_game(&ctx, hud), read_in_game(&ctx, map)),
            (b"b".to_vec(), b"a".to_vec())
        );
        assert!(ctx.lib.synced(&ctx.game) && ctx.lib.placed().len() == 3);
        let conflicts = ctx.lib.conflicts();
        assert_eq!((&conflicts[0].winner, conflicts[0].chosen), (b, true));
        assert_eq!((&conflicts[1].winner, conflicts[1].chosen), (a, false));

        // Kept across launches; a choice for a mod that is off waits.
        ctx.lib = Library::load(&ctx.lib.data).unwrap();
        ctx.lib.set_enabled(b, false, &ctx.game).unwrap();
        assert_eq!(
            (read_in_game(&ctx, hud), ctx.lib.placed().len()),
            (b"a".to_vec(), 1)
        );
        ctx.lib.set_enabled(b, true, &ctx.game).unwrap();
        assert_eq!(read_in_game(&ctx, hud), b"b");

        // Its gathered file lost, or its mod damaged: the others still load.
        let picks = ctx.lib.data.join(PICKS);
        fs::remove_dir_all(&picks).unwrap();
        ctx.lib.sync(&ctx.game).unwrap();
        assert_eq!(read_in_game(&ctx, hud), b"b");
        assert_eq!(fs::read_dir(&picks).unwrap().count(), 1);

        // "Put first" decides for every file, and needs no extra pak.
        ctx.lib.put_first(a, &ctx.game).unwrap();
        assert_eq!(
            (read_in_game(&ctx, hud), read_in_game(&ctx, map)),
            (b"a".to_vec(), b"a".to_vec())
        );
        assert_eq!(
            (
                ctx.lib.placed().len(),
                fs::read_dir(&picks).unwrap().count()
            ),
            (2, 0)
        );
        assert!(ctx.lib.conflicts().iter().all(|c| c.chosen));

        // Out of the game with the rest, and swept when the list is lost.
        ctx.lib.choose(&[map.into()], b, &ctx.game).unwrap();
        let store = ctx.lib.data.join(STORE);
        assert_eq!(remove_orphan_paks(&store, &ctx.game.addons()).unwrap(), 3);
    }

    #[test]
    fn a_damaged_choice_does_not_hold_the_other_mods_back() {
        let mut ctx = setup();
        let path = "panorama/hud/x.vxml_c";
        let [a, b] = ["a", "b"].map(|name| {
            let file = ctx.vpk(&format!("{name}.vpk"), &[(path, name.as_bytes())]);
            let id = ctx.lib.add(name, Kind::Ui, None, Source::Local, vec![file]);
            let id = id.unwrap();
            ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
            id
        });
        let stored = ctx.lib.get(&b).unwrap().vpks[0].stored.clone();
        fs::write(&stored, b"not a pak").unwrap();
        // The choice is refused and forgotten.
        assert!(ctx.lib.choose(&[path.into()], &b, &ctx.game).is_err());
        assert_eq!(ctx.lib.conflicts()[0].winner, a);
        // Damaged after it was made: the first mod still loads.
        ctx.lib.choices.insert(path.into(), b);
        ctx.lib.sync(&ctx.game).unwrap();
        assert_eq!(read_in_game(&ctx, path), b"a");
    }

    #[test]
    fn unused_mods_are_dated_and_the_trash_can_be_emptied() {
        let mut ctx = setup();
        let [small, big, used] =
            [("small", 10), ("big", 9000), ("used", 50)].map(|(name, size)| {
                let path = format!("sounds/{name}.vsnd_c");
                let file = ctx.vpk(&format!("{name}.vpk"), &[(&path, &vec![7u8; size])]);
                let id = ctx
                    .lib
                    .add(name, Kind::Audio, None, Source::Local, vec![file]);
                id.unwrap()
            });
        // On in another profile than the current one.
        ctx.lib.set_enabled(&used, true, &ctx.game).unwrap();
        ctx.lib.create_profile("Other").unwrap();
        ctx.lib.set_enabled(&used, false, &ctx.game).unwrap();
        let names: Vec<&str> = ctx
            .lib
            .unused()
            .iter()
            .map(|(m, _)| m.id.as_str())
            .collect();
        assert_eq!(names, [&big, &small]);
        assert!(ctx.lib.unused()[0].1 > 9000);
        assert!(ctx.lib.get(&big).unwrap().off_since.is_some());
        assert!(ctx.lib.get(&used).unwrap().off_since.is_none());

        ctx.lib.remove(&big, &ctx.game).unwrap();
        assert!(ctx.lib.trash_size() > 9000);
        ctx.lib.empty_trash().unwrap();
        assert!(ctx.lib.trash().is_empty() && ctx.lib.trash_size() == 0);
        assert_eq!(ctx.lib.unused().len(), 1);
    }

    #[test]
    fn dmm_mods_without_version_get_their_file_date() {
        let mut ctx = setup();
        let id = ctx
            .lib
            .add(
                "Adopted",
                Kind::Skin,
                None,
                Source::GameBanana {
                    mod_id: 1,
                    file_ids: vec![],
                    version: 0,
                },
                vec![ctx.vpk("old.vpk", &[("models/a.vmdl_c", b"a")])],
            )
            .unwrap();
        let lib = Library::load(&ctx.lib.data).unwrap();
        let m = lib.get(&id).unwrap();
        assert!(matches!(m.source, Source::GameBanana { version, .. }
            if version == file_date(&m.vpks[0].stored) && version > 0));
    }

    #[test]
    fn survives_reload() {
        let mut ctx = setup();
        let src = ctx.vpk("a.vpk", &[("materials/x.vmat_c", b"a")]);
        let id = ctx
            .lib
            .add("A", Kind::Skin, None, Source::Local, vec![src])
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let slots = ctx.lib.slots.clone();
        let data = ctx.tmp.path().join("data");

        let reloaded = Library::load(&data).unwrap();
        assert_eq!(reloaded.mods.len(), 1);
        assert_eq!(reloaded.mods[0].id, id);
        assert_eq!(reloaded.slots, slots);
        assert_eq!(reloaded.slots.len(), 1);
    }

    #[test]
    fn corrupt_or_truncated_index_stays_until_quarantined_and_save_never_erases_it() {
        for original in [
            &b"{ this is not json"[..],
            &b"{\"mods\": [{\"id\": \"x\""[..],
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let data = tmp.path();
            let file = data.join("library.json");
            fs::write(&file, original).unwrap();
            assert!(Library::load(data).is_err());
            assert_eq!(fs::read(&file).unwrap(), original);
            let kept = crate::config::quarantine(&file).unwrap().unwrap();
            assert_eq!(fs::read(&kept).unwrap(), original);
            Library::new(data).save().unwrap();
            assert_eq!(fs::read(&kept).unwrap(), original);
            assert!(Library::load(data).unwrap().mods.is_empty());
        }
    }

    #[test]
    fn save_keeps_the_previous_index_as_bak() {
        let mut ctx = setup();
        ctx.lib.save().unwrap();
        assert!(!ctx.lib.data.join("library.json.bak").exists());
        let first = fs::read(ctx.lib.data.join("library.json")).unwrap();
        ctx.lib.profiles[0].name = "Second".into();
        ctx.lib.save().unwrap();
        let bak = fs::read(ctx.lib.data.join("library.json.bak")).unwrap();
        let current = fs::read(ctx.lib.data.join("library.json")).unwrap();
        assert_eq!(bak, first);
        assert_ne!(bak, current);
        assert_eq!(
            Library::load(&ctx.lib.data).unwrap().profiles[0].name,
            "Second"
        );
    }

    #[test]
    fn unplace_empties_addons_and_sync_restores() {
        let mut ctx = setup();
        let src = ctx.vpk("a.vpk", &[("materials/x.vmat_c", b"a")]);
        let id = ctx
            .lib
            .add("A", Kind::Skin, None, Source::Local, vec![src])
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let pak = ctx.game.addons().join(pak_name(1));
        assert!(pak.exists());

        ctx.lib.unplace(&ctx.game).unwrap();
        assert!(!pak.exists());
        assert!(ctx.lib.mods[0].enabled);
        assert!(!ctx.lib.synced(&ctx.game));

        ctx.lib.sync(&ctx.game).unwrap();
        assert!(pak.exists());
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn unplace_leaves_a_foreign_file_in_a_recorded_slot() {
        let mut ctx = setup();
        let ids = three_mods(&mut ctx);
        ctx.lib.set_enabled(&ids[0], true, &ctx.game).unwrap();
        let stored = ctx.lib.mods[0].vpks[0].stored.clone();
        let bytes = fs::read(&stored).unwrap();
        let mut foreign = bytes.clone();
        *foreign.last_mut().unwrap() ^= 0xFF;
        fs::remove_file(ctx.placed(1)).unwrap();
        fs::write(ctx.placed(1), &foreign).unwrap();

        ctx.lib.unplace(&ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), foreign);
        assert!(stored.is_file());

        ctx.lib.sync(&ctx.game).unwrap();
        let slot = *ctx.lib.placed().keys().next().unwrap();
        assert_ne!(slot, 1);
        assert_eq!(fs::read(ctx.placed(slot)).unwrap(), bytes);
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), foreign);
    }

    #[test]
    fn duplicate_gamebanana_mod_rejected() {
        let mut ctx = setup();
        let source = || Source::GameBanana {
            mod_id: 42,
            file_ids: vec![1],
            version: 0,
        };
        let src = ctx.vpk("a.vpk", &[("materials/x.vmat_c", b"a")]);
        ctx.lib
            .add("A", Kind::Skin, None, source(), vec![src])
            .unwrap();
        let again = ctx.vpk("b.vpk", &[("materials/y.vmat_c", b"b")]);
        let err = ctx
            .lib
            .add("B", Kind::Skin, None, source(), vec![again])
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
    }

    #[test]
    fn update_swaps_files_and_keeps_the_old_ones_on_failure() {
        let mut ctx = setup();
        let v1 = ctx.vpk("a.vpk", &[("sounds/v1.vsnd_c", b"1")]);
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add("m", Kind::Audio, None, source, vec![v1])
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();

        let broken = ctx.tmp.path().join("broken.vpk");
        std::fs::write(&broken, b"junk").unwrap();
        assert!(
            ctx.lib
                .update(&id, vec![broken], vec![2], 2, &ctx.game)
                .is_err()
        );
        assert!(ctx.lib.mods[0].vpks[0].stored.exists());

        let v2 = ctx.vpk("b.vpk", &[("sounds/v2.vsnd_c", b"2")]);
        ctx.lib
            .update(&id, vec![v2], vec![2], 2, &ctx.game)
            .unwrap();
        assert!(ctx.lib.mods[0].enabled && ctx.lib.synced(&ctx.game));
        assert_eq!(ctx.lib.mods[0].vpks[0].files, ["sounds/v2.vsnd_c"]);
        let stored = &ctx.lib.mods[0].vpks[0].stored;
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), fs::read(stored).unwrap());
        assert!(!ctx.placed(2).exists());
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn old_library_gets_a_main_profile() {
        let mut ctx = setup();
        let a = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        let b = ctx
            .lib
            .add(
                "B",
                Kind::Ui,
                None,
                Source::Local,
                vec![ctx.vpk("b.vpk", &[("panorama/b.vxml_c", b"b")])],
            )
            .unwrap();
        ctx.lib.set_enabled(&a, true, &ctx.game).unwrap();
        ctx.lib.set_enabled(&b, true, &ctx.game).unwrap();

        let file = ctx.lib.data.join(INDEX);
        let mut json: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        let obj = json.as_object_mut().unwrap();
        obj.remove("profiles");
        obj.remove("active");
        fs::write(&file, serde_json::to_vec_pretty(&json).unwrap()).unwrap();

        let loaded = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(loaded.active(), 0);
        assert_eq!(
            loaded.profiles(),
            &[Profile {
                name: "Principal".to_string(),
                enabled: vec![a, b],
            }]
        );
    }

    #[test]
    fn switch_applies_enabled_and_order() {
        let mut ctx = setup();
        for (name, kind, files) in [
            ("a", Kind::Audio, "sounds/a.vsnd_c"),
            ("b", Kind::Ui, "panorama/b.vxml_c"),
            ("c", Kind::Other, "particles/c.vpcf_c"),
        ] {
            let vpk = ctx.vpk(&format!("{name}.vpk"), &[(files, name.as_bytes())]);
            let id = ctx
                .lib
                .add(name, kind, None, Source::Local, vec![vpk])
                .unwrap();
            if name != "c" {
                ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
            }
        }
        let a = "local-1".to_string();
        let b = "local-2".to_string();
        let c = "local-3".to_string();
        let stored = |ctx: &Ctx, id: &str| {
            ctx.lib.mods.iter().find(|m| m.id == id).unwrap().vpks[0]
                .stored
                .clone()
        };
        let fun = ctx.lib.create_profile("Fun").unwrap();
        assert_eq!(ctx.lib.profiles()[fun].enabled, vec![a.clone(), b.clone()]);
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        ctx.lib.set_enabled(&b, false, &ctx.game).unwrap();
        ctx.lib.set_enabled(&c, true, &ctx.game).unwrap();
        ctx.lib.put_first(&c, &ctx.game).unwrap();
        assert_eq!(ctx.lib.profiles()[fun].enabled, vec![c.clone(), a.clone()]);

        ctx.lib.switch_profile(0, &ctx.game).unwrap();
        let state = |ctx: &Ctx, id: &str| {
            let m = ctx.lib.mods.iter().find(|m| m.id == id).unwrap();
            (m.enabled, m.order)
        };
        assert_eq!(state(&ctx, &a), (true, 1));
        assert_eq!(state(&ctx, &b), (true, 2));
        assert_eq!(state(&ctx, &c), (false, 3));
        let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(order, vec![&stored(&ctx, &a), &stored(&ctx, &b)]);
        assert!(ctx.lib.synced(&ctx.game));

        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        assert_eq!(state(&ctx, &c), (true, 1));
        assert_eq!(state(&ctx, &a), (true, 2));
        assert_eq!(state(&ctx, &b), (false, 3));
        let order: Vec<&PathBuf> = ctx.lib.placed().values().collect();
        assert_eq!(order, vec![&stored(&ctx, &c), &stored(&ctx, &a)]);
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn new_mod_is_off_in_other_profiles() {
        let mut ctx = setup();
        let fun = ctx.lib.create_profile("Fun").unwrap();
        let id = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        assert_eq!(ctx.lib.profiles()[0].enabled, vec![id.clone()]);
        assert!(ctx.lib.profiles()[fun].enabled.is_empty());
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        assert!(!ctx.lib.mods[0].enabled);
    }

    #[test]
    fn removed_mod_leaves_every_profile() {
        let mut ctx = setup();
        let id = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        ctx.lib.create_profile("Fun").unwrap();
        ctx.lib.remove(&id, &ctx.game).unwrap();
        assert!(ctx.lib.profiles().iter().all(|p| p.enabled.is_empty()));
    }

    #[test]
    fn cannot_delete_last_profile() {
        let mut ctx = setup();
        let err = ctx.lib.delete_profile(0, &ctx.game).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(ctx.lib.profiles().len(), 1);
    }

    #[test]
    fn deleting_active_switches_to_first() {
        let mut ctx = setup();
        let a = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        ctx.lib.set_enabled(&a, true, &ctx.game).unwrap();
        let fun = ctx.lib.create_profile("Fun").unwrap();
        ctx.lib.switch_profile(fun, &ctx.game).unwrap();
        ctx.lib.set_enabled(&a, false, &ctx.game).unwrap();
        assert_eq!(ctx.lib.active(), fun);

        ctx.lib.delete_profile(fun, &ctx.game).unwrap();
        assert_eq!(ctx.lib.active(), 0);
        assert_eq!(ctx.lib.profiles().len(), 1);
        assert_eq!(ctx.lib.profiles()[0].name, "Principal");
        assert!(ctx.lib.mods[0].enabled);
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn unique_names() {
        let mut ctx = setup();
        let i = ctx.lib.create_profile("Fun").unwrap();
        assert_eq!(ctx.lib.profiles()[i].name, "Fun");
        let i = ctx.lib.create_profile("Fun").unwrap();
        assert_eq!(ctx.lib.profiles()[i].name, "Fun (2)");
        let i = ctx.lib.create_profile("Fun").unwrap();
        assert_eq!(ctx.lib.profiles()[i].name, "Fun (3)");
    }

    #[test]
    fn remove_moves_to_trash() {
        let mut ctx = setup();
        let id = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        let store = ctx.lib.data.join(STORE).join(&id);
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        assert!(ctx.placed(1).is_file());

        ctx.lib.remove(&id, &ctx.game).unwrap();
        assert!(!store.exists());
        let trash = ctx.lib.trash();
        assert_eq!(trash.len(), 1);
        assert_eq!(trash[0].id, id);
        assert_eq!(trash[0].name, "A");
        assert!(ctx.lib.mods.is_empty());
        assert!(ctx.lib.placed().is_empty());
        assert!(!ctx.placed(1).exists());
        assert_nothing_orphaned(&ctx);
    }

    #[test]
    fn restore_brings_back_state_in_each_profile() {
        let mut ctx = setup();
        let id = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        ctx.lib.rename_profile(0, "A").unwrap();
        let b = ctx.lib.create_profile("B").unwrap();
        let c = ctx.lib.create_profile("C").unwrap();
        ctx.lib.switch_profile(c, &ctx.game).unwrap();
        ctx.lib.set_enabled(&id, false, &ctx.game).unwrap();
        ctx.lib.switch_profile(0, &ctx.game).unwrap();
        assert_eq!(ctx.lib.profiles()[b].enabled, vec![id.clone()]);
        assert!(ctx.lib.profiles()[c].enabled.is_empty());

        ctx.lib.remove(&id, &ctx.game).unwrap();
        assert!(ctx.lib.mods.is_empty());
        ctx.lib.restore(&id, &ctx.game).unwrap();

        assert!(ctx.lib.profiles()[0].enabled.contains(&id));
        assert!(ctx.lib.profiles()[b].enabled.contains(&id));
        assert!(!ctx.lib.profiles()[c].enabled.contains(&id));
        assert!(ctx.lib.mods[0].enabled);
        assert!(ctx.lib.data.join(STORE).join(&id).is_dir());
        assert!(ctx.lib.synced(&ctx.game));
        assert!(!ctx.lib.placed().is_empty());
        assert!(ctx.lib.trash().is_empty());

        ctx.lib.switch_profile(c, &ctx.game).unwrap();
        assert!(!ctx.lib.mods[0].enabled);
        assert!(ctx.lib.placed().is_empty());
    }

    #[test]
    fn remove_returns_the_key_of_the_copy_just_trashed() {
        let mut ctx = setup();
        let add = |ctx: &mut _, bytes: &[u8]| {
            let ctx: &mut Ctx = ctx;
            let file = ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", bytes)]);
            let source = Source::GameBanana {
                mod_id: 1,
                file_ids: vec![1],
                version: 1,
            };
            ctx.lib
                .add("A", Kind::Audio, None, source, vec![file])
                .unwrap()
        };
        let id = add(&mut ctx, b"old");
        ctx.lib.remove(&id, &ctx.game).unwrap();
        add(&mut ctx, b"new");
        ctx.lib.set_name(&id, "  Mine  ").unwrap();
        assert!(ctx.lib.set_name(&id, "   ").is_err());
        let key = ctx.lib.remove(&id, &ctx.game).unwrap();
        ctx.lib.restore(&key, &ctx.game).unwrap();
        assert_eq!(ctx.lib.get(&id).unwrap().name, "Mine");
        assert_eq!(ctx.lib.trash()[0].days_left, TRASH_DAYS);
    }

    #[test]
    fn restore_refuses_when_reinstalled() {
        let mut ctx = setup();
        let source = || Source::GameBanana {
            mod_id: 42,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                source(),
                vec![ctx.vpk("a.vpk", &[("sounds/a.vsnd_c", b"a")])],
            )
            .unwrap();
        ctx.lib.remove(&id, &ctx.game).unwrap();
        let again = ctx
            .lib
            .add(
                "A2",
                Kind::Audio,
                None,
                source(),
                vec![ctx.vpk("b.vpk", &[("sounds/b.vsnd_c", b"b")])],
            )
            .unwrap();
        assert_eq!(again, id);

        let err = ctx.lib.restore(&id, &ctx.game).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(ctx.lib.mods.len(), 1);
        assert_eq!(ctx.lib.mods[0].name, "A2");
        assert_eq!(ctx.lib.trash().len(), 1);
    }

    #[test]
    fn purge_drops_old_entries() {
        let mut ctx = setup();
        let ids: Vec<String> = ["a", "b"]
            .iter()
            .map(|name| {
                ctx.lib
                    .add(
                        name,
                        Kind::Audio,
                        None,
                        Source::Local,
                        vec![ctx.vpk(
                            &format!("{name}.vpk"),
                            &[(&format!("sounds/{name}.vsnd_c"), name.as_bytes())],
                        )],
                    )
                    .unwrap()
            })
            .collect();
        for id in &ids {
            ctx.lib.remove(id, &ctx.game).unwrap();
        }
        let now = now_unix();
        let set_removed_at = |id: &str, at: u64| {
            let file = ctx.lib.data.join(TRASH).join(id).join(TRASH_ENTRY);
            let mut json: serde_json::Value =
                serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
            json["removed_at"] = serde_json::json!(at);
            fs::write(&file, serde_json::to_vec_pretty(&json).unwrap()).unwrap();
        };
        set_removed_at(&ids[0], now - 8 * DAY_SECS);
        set_removed_at(&ids[1], now - 6 * DAY_SECS);

        ctx.lib.purge_trash(now);
        let left = ctx.lib.trash();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, ids[1]);
        assert!(!ctx.lib.data.join(TRASH).join(&ids[0]).exists());
        assert!(ctx.lib.data.join(TRASH).join(&ids[1]).exists());
    }

    fn audio_vpk(ctx: &Ctx, name: &str, body: &[u8]) -> PathBuf {
        ctx.vpk(
            &format!("{name}.vpk"),
            &[(&format!("sounds/{name}.vsnd_c"), body)],
        )
    }

    fn add_audio(ctx: &mut Ctx, name: &str, body: &[u8]) -> String {
        let src = audio_vpk(ctx, name, body);
        ctx.lib
            .add(name, Kind::Audio, None, Source::Local, vec![src])
            .unwrap()
    }

    #[test]
    fn local_ids_skip_trash_and_older_copy_restores_while_newer_is_installed() {
        let mut ctx = setup();
        let a = add_audio(&mut ctx, "a", b"a");
        assert_eq!(a, "local-1");
        ctx.lib.set_enabled(&a, true, &ctx.game).unwrap();
        ctx.lib.remove(&a, &ctx.game).unwrap();

        let b = add_audio(&mut ctx, "b", b"b");
        assert_eq!(b, "local-2", "a trashed local id is never reused");
        assert_eq!(ctx.lib.trash().len(), 1);
        assert_eq!(ctx.lib.trash()[0].id, "local-1");

        // Restoring uses the trash folder key; the installed mod keeps its id.
        ctx.lib.restore("local-1", &ctx.game).unwrap();
        assert!(ctx.lib.mods.iter().any(|m| m.id == "local-1"));
        assert!(ctx.lib.mods.iter().any(|m| m.id == "local-2"));
        assert_eq!(
            fs::read(ctx.lib.data.join("store/local-1/a.vpk")).unwrap(),
            vpk::build(&[("sounds/a.vsnd_c", b"a")])
        );
        assert_eq!(
            fs::read(ctx.lib.data.join("store/local-2/b.vpk")).unwrap(),
            vpk::build(&[("sounds/b.vsnd_c", b"b")])
        );
        assert!(ctx.lib.trash().is_empty());

        // Removing B creates its own entry and never touches A's files.
        ctx.lib.remove(&b, &ctx.game).unwrap();
        assert_eq!(ctx.lib.trash().len(), 1);
        assert_eq!(ctx.lib.trash()[0].id, "local-2");
        assert_eq!(ctx.lib.trash()[0].name, "b");
        assert!(ctx.lib.mods.iter().any(|m| m.id == "local-1"));
    }

    #[test]
    fn removing_the_same_mod_twice_never_overwrites_a_trash_entry() {
        let mut ctx = setup();
        let source = || Source::GameBanana {
            mod_id: 42,
            file_ids: vec![1],
            version: 1,
        };
        let a = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                source(),
                vec![audio_vpk(&ctx, "a", b"a")],
            )
            .unwrap();
        ctx.lib.remove(&a, &ctx.game).unwrap();
        let a2 = ctx
            .lib
            .add(
                "A2",
                Kind::Audio,
                None,
                source(),
                vec![audio_vpk(&ctx, "a2", b"a2")],
            )
            .unwrap();
        assert_eq!(a2, "gb-42");
        ctx.lib.remove(&a2, &ctx.game).unwrap();

        let mut keys: Vec<String> = ctx.lib.trash().into_iter().map(|t| t.id).collect();
        keys.sort();
        assert_eq!(keys, ["gb-42", "gb-42-2"]);
        let trash_root = ctx.lib.data.join(TRASH);
        assert!(trash_root.join("gb-42/a.vpk").is_file());
        assert!(trash_root.join("gb-42-2/a2.vpk").is_file());
        assert_eq!(
            fs::read(trash_root.join("gb-42/a.vpk")).unwrap(),
            vpk::build(&[("sounds/a.vsnd_c", b"a")])
        );
        assert_eq!(
            fs::read(trash_root.join("gb-42-2/a2.vpk")).unwrap(),
            vpk::build(&[("sounds/a2.vsnd_c", b"a2")])
        );

        // Restore the newer entry by its key; the older one stays in trash.
        ctx.lib.restore("gb-42-2", &ctx.game).unwrap();
        assert_eq!(ctx.lib.mods.len(), 1);
        assert_eq!(ctx.lib.mods[0].name, "A2");
        assert_eq!(ctx.lib.trash().len(), 1);
        assert_eq!(ctx.lib.trash()[0].id, "gb-42");
        assert!(trash_root.join("gb-42/a.vpk").is_file());
        assert!(!trash_root.join("gb-42-2").exists());
    }

    #[test]
    fn failed_add_leaves_nothing_half_and_gives_files_back() {
        let mut ctx = setup();
        let good = audio_vpk(&ctx, "good", b"good");
        let bad = ctx.tmp.path().join("bad.vpk");
        fs::write(&bad, b"not a vpk").unwrap();
        let err = ctx
            .lib
            .add(
                "A",
                Kind::Audio,
                None,
                Source::Local,
                vec![good.clone(), bad.clone()],
            )
            .unwrap_err();
        assert_ne!(err.kind(), io::ErrorKind::Other);
        assert!(good.is_file());
        assert!(bad.is_file());
        assert!(ctx.lib.mods.is_empty());
        let store = ctx.lib.data.join(STORE);
        assert!(!store.join("local-1").exists());
        assert!(!store.join("local-1.new").exists());
        assert!(!store.join("local-1.add.json").exists());

        let before = audio_vpk(&ctx, "before", b"before");
        let bytes = fs::read(&before).unwrap();
        let err = with_fault("add.before_save", || {
            ctx.lib
                .add("B", Kind::Audio, None, Source::Local, vec![before.clone()])
        })
        .unwrap_err();
        assert!(err.to_string().contains("injected"));
        assert_eq!(fs::read(&before).unwrap(), bytes);
        assert!(ctx.lib.mods.is_empty());
        assert!(!store.join("local-1").exists());
        assert!(!store.join("local-1.new").exists());
        assert!(!store.join("local-1.add.json").exists());
        assert_eq!(Library::load(&ctx.lib.data).unwrap().mods.len(), 0);
    }

    #[test]
    fn failed_remove_keeps_the_mod_installed_and_placed() {
        let mut ctx = setup();
        let id = add_audio(&mut ctx, "a", b"a");
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let stored = ctx.lib.mods[0].vpks[0].stored.clone();
        let placed = fs::read(ctx.placed(1)).unwrap();
        for point in ["remove.after_entry", "remove.before_save"] {
            let err = with_fault(point, || ctx.lib.remove(&id, &ctx.game)).unwrap_err();
            assert!(err.to_string().contains("injected"), "{point}");
            assert_eq!(ctx.lib.mods.len(), 1, "{point}");
            assert_eq!(fs::read(&stored).unwrap(), placed, "{point}");
            assert_eq!(fs::read(ctx.placed(1)).unwrap(), placed, "{point}");
            assert!(ctx.lib.trash().is_empty(), "{point}");
            assert!(!ctx.lib.data.join(TRASH).join(&id).exists(), "{point}");
            let reloaded = Library::load(&ctx.lib.data).unwrap();
            assert_eq!(reloaded.mods.len(), 1, "{point}");
            assert!(reloaded.synced(&ctx.game), "{point}");
        }
    }

    #[test]
    fn failed_restore_leaves_the_mod_in_trash_and_files_intact() {
        let mut ctx = setup();
        let id = add_audio(&mut ctx, "a", b"a");
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        ctx.lib.remove(&id, &ctx.game).unwrap();
        let trash_dir = ctx.lib.data.join(TRASH).join(&id);
        let store_dir = ctx.lib.data.join(STORE).join(&id);
        for point in ["restore.mid_move", "restore.before_save"] {
            let err = with_fault(point, || ctx.lib.restore(&id, &ctx.game)).unwrap_err();
            assert!(err.to_string().contains("injected"), "{point}");
            assert!(ctx.lib.mods.is_empty(), "{point}");
            assert!(!store_dir.exists(), "{point}");
            assert!(!trash_dir.join(TRASH_RESTORING).exists(), "{point}");
            assert!(trash_dir.join("a.vpk").is_file(), "{point}");
            assert_eq!(ctx.lib.trash().len(), 1, "{point}");
            let reloaded = Library::load(&ctx.lib.data).unwrap();
            assert!(reloaded.mods.is_empty(), "{point}");
            assert_eq!(reloaded.trash().len(), 1, "{point}");
        }
        ctx.lib.restore(&id, &ctx.game).unwrap();
        assert_eq!(ctx.lib.mods.len(), 1);
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn failed_update_keeps_the_old_version_and_gives_incoming_back() {
        let mut ctx = setup();
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                source,
                vec![audio_vpk(&ctx, "v1", b"1")],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let old_bytes = vpk::build(&[("sounds/v1.vsnd_c", b"1")]);
        for point in ["update.mid_swap", "update.before_save"] {
            let v2 = ctx.vpk(&format!("v2-{point}.vpk"), &[("sounds/v2.vsnd_c", b"2")]);
            let v2_bytes = fs::read(&v2).unwrap();
            let err = with_fault(point, || {
                ctx.lib.update(&id, vec![v2.clone()], vec![2], 2, &ctx.game)
            })
            .unwrap_err();
            assert!(err.to_string().contains("injected"), "{point}");
            assert_eq!(ctx.lib.mods[0].vpks[0].files, ["sounds/v1.vsnd_c"]);
            assert_eq!(fs::read(&v2).unwrap(), v2_bytes, "{point}");
            let stored = &ctx.lib.mods[0].vpks[0].stored;
            assert_eq!(fs::read(stored).unwrap(), old_bytes, "{point}");
            assert_eq!(fs::read(ctx.placed(1)).unwrap(), old_bytes, "{point}");
            let store = ctx.lib.data.join(STORE);
            assert!(!store.join("gb-7.old").exists(), "{point}");
            assert!(!store.join("gb-7.new").exists(), "{point}");
            assert!(!store.join("gb-7.update.json").exists(), "{point}");
            let reloaded = Library::load(&ctx.lib.data).unwrap();
            assert_eq!(reloaded.mods[0].vpks[0].files, ["sounds/v1.vsnd_c"]);
        }
    }

    fn write_update_marker(store: &Path, id: &str, marker: &UpdateMarker) {
        write_json(&store.join(format!("{id}{UPDATE_JOURNAL}")), marker).unwrap();
    }

    fn expected_vpk(path: &Path, name: &str) -> ExpectedVpk {
        ExpectedVpk {
            name: name.to_string(),
            files: vpk::list_paths(path).unwrap(),
            stamp: fingerprint(path).unwrap(),
        }
    }

    #[test]
    fn interrupted_update_before_swap_gives_staged_files_back_even_with_same_metadata() {
        let mut ctx = setup();
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                source.clone(),
                vec![audio_vpk(&ctx, "v1", b"1")],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let store = ctx.lib.data.join(STORE);
        let dir = store.join(&id);
        let staging = store.join(format!("{id}.new"));
        fs::create_dir_all(&staging).unwrap();
        let incoming = audio_vpk(&ctx, "v1-new", b"2");
        let bytes = fs::read(&incoming).unwrap();
        fs::rename(&incoming, staging.join("v1-new.vpk")).unwrap();
        let expected = expected_vpk(&staging.join("v1-new.vpk"), "v1-new.vpk");
        // Same mod id, file ids and version as the library already holds:
        // only the staged stock stamp tells this is not committed yet.
        let marker = UpdateMarker {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
            files: vec![MovedFile {
                from: incoming.clone(),
                name: "v1-new.vpk".into(),
            }],
            expected: vec![expected],
        };
        write_update_marker(&store, &id, &marker);

        ctx.lib.recover_store().unwrap();
        assert_eq!(fs::read(&incoming).unwrap(), bytes);
        assert!(!staging.exists());
        assert!(!store.join(format!("{id}{UPDATE_JOURNAL}")).exists());
        assert!(!store.join(format!("{id}.old")).exists());
        assert_eq!(
            fs::read(dir.join("v1.vpk")).unwrap(),
            vpk::build(&[("sounds/v1.vsnd_c", b"1")])
        );
        assert_eq!(ctx.lib.mods[0].vpks[0].files, ["sounds/v1.vsnd_c"]);
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn interrupted_update_after_swap_before_save_restores_the_old_store() {
        let mut ctx = setup();
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                source,
                vec![audio_vpk(&ctx, "v1", b"1")],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let store = ctx.lib.data.join(STORE);
        let dir = store.join(&id);
        let old = store.join(format!("{id}.old"));
        let staging = store.join(format!("{id}.new"));
        fs::create_dir_all(&staging).unwrap();
        let incoming = ctx.vpk("v2-incoming.vpk", &[("sounds/v2.vsnd_c", b"2")]);
        let bytes = fs::read(&incoming).unwrap();
        fs::rename(&incoming, staging.join("v2-incoming.vpk")).unwrap();
        let expected = expected_vpk(&staging.join("v2-incoming.vpk"), "v2-incoming.vpk");
        let marker = UpdateMarker {
            mod_id: 7,
            file_ids: vec![2],
            version: 2,
            files: vec![MovedFile {
                from: incoming.clone(),
                name: "v2-incoming.vpk".into(),
            }],
            expected: vec![expected],
        };
        write_update_marker(&store, &id, &marker);
        // Crash after the two renames, before library.json was saved.
        fs::rename(&dir, &old).unwrap();
        fs::rename(&staging, &dir).unwrap();

        ctx.lib.recover_store().unwrap();
        assert_eq!(fs::read(&incoming).unwrap(), bytes);
        assert!(!old.exists());
        assert!(!staging.exists());
        assert!(!store.join(format!("{id}{UPDATE_JOURNAL}")).exists());
        assert_eq!(
            fs::read(dir.join("v1.vpk")).unwrap(),
            vpk::build(&[("sounds/v1.vsnd_c", b"1")])
        );
        assert_eq!(ctx.lib.mods[0].vpks[0].files, ["sounds/v1.vsnd_c"]);
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn interrupted_update_after_save_keeps_the_new_store_and_drops_old() {
        let mut ctx = setup();
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                source,
                vec![audio_vpk(&ctx, "v1", b"1")],
            )
            .unwrap();
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        let store = ctx.lib.data.join(STORE);
        let dir = store.join(&id);
        let old = store.join(format!("{id}.old"));
        let staging = store.join(format!("{id}.new"));
        fs::create_dir_all(&staging).unwrap();
        let incoming = ctx.vpk("v2.vpk", &[("sounds/v2.vsnd_c", b"2")]);
        let new_bytes = fs::read(&incoming).unwrap();
        fs::rename(&incoming, staging.join("v2.vpk")).unwrap();
        let expected = expected_vpk(&staging.join("v2.vpk"), "v2.vpk");
        let marker = UpdateMarker {
            mod_id: 7,
            file_ids: vec![2],
            version: 2,
            files: vec![MovedFile {
                from: incoming,
                name: "v2.vpk".into(),
            }],
            expected: vec![expected],
        };
        write_update_marker(&store, &id, &marker);
        fs::rename(&dir, &old).unwrap();
        fs::rename(&staging, &dir).unwrap();
        // Crash after library.json was saved, before `.old` and the marker
        // were removed (addons/ still holds the previous sync).
        ctx.lib.mods[0].vpks = vec![InstalledVpk {
            stored: dir.join("v2.vpk"),
            files: vec!["sounds/v2.vsnd_c".into()],
        }];
        ctx.lib.mods[0].source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![2],
            version: 2,
        };
        ctx.lib.save().unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(!old.exists());
        assert!(!staging.exists());
        assert!(!store.join(format!("{id}{UPDATE_JOURNAL}")).exists());
        assert_eq!(fs::read(dir.join("v2.vpk")).unwrap(), new_bytes);
        assert!(!dir.join("v1.vpk").exists());
        let reloaded = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(reloaded.mods[0].vpks[0].files, ["sounds/v2.vsnd_c"]);
        assert!(reloaded.mods[0].vpks[0].stored.ends_with("v2.vpk"));
        // The next launch sync replaces the old placed pak.
        ctx.lib.sync(&ctx.game).unwrap();
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), new_bytes);
    }

    #[test]
    fn trash_markers_without_entry_are_cleaned_safely() {
        let mut ctx = setup();
        let trash = ctx.lib.data.join(TRASH);
        let only_marker = trash.join("local-1");
        fs::create_dir_all(&only_marker).unwrap();
        fs::write(only_marker.join(TRASH_RESTORING), b"{}").unwrap();
        let with_payload = trash.join("local-2");
        fs::create_dir_all(&with_payload).unwrap();
        fs::write(with_payload.join(TRASH_RESTORING), b"{}").unwrap();
        fs::write(with_payload.join("keep.vpk"), b"data").unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(!only_marker.exists());
        assert!(!with_payload.join(TRASH_RESTORING).exists());
        assert!(with_payload.join("keep.vpk").is_file());
    }

    #[test]
    fn rebuild_from_store_lists_valid_mods_disabled_and_ignores_leftovers() {
        let mut ctx = setup();
        let a = add_audio(&mut ctx, "a", b"a");
        assert_eq!(a, "local-1");
        let g = ctx
            .lib
            .add(
                "G",
                Kind::Ui,
                None,
                Source::GameBanana {
                    mod_id: 42,
                    file_ids: vec![7],
                    version: 99,
                },
                vec![ctx.vpk("g.vpk", &[("panorama/hud/g.vxml_c", b"g")])],
            )
            .unwrap();
        assert_eq!(g, "gb-42");
        ctx.lib.set_enabled(&a, true, &ctx.game).unwrap();
        let store = ctx.lib.data.join(STORE);
        fs::create_dir_all(store.join("junk")).unwrap();
        fs::write(store.join("junk/readme.txt"), b"not a vpk").unwrap();
        fs::create_dir_all(store.join("gb-42.old")).unwrap();
        fs::copy(store.join("gb-42/g.vpk"), store.join("gb-42.old/g.vpk")).unwrap();
        fs::create_dir_all(store.join("local-1.new")).unwrap();
        fs::copy(store.join("local-1/a.vpk"), store.join("local-1.new/a.vpk")).unwrap();

        let rebuilt = Library::rebuild_from_store(&ctx.lib.data).unwrap();
        let mut ids: Vec<&str> = rebuilt.mods.iter().map(|m| m.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["gb-42", "local-1"]);
        for m in &rebuilt.mods {
            assert!(!m.enabled);
            assert!(!m.vpks.is_empty());
        }
        let gb = rebuilt.mods.iter().find(|m| m.id == "gb-42").unwrap();
        assert!(matches!(
            &gb.source,
            Source::GameBanana {
                mod_id: 42,
                file_ids,
                version
            } if file_ids.is_empty() && *version > 0
        ));
        let local = rebuilt.mods.iter().find(|m| m.id == "local-1").unwrap();
        assert_eq!(local.source, Source::Local);
        assert_eq!(local.kind, Kind::Audio);
        let saved = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(saved.mods.len(), 2);
        assert!(saved.mods.iter().all(|m| !m.enabled));
    }

    #[test]
    fn rebuild_from_store_recovers_an_interrupted_update_before_listing() {
        let mut ctx = setup();
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                source,
                vec![audio_vpk(&ctx, "v1", b"1")],
            )
            .unwrap();
        let store = ctx.lib.data.join(STORE);
        let dir = store.join(&id);
        let old = store.join(format!("{id}.old"));
        let staging = store.join(format!("{id}.new"));
        fs::create_dir_all(&staging).unwrap();
        let incoming = ctx.vpk("v2.vpk", &[("sounds/v2.vsnd_c", b"2")]);
        fs::rename(&incoming, staging.join("v2.vpk")).unwrap();
        let expected = expected_vpk(&staging.join("v2.vpk"), "v2.vpk");
        write_update_marker(
            &store,
            &id,
            &UpdateMarker {
                mod_id: 7,
                file_ids: vec![2],
                version: 2,
                files: vec![MovedFile {
                    from: incoming.clone(),
                    name: "v2.vpk".into(),
                }],
                expected: vec![expected],
            },
        );
        fs::rename(&dir, &old).unwrap();
        fs::rename(&staging, &dir).unwrap();

        let rebuilt = Library::rebuild_from_store(&ctx.lib.data).unwrap();
        assert_eq!(rebuilt.mods.len(), 1);
        assert_eq!(rebuilt.mods[0].id, id);
        assert_eq!(rebuilt.mods[0].vpks[0].files, ["sounds/v1.vsnd_c"]);
        assert!(rebuilt.mods[0].vpks[0].stored.ends_with("v1.vpk"));
        assert!(incoming.is_file());
        assert!(ctx.lib.data.join("store/gb-7/v1.vpk").is_file());
        assert!(!old.exists() && !staging.exists());
        assert!(!store.join("gb-7.update.json").exists());
        let saved = Library::load(&ctx.lib.data).unwrap();
        assert_eq!(saved.mods.len(), 1);
        assert_eq!(saved.mods[0].vpks[0].files, ["sounds/v1.vsnd_c"]);
    }

    #[test]
    fn orphan_pak_cleanup_removes_only_files_matching_the_store() {
        let mut ctx = setup();
        let a = add_audio(&mut ctx, "a", b"a");
        ctx.lib.set_enabled(&a, true, &ctx.game).unwrap();
        let stored = ctx.lib.mods[0].vpks[0].stored.clone();
        let bytes = fs::read(&stored).unwrap();
        let addons = ctx.game.addons();
        // An old copy of our mod in another slot.
        fs::write(addons.join("pak05_dir.vpk"), &bytes).unwrap();
        // Same size, different bytes: not ours.
        let mut foreign_same_size = bytes.clone();
        *foreign_same_size.last_mut().unwrap() ^= 0xFF;
        fs::write(addons.join("pak02_dir.vpk"), &foreign_same_size).unwrap();
        // A normal foreign pak and an unrelated file.
        fs::write(
            addons.join("pak03_dir.vpk"),
            vpk::build(&[("sounds/foreign.vsnd_c", b"foreign")]),
        )
        .unwrap();
        fs::write(addons.join("notes.txt"), b"keep").unwrap();

        let removed = remove_orphan_paks(&ctx.lib.data.join(STORE), &addons).unwrap();
        assert_eq!(removed, 2);
        assert!(!addons.join("pak01_dir.vpk").exists());
        assert!(!addons.join("pak05_dir.vpk").exists());
        assert_eq!(
            fs::read(addons.join("pak02_dir.vpk")).unwrap(),
            foreign_same_size
        );
        assert!(addons.join("pak03_dir.vpk").is_file());
        assert!(addons.join("notes.txt").is_file());
        assert!(stored.is_file());
    }

    #[cfg(unix)]
    #[test]
    fn orphan_pak_cleanup_skips_store_symlinks_and_unreadable_candidates() {
        use std::os::unix::fs::PermissionsExt;
        let ctx = setup();
        let store = ctx.lib.data.join(STORE);
        fs::create_dir_all(&store).unwrap();
        let bytes = vpk::build(&[("sounds/foreign.vsnd_c", b"x")]);
        let outside = ctx.tmp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("f.vpk"), &bytes).unwrap();
        std::os::unix::fs::symlink(&outside, store.join("linked")).unwrap();
        let addons = ctx.game.addons();
        fs::write(addons.join("pak01_dir.vpk"), &bytes).unwrap();
        assert_eq!(remove_orphan_paks(&store, &addons).unwrap(), 0);
        assert!(addons.join("pak01_dir.vpk").is_file());

        // An unreadable stored file is skipped; another match still cleans.
        if unsafe { libc::geteuid() } != 0 {
            let unreadable = store.join("zz-unreadable.vpk");
            fs::write(&unreadable, &bytes).unwrap();
            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();
            let readable = store.join("aa-readable.vpk");
            fs::write(&readable, &bytes).unwrap();
            assert_eq!(remove_orphan_paks(&store, &addons).unwrap(), 1);
            assert!(!addons.join("pak01_dir.vpk").exists());
            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o644)).unwrap();
        }
    }

    #[test]
    fn interrupted_update_without_a_library_entry_keeps_the_old_store() {
        let mut ctx = setup();
        let source = Source::GameBanana {
            mod_id: 7,
            file_ids: vec![1],
            version: 1,
        };
        let id = ctx
            .lib
            .add(
                "m",
                Kind::Audio,
                None,
                source,
                vec![audio_vpk(&ctx, "v1", b"1")],
            )
            .unwrap();
        let v1_bytes = vpk::build(&[("sounds/v1.vsnd_c", b"1")]);
        let store = ctx.lib.data.join(STORE);
        let dir = store.join(&id);
        let old = store.join(format!("{id}.old"));
        let staging = store.join(format!("{id}.new"));
        fs::create_dir_all(&staging).unwrap();
        let incoming = ctx.vpk("v2.vpk", &[("sounds/v2.vsnd_c", b"2")]);
        fs::rename(&incoming, staging.join("v2.vpk")).unwrap();
        let expected = expected_vpk(&staging.join("v2.vpk"), "v2.vpk");
        write_update_marker(
            &store,
            &id,
            &UpdateMarker {
                mod_id: 7,
                file_ids: vec![2],
                version: 2,
                files: vec![MovedFile {
                    from: incoming.clone(),
                    name: "v2.vpk".into(),
                }],
                expected: vec![expected],
            },
        );
        fs::rename(&dir, &old).unwrap();
        fs::rename(&staging, &dir).unwrap();

        // The list is gone (Start empty): the old version still stays.
        let mut empty = Library::new(&ctx.lib.data);
        empty.recover_store().unwrap();
        assert!(!old.exists());
        assert!(!staging.exists());
        assert_eq!(fs::read(dir.join("v1.vpk")).unwrap(), v1_bytes);
        assert!(!dir.join("v2.vpk").exists());
        assert!(incoming.is_file());
        assert!(empty.mods.is_empty());
    }

    #[test]
    fn local_trash_entries_do_not_collide_or_overwrite_each_other() {
        let mut ctx = setup();
        let a = add_audio(&mut ctx, "a", b"a");
        assert_eq!(a, "local-1");
        ctx.lib.remove(&a, &ctx.game).unwrap();
        let b = add_audio(&mut ctx, "b", b"b");
        assert_eq!(b, "local-2");
        ctx.lib.remove(&b, &ctx.game).unwrap();

        let mut keys: Vec<String> = ctx.lib.trash().into_iter().map(|t| t.id).collect();
        keys.sort();
        assert_eq!(keys, ["local-1", "local-2"]);
        let trash = ctx.lib.data.join(TRASH);
        assert_eq!(
            fs::read(trash.join("local-1/a.vpk")).unwrap(),
            vpk::build(&[("sounds/a.vsnd_c", b"a")])
        );
        assert_eq!(
            fs::read(trash.join("local-2/b.vpk")).unwrap(),
            vpk::build(&[("sounds/b.vsnd_c", b"b")])
        );
        // Restoring one leaves the other entry in the trash.
        ctx.lib.restore("local-1", &ctx.game).unwrap();
        assert!(ctx.lib.mods.iter().any(|m| m.id == "local-1"));
        assert_eq!(ctx.lib.trash().len(), 1);
        assert_eq!(ctx.lib.trash()[0].id, "local-2");
    }

    #[test]
    fn interrupted_add_is_recovered_from_its_journal() {
        let mut ctx = setup();
        let store = ctx.lib.data.join(STORE);
        fs::create_dir_all(&store).unwrap();

        // Stopped while moving into `<id>.new`.
        let first = audio_vpk(&ctx, "a", b"a");
        let first_bytes = fs::read(&first).unwrap();
        let staging = store.join("local-1.new");
        fs::create_dir_all(&staging).unwrap();
        fs::rename(&first, staging.join("a.vpk")).unwrap();
        write_json(
            &store.join("local-1.add.json"),
            &AddJournal {
                id: "local-1".into(),
                moved: vec![MovedFile {
                    from: first.clone(),
                    name: "a.vpk".into(),
                }],
            },
        )
        .unwrap();

        ctx.lib.recover_store().unwrap();
        assert_eq!(fs::read(&first).unwrap(), first_bytes);
        assert!(!staging.exists());
        assert!(!store.join("local-1").exists());
        assert!(!store.join("local-1.add.json").exists());
        assert!(ctx.lib.mods.is_empty());

        // Stopped after `<id>.new` was renamed to `<id>`, before the save.
        let second = audio_vpk(&ctx, "b", b"b");
        let second_bytes = fs::read(&second).unwrap();
        let dir = store.join("local-1");
        fs::create_dir_all(&dir).unwrap();
        fs::rename(&second, dir.join("b.vpk")).unwrap();
        write_json(
            &store.join("local-1.add.json"),
            &AddJournal {
                id: "local-1".into(),
                moved: vec![MovedFile {
                    from: second.clone(),
                    name: "b.vpk".into(),
                }],
            },
        )
        .unwrap();

        ctx.lib.recover_store().unwrap();
        assert_eq!(fs::read(&second).unwrap(), second_bytes);
        assert!(!dir.exists());
        assert!(!store.join("local-1.add.json").exists());
        assert!(ctx.lib.mods.is_empty());
        assert!(Library::load(&ctx.lib.data).unwrap().mods.is_empty());
    }

    #[test]
    fn interrupted_remove_is_finished_at_launch() {
        let mut ctx = setup();
        let moved_already = add_audio(&mut ctx, "a", b"a");
        let still_stored = add_audio(&mut ctx, "b", b"b");
        ctx.lib
            .set_enabled(&moved_already, true, &ctx.game)
            .unwrap();
        ctx.lib.set_enabled(&still_stored, true, &ctx.game).unwrap();
        let trash_root = ctx.lib.data.join(TRASH);

        // One mod's file already moved to the trash, before the save.
        let entry = TrashEntry {
            mod_entry: ctx
                .lib
                .mods
                .iter()
                .find(|m| m.id == moved_already)
                .unwrap()
                .clone(),
            profiles: vec!["Principal".into()],
            positions: BTreeMap::from([("Principal".to_string(), 0)]),
            removed_at: now_unix(),
        };
        let dir = trash_root.join(&moved_already);
        fs::create_dir_all(&dir).unwrap();
        write_trash_entry(&dir, &entry).unwrap();
        write_json(&dir.join(TRASH_REMOVING), &()).unwrap();
        let stored = ctx
            .lib
            .mods
            .iter()
            .find(|m| m.id == moved_already)
            .unwrap()
            .vpks[0]
            .stored
            .clone();
        fs::rename(&stored, dir.join("a.vpk")).unwrap();

        // Another whose files are still in `store/`.
        let entry_b = TrashEntry {
            mod_entry: ctx
                .lib
                .mods
                .iter()
                .find(|m| m.id == still_stored)
                .unwrap()
                .clone(),
            profiles: vec!["Principal".into()],
            positions: BTreeMap::from([("Principal".to_string(), 1)]),
            removed_at: now_unix(),
        };
        let dir_b = trash_root.join(&still_stored);
        fs::create_dir_all(&dir_b).unwrap();
        write_trash_entry(&dir_b, &entry_b).unwrap();
        write_json(&dir_b.join(TRASH_REMOVING), &()).unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(ctx.lib.mods.is_empty());
        assert!(ctx.lib.profiles()[0].enabled.is_empty());
        for (dir, name) in [(&dir, "a.vpk"), (&dir_b, "b.vpk")] {
            assert!(!dir.join(TRASH_REMOVING).exists());
            assert!(dir.join(name).is_file());
            assert!(dir.join(TRASH_ENTRY).is_file());
        }
        assert!(!ctx.lib.data.join(STORE).join(&still_stored).exists());
        assert_eq!(ctx.lib.trash().len(), 2);
        let reloaded = Library::load(&ctx.lib.data).unwrap();
        assert!(reloaded.mods.is_empty());
        assert_eq!(reloaded.trash().len(), 2);
    }

    #[test]
    fn unmarked_old_store_folder_is_restored_or_kept_without_deleting_it() {
        let mut ctx = setup();
        let store = ctx.lib.data.join(STORE);
        let old_bytes = vpk::build(&[("sounds/old.vsnd_c", b"old")]);
        let old = store.join("gb-7.old");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("v1.vpk"), &old_bytes).unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(!old.exists());
        assert_eq!(fs::read(store.join("gb-7/v1.vpk")).unwrap(), old_bytes);
        assert!(ctx.lib.mods.is_empty());

        // Both folders present and no library entry: keep the old copy too.
        let old = store.join("gb-8.old");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("v1.vpk"), b"old").unwrap();
        let current = store.join("gb-8");
        fs::create_dir_all(&current).unwrap();
        fs::write(current.join("v2.vpk"), b"new").unwrap();
        ctx.lib.recover_store().unwrap();
        assert!(old.join("v1.vpk").is_file());
        assert!(current.join("v2.vpk").is_file());
    }

    #[test]
    fn failed_interrupted_restore_rollback_keeps_marker_and_files() {
        let mut ctx = setup();
        let id = add_audio(&mut ctx, "a", b"a");
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        ctx.lib.remove(&id, &ctx.game).unwrap();
        let trash_dir = ctx.lib.data.join(TRASH).join(&id);
        let store_dir = ctx.lib.data.join(STORE).join(&id);
        fs::create_dir_all(&store_dir).unwrap();
        fs::rename(trash_dir.join("a.vpk"), store_dir.join("a.vpk")).unwrap();
        write_json(&trash_dir.join(TRASH_RESTORING), &()).unwrap();
        // A directory at the destination makes the move back fail.
        fs::create_dir_all(trash_dir.join("a.vpk")).unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(trash_dir.join(TRASH_RESTORING).exists());
        assert!(store_dir.join("a.vpk").is_file());
        assert_eq!(ctx.lib.trash().len(), 1);

        fs::remove_dir(trash_dir.join("a.vpk")).unwrap();
        ctx.lib.recover_store().unwrap();
        assert!(!trash_dir.join(TRASH_RESTORING).exists());
        assert!(!store_dir.exists());
        assert_eq!(
            fs::read(trash_dir.join("a.vpk")).unwrap(),
            vpk::build(&[("sounds/a.vsnd_c", b"a")])
        );
    }

    #[test]
    fn interrupted_restore_goes_back_to_the_trash_at_launch() {
        let mut ctx = setup();
        let id = add_audio(&mut ctx, "a", b"a");
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        ctx.lib.remove(&id, &ctx.game).unwrap();
        let trash_dir = ctx.lib.data.join(TRASH).join(&id);
        let store_dir = ctx.lib.data.join(STORE).join(&id);

        // Stopped after the files moved to `store/` and the marker was
        // written, before the library was saved with the mod back.
        fs::create_dir_all(&store_dir).unwrap();
        fs::rename(trash_dir.join("a.vpk"), store_dir.join("a.vpk")).unwrap();
        write_json(&trash_dir.join(TRASH_RESTORING), &()).unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(ctx.lib.mods.is_empty());
        assert!(!store_dir.exists());
        assert!(trash_dir.join("a.vpk").is_file());
        assert!(!trash_dir.join(TRASH_RESTORING).exists());
        assert_eq!(ctx.lib.trash().len(), 1);
        let reloaded = Library::load(&ctx.lib.data).unwrap();
        assert!(reloaded.mods.is_empty());
        assert_eq!(reloaded.trash().len(), 1);

        // The entry is still restorable by hand.
        ctx.lib.restore(&id, &ctx.game).unwrap();
        assert_eq!(ctx.lib.mods.len(), 1);
        assert!(ctx.lib.synced(&ctx.game));
    }

    #[test]
    fn restore_marker_left_after_a_saved_restore_is_dropped() {
        let mut ctx = setup();
        let id = add_audio(&mut ctx, "a", b"a");
        ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        ctx.lib.remove(&id, &ctx.game).unwrap();
        let trash_dir = ctx.lib.data.join(TRASH).join(&id);
        let entry: TrashEntry =
            serde_json::from_slice(&fs::read(trash_dir.join(TRASH_ENTRY)).unwrap()).unwrap();
        // Saved restore, but cleaning the old trash folder failed: the mod is
        // in the library and its file is back in `store/`.
        let store_dir = ctx.lib.data.join(STORE).join(&id);
        fs::create_dir_all(&store_dir).unwrap();
        fs::rename(trash_dir.join("a.vpk"), store_dir.join("a.vpk")).unwrap();
        write_json(&trash_dir.join(TRASH_RESTORING), &()).unwrap();
        ctx.lib.mods.push(entry.mod_entry);
        ctx.lib.save().unwrap();

        ctx.lib.recover_store().unwrap();
        assert!(!trash_dir.exists());
        assert!(store_dir.join("a.vpk").is_file());
        assert_eq!(ctx.lib.mods.len(), 1);
        assert!(ctx.lib.trash().is_empty());
    }

    #[test]
    fn root_files_are_not_conflicts() {
        let mut ctx = setup();
        for name in ["a", "b"] {
            let vpk = ctx.vpk(
                &format!("{name}.vpk"),
                &[
                    ("README.txt", b"r"),
                    (&format!("panorama/{name}.vxml_c"), b"x"),
                ],
            );
            let id = ctx
                .lib
                .add(name, Kind::Ui, None, Source::Local, vec![vpk])
                .unwrap();
            ctx.lib.set_enabled(&id, true, &ctx.game).unwrap();
        }
        assert!(ctx.lib.conflicts().is_empty());
    }
}
