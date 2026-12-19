//! Installed mods: store copies, addons `pakNN` slots, conflicts.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::classify::Kind;
use crate::game::GamePaths;
use crate::vpk;

const STORE: &str = "store";
const TRASH: &str = "trash";
const TRASH_ENTRY: &str = "entry.json";
const INDEX: &str = "library.json";
const MAX_SLOT: u8 = 99;
pub const TRASH_DAYS: u64 = 7;
const DAY_SECS: u64 = 24 * 60 * 60;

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
}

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
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    /// Enabled mod ids, in load order.
    pub enabled: Vec<String>,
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
}

#[derive(Clone)]
pub struct Library {
    pub mods: Vec<InstalledMod>,
    slots: BTreeMap<u8, PathBuf>,
    slot_meta: BTreeMap<u8, SlotMeta>,
    profiles: Vec<Profile>,
    active: usize,
    data: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Conflict {
    pub path: String,
    pub winner: String,
    pub losers: Vec<String>,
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
            data: data.to_path_buf(),
        }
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

    pub fn load(data: &Path) -> io::Result<Self> {
        let file = data.join(INDEX);
        let (mods, slots, mut slot_meta, mut profiles, active) = match fs::read(&file) {
            Ok(bytes) => {
                let index: Index = match serde_json::from_slice(&bytes) {
                    Ok(index) => index,
                    Err(e) => {
                        // Never let the next save overwrite an unreadable index.
                        // shortcut: if the rename fails the file stays and the next save keeps it only as .bak; rare (own data dir).
                        let _ = crate::config::quarantine(&file);
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("library.json: {e}"),
                        ));
                    }
                };
                let mut mods = index.mods;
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
                (
                    mods,
                    index.slots,
                    index.slot_meta,
                    index.profiles,
                    index.active,
                )
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                (Vec::new(), BTreeMap::new(), BTreeMap::new(), Vec::new(), 0)
            }
            Err(e) => return Err(e),
        };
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
        Ok(Self {
            mods,
            slots,
            slot_meta,
            profiles,
            active,
            data: data.to_path_buf(),
        })
    }

    pub fn save(&mut self) -> io::Result<()> {
        self.sync_active_profile();
        fs::create_dir_all(&self.data)?;
        let index = Index {
            mods: self.mods.clone(),
            slots: self.slots.clone(),
            slot_meta: self.slot_meta.clone(),
            profiles: self.profiles.clone(),
            active: self.active,
        };
        let json = serde_json::to_vec_pretty(&index)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        crate::config::write_atomic(&self.data.join(INDEX), &json)
    }

    /// Move VPK files into the store and register the mod (disabled).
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
            Source::Local => (1u32..)
                .map(|n| format!("local-{n}"))
                .find(|id| !self.mods.iter().any(|m| &m.id == id))
                .unwrap(),
        };
        if self.mods.iter().any(|m| m.id == id) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("mod {id} is already installed"),
            ));
        }

        let dir = self.data.join(STORE).join(&id);
        fs::create_dir_all(&dir)?;
        let mut vpks = Vec::with_capacity(vpk_files.len());
        for file in vpk_files {
            let file_name = file
                .file_name()
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "VPK path has no file name")
                })?
                .to_owned();
            let stored = dir.join(&file_name);
            move_file(&file, &stored)?;
            let files = vpk::list_paths(&stored)?;
            vpks.push(InstalledVpk { stored, files });
        }

        let order = self.mods.iter().map(|m| m.order).max().unwrap_or(0) + 1;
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
        });
        self.save()?;
        Ok(id)
    }

    /// True when every enabled mod sits in a slot of `addons/`, same size,
    /// and nothing we placed is left over.
    pub fn synced(&self, game: &GamePaths) -> bool {
        let wanted: Vec<&PathBuf> = self
            .mods
            .iter()
            .filter(|m| m.enabled)
            .flat_map(|m| m.vpks.iter().map(|v| &v.stored))
            .collect();
        wanted.len() == self.slots.len()
            && wanted.iter().all(|stored| {
                self.slots.iter().any(|(slot, from)| {
                    let size = |p: &Path| fs::metadata(p).map(|m| m.len()).ok();
                    from == *stored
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

    fn apply_enabled(&mut self, enabled: &[String], game: &GamePaths) -> io::Result<()> {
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

    pub fn set_image(&mut self, id: &str, url: String) -> io::Result<()> {
        if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
            m.image = Some(url);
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
    /// The old files are kept until the new ones are in.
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
        let dir = self.data.join(STORE).join(id);
        let old = self.data.join(STORE).join(format!("{id}.old"));
        let _ = fs::remove_dir_all(&old);
        fs::rename(&dir, &old)?;
        let moved: io::Result<Vec<InstalledVpk>> = (|| {
            fs::create_dir_all(&dir)?;
            vpk_files
                .iter()
                .map(|file| {
                    let name = file.file_name().ok_or_else(|| not_found(id))?;
                    let stored = dir.join(name);
                    move_file(file, &stored)?;
                    let files = vpk::list_paths(&stored)?;
                    Ok(InstalledVpk { stored, files })
                })
                .collect()
        })();
        let vpks = match moved {
            Ok(vpks) => vpks,
            Err(e) => {
                let _ = fs::remove_dir_all(&dir);
                fs::rename(&old, &dir)?;
                return Err(e);
            }
        };
        if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
            m.vpks = vpks;
            m.source = Source::GameBanana {
                mod_id,
                file_ids,
                version,
            };
        }
        self.save()?;
        let _ = fs::remove_dir_all(&old);
        self.sync_checked(game)
    }

    /// Enable or disable a mod. Enabling a skin disables other skins of the
    /// same hero. Always re-syncs the addons folder.
    pub fn set_enabled(&mut self, id: &str, on: bool, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        let (kind, hero) = {
            let m = self.get(id)?;
            (m.kind, m.hero.clone())
        };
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
                }
            }
        }
        self.get_mut(id)?.enabled = on;
        self.save()?;
        self.sync_checked(game)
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
        self.save()?;
        self.sync_checked(game)
    }

    pub fn set_kind(&mut self, id: &str, kind: Kind) -> io::Result<()> {
        self.get_mut(id)?.kind = kind;
        self.save()
    }

    pub fn remove(&mut self, id: &str, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        let index = self
            .mods
            .iter()
            .position(|m| m.id == id)
            .ok_or_else(|| not_found(id))?;
        let removed = self.mods.remove(index);
        let mut profiles = Vec::new();
        let mut positions = BTreeMap::new();
        for profile in &mut self.profiles {
            if let Some(pos) = profile.enabled.iter().position(|enabled| enabled == id) {
                profiles.push(profile.name.clone());
                positions.insert(profile.name.clone(), pos);
                profile.enabled.remove(pos);
            }
        }
        let trash_dir = self.data.join(TRASH).join(&removed.id);
        if trash_dir.exists() {
            fs::remove_dir_all(&trash_dir)?;
        }
        fs::create_dir_all(&trash_dir)?;
        let store_dir = self.data.join(STORE).join(&removed.id);
        if store_dir.exists() {
            for item in fs::read_dir(&store_dir)? {
                let item = item?;
                move_file(&item.path(), &trash_dir.join(item.file_name()))?;
            }
            let _ = fs::remove_dir_all(&store_dir);
        }
        let entry = TrashEntry {
            mod_entry: removed,
            profiles,
            positions,
            removed_at: now_unix(),
        };
        write_trash_entry(&trash_dir, &entry)?;
        self.save()?;
        self.sync_checked(game)
    }

    /// Removed mods, newest first.
    pub fn trash(&self) -> Vec<TrashItem> {
        let mut items = read_trash(&self.data)
            .into_iter()
            .map(|(_, entry)| TrashItem {
                id: entry.mod_entry.id,
                name: entry.mod_entry.name,
                removed_at: entry.removed_at,
            })
            .collect::<Vec<_>>();
        items.sort_by_key(|item| std::cmp::Reverse(item.removed_at));
        items
    }

    pub fn restore(&mut self, id: &str, game: &GamePaths) -> io::Result<()> {
        crate::game::ensure_closed()?;
        if self.mods.iter().any(|m| m.id == id) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("mod {id} is already installed"),
            ));
        }
        let trash_dir = self.data.join(TRASH).join(id);
        let raw = fs::read(trash_dir.join(TRASH_ENTRY))?;
        let mut entry: TrashEntry = serde_json::from_slice(&raw).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("{TRASH_ENTRY}: {e}"))
        })?;
        let store_dir = self.data.join(STORE).join(id);
        for vpk in &entry.mod_entry.vpks {
            let name = vpk.stored.file_name().ok_or_else(|| not_found(id))?;
            if !trash_dir.join(name).exists() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("trash entry {id} is missing {}", name.to_string_lossy()),
                ));
            }
        }
        fs::create_dir_all(&store_dir)?;
        for vpk in &mut entry.mod_entry.vpks {
            let name = vpk
                .stored
                .file_name()
                .ok_or_else(|| not_found(id))?
                .to_os_string();
            let target = store_dir.join(&name);
            move_file(&trash_dir.join(&name), &target)?;
            vpk.stored = target;
        }
        entry.mod_entry.id = id.to_string();
        self.mods.push(entry.mod_entry);
        for name in &entry.profiles {
            let Some(profile) = self.profiles.iter_mut().find(|p| &p.name == name) else {
                continue;
            };
            if profile.enabled.iter().any(|enabled| enabled == id) {
                continue;
            }
            let pos = entry
                .positions
                .get(name)
                .copied()
                .unwrap_or(profile.enabled.len())
                .min(profile.enabled.len());
            profile.enabled.insert(pos, id.to_string());
        }
        let _ = fs::remove_dir_all(&trash_dir);
        let enabled = self.profiles[self.active].enabled.clone();
        self.apply_enabled(&enabled, game)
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
        self.remove_placed(&game.addons())?;
        self.save()
    }

    fn remove_placed(&mut self, addons: &Path) -> io::Result<()> {
        for nn in self.slots.keys() {
            remove_file(&addons.join(pak_name(*nn)))?;
        }
        self.slots.clear();
        self.slot_meta.clear();
        Ok(())
    }

    /// The stored VPKs of the enabled mods, in load order.
    fn wanted(&self) -> Vec<PathBuf> {
        let mut enabled: Vec<&InstalledMod> = self.mods.iter().filter(|m| m.enabled).collect();
        enabled.sort_by_key(|m| m.order);
        enabled
            .into_iter()
            .flat_map(|m| m.vpks.iter().map(|v| v.stored.clone()))
            .collect()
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

        let previous_slots = self.slots.clone();
        let previous_meta = self.slot_meta.clone();
        let wanted = self.wanted();
        let planned = match self.plan_slots(&wanted, &addons, &previous_slots, &previous_meta) {
            Ok(planned) => planned,
            Err(e) if e.kind() == io::ErrorKind::StorageFull => {
                self.plan_fresh(&wanted, &addons, &previous_slots, &previous_meta)?
            }
            Err(e) => return Err(e),
        };
        let planned_meta: BTreeMap<u8, SlotMeta> = planned
            .iter()
            .filter_map(|(nn, stored)| {
                let meta = fingerprint(stored).or_else(|| {
                    if previous_slots.get(nn).is_some_and(|from| from == stored) {
                        previous_meta.get(nn).cloned()
                    } else {
                        None
                    }
                })?;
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
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::StorageFull, "no free pak slot (1..=99)")
                    })?,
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
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::StorageFull, "no free pak slot (1..=99)")
                })?;
            planned.insert(slot, stored.clone());
        }
        Ok(planned)
    }

    /// Files touched by more than one enabled mod. The winner is the mod
    /// placed in the lower `pakNN` slot, i.e. the one with the lower order.
    pub fn conflicts(&self) -> Vec<Conflict> {
        let mut enabled: Vec<&InstalledMod> = self.mods.iter().filter(|m| m.enabled).collect();
        enabled.sort_by_key(|m| m.order);

        let mut by_path: BTreeMap<&str, Vec<&InstalledMod>> = BTreeMap::new();
        for m in enabled {
            for vpk in &m.vpks {
                // Root files (README.txt, credits) are never loaded by the game.
                for file in vpk.files.iter().filter(|f| f.contains('/')) {
                    let owners = by_path.entry(file.as_str()).or_default();
                    if !owners.iter().any(|owner| owner.id == m.id) {
                        owners.push(m);
                    }
                }
            }
        }

        by_path
            .into_iter()
            .filter(|(_, owners)| owners.len() > 1)
            .map(|(path, owners)| Conflict {
                path: path.to_string(),
                winner: owners[0].id.clone(),
                losers: owners[1..].iter().map(|m| m.id.clone()).collect(),
            })
            .collect()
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

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn write_trash_entry(dir: &Path, entry: &TrashEntry) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(entry)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(dir.join(TRASH_ENTRY), json)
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
    if !meta.is_file() {
        return None;
    }
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| (d.as_secs(), d.subsec_nanos()));
    #[cfg(unix)]
    let inode = Some(std::os::unix::fs::MetadataExt::ino(&meta));
    #[cfg(not(unix))]
    let inode = None;
    Some(SlotMeta {
        len: meta.len(),
        modified,
        inode,
    })
}

/// The slot still holds `stored`, as placed: same journal entry and source,
/// same stored file, same destination size. Copies across disks keep their
/// size even without a shared inode.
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
    match previous_meta.get(&nn) {
        Some(meta) => {
            fingerprint(stored).as_ref() == Some(meta)
                && fs::metadata(&dest).is_ok_and(|m| m.is_file() && m.len() == meta.len)
        }
        None => same_size(&dest, stored),
    }
}

/// The file in `nn` is the one we placed there: its size still matches the
/// recorded source (which may since have been removed or updated).
fn slot_is_ours(
    previous_slots: &BTreeMap<u8, PathBuf>,
    previous_meta: &BTreeMap<u8, SlotMeta>,
    addons: &Path,
    nn: u8,
) -> bool {
    let dest = addons.join(pak_name(nn));
    match previous_meta.get(&nn) {
        Some(meta) => fs::metadata(&dest).is_ok_and(|m| m.is_file() && m.len() == meta.len),
        None => previous_slots
            .get(&nn)
            .is_some_and(|from| same_size(&dest, from)),
    }
}

/// Link or copy to `<dest>.tmp`, then rename over `dest`: a failure never
/// leaves a partial `pakNN_dir.vpk`, and the old `dest` stays until the new
/// copy is ready.
fn place(from: &Path, dest: &Path) -> io::Result<()> {
    let mut name = dest.as_os_str().to_os_string();
    name.push(".tmp");
    let temp = PathBuf::from(name);
    let _ = fs::remove_file(&temp);
    if let Err(e) = link_or_copy(from, &temp) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    #[cfg(windows)]
    let renamed = match fs::rename(&temp, dest) {
        Ok(()) => Ok(()),
        Err(_) if dest.exists() => {
            remove_file(dest)?;
            fs::rename(&temp, dest)
        }
        Err(e) => Err(e),
    };
    #[cfg(not(windows))]
    let renamed = fs::rename(&temp, dest);
    if let Err(e) = renamed {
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
            fs::write(&path, vpk::synthetic(files)).unwrap();
            path
        }

        fn placed(&self, slot: u8) -> PathBuf {
            self.game.addons().join(format!("pak{slot:02}_dir.vpk"))
        }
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
        assert_eq!(fs::read(ctx.placed(1)).unwrap(), vpk::synthetic(files));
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
            vpk::synthetic(&[("materials/x.vmat_c", b"b")])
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
    fn updating_in_place_with_one_size_replaces_the_placed_file() {
        let mut ctx = setup();
        let dir = ctx.tmp.path().join("v1");
        fs::create_dir_all(&dir).unwrap();
        let v1 = dir.join("same.vpk");
        fs::write(&v1, vpk::synthetic(&[("sounds/a.vsnd_c", b"1")])).unwrap();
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
        let bytes = vpk::synthetic(&[("sounds/a.vsnd_c", b"2")]);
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
    fn corrupt_or_truncated_index_is_kept_aside_and_the_next_save_does_not_erase_it() {
        for original in [
            &b"{ this is not json"[..],
            &b"{\"mods\": [{\"id\": \"x\""[..],
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let data = tmp.path();
            let file = data.join("library.json");
            fs::write(&file, original).unwrap();
            assert!(Library::load(data).is_err());
            assert!(!file.exists());
            let kept: Vec<_> = fs::read_dir(data)
                .unwrap()
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with("library.json.corrupt-"))
                .collect();
            assert_eq!(kept.len(), 1);
            assert_eq!(fs::read(data.join(&kept[0])).unwrap(), original);
            Library::new(data).save().unwrap();
            assert_eq!(fs::read(data.join(&kept[0])).unwrap(), original);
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
    fn restore_refuses_when_reinstalled() {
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
        ctx.lib.remove(&id, &ctx.game).unwrap();
        let again = ctx
            .lib
            .add(
                "A2",
                Kind::Audio,
                None,
                Source::Local,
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
