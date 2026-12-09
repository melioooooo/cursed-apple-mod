# Cursed Apple Mod v1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A native Rust + Slint Deadlock mod manager (GameBanana store, library for every mod type, FPS cfg, portable `.cursed` share file, DMM takeover) that idles under ~50 MB RAM on Windows and Linux.

**Architecture:** One binary crate. Pure-logic modules (`game`, `gameinfo`, `vpk`, `classify`, `library`, `archive`, `gamebanana`, `cfg`, `share`, `dmm`, `assets`) have no UI dependency and carry unit tests. `main.rs` wires them to Slint screens in `ui/`. Network and disk work runs on `std::thread` and posts back with `slint::Weak::upgrade_in_event_loop`. No async runtime.

**Tech Stack:** Rust 1.96 (edition 2024), slint 1.19 (`gettext`-free bundled translations), ureq 3 (rustls), serde + serde_json, zip, sevenz-rust2, unrar, md-5, image (`default-features = false`, features `jpeg`, `png`, `webp`), dirs, tempfile (dev).

**Spec:** `docs/superpowers/specs/2026-12-08-cursed-apple-mod-design.md`

## Global Constraints

- 100 % Rust, UI in Slint, no WebView/Tauri/Electron. Only C/C++ allowed: the `unrar` crate.
- One binary per platform, no runtime to install. Targets: `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`.
- RAM (RSS) target: under ~50 MB idle, and no growth after 5 minutes of store browsing.
- Network: only `gamebanana.com` / `api.gamebanana.com` / GameBanana image CDN. No telemetry.
- Never copy code from Deadlock Mod Manager (GPL-3.0). Licence MIT. GitHub repo **private**, account `melioooooo`, name `cursed-apple-mod`.
- Never commit Valve files (fonts, images, VPKs). Fonts and portraits are read from the user's install at runtime.
- Every write to a game file is reversible: back up `gameinfo.gi` once to `gameinfo.gi.cursed-backup` before the first write.
- Look: Deadlock DA. Forbidden: pulsing dots, glows/halos, neon, scanlines, HUD corner brackets, purple gradients, generic rounded cards.
- UI strings in English in source (`@tr("…")`), French translation bundled; language follows system, switchable in settings.
- App data: `dirs::data_dir()/cursed-apple-mod/`; cache: `dirs::cache_dir()/cursed-apple-mod/`.
- GameBanana: `API = "https://gamebanana.com/apiv11/"`, Deadlock game id `20948`.

## Review Focus

1. **A Deadlock update rewrites `gameinfo.gi`** → mods silently stop loading. Expect: the app re-checks and re-applies at every launch and after every sync. Test in Task 3 (`reapplies_on_vanilla_file`).
2. **Foreign `pakNN_dir.vpk` in `addons/`** (hand-installed, another manager) → must never be overwritten or deleted. Test in Task 6 (`sync_skips_foreign_slots`).
3. **Download cut or MD5 mismatch** → no half mod in the library. Test in Task 8 (`download_bad_md5_leaves_nothing`).
4. **Hostile or odd archive** (no VPK, nested folders, `../` names) → clear error, nothing written outside the temp dir. Test in Task 7 (`zip_slip_rejected`, `nested_vpk_found`, `no_vpk_is_error`).
5. **Steam in a non-default place** (Flatpak, second library, Windows `D:\\SteamLibrary` escaped in VDF) → game found, else manual path with a clear message. Test in Task 2 (`parses_windows_escaped_paths`, `flatpak_root_listed`).

---

## File Structure

```
Cargo.toml  build.rs  LICENSE  README.md  .gitignore
.github/workflows/ci.yml          build + test linux/windows; release on tag
src/main.rs                       window, wiring, background threads
src/config.rs                     Settings (game path, lang, cfg state) json
src/game.rs                       Steam / Deadlock detection, GamePaths
src/gameinfo.rs                   mount citadel/addons in gameinfo.gi
src/vpk.rs                        VPK v1/v2 directory reader + file read
src/classify.rs                   Kind + hero from category / VPK paths
src/library.rs                    installed mods, store dir, slot sync, conflicts
src/archive.rs                    zip / 7z / rar / raw vpk → .vpk files on disk
src/gamebanana.rs                 API client + JSON parsing + download
src/images.rs                     thumbnail disk cache → slint::Image
src/cfg.rs                        autoexec managed block + presets
src/share.rs                      .cursed export / parse / import plan
src/dmm.rs                        read .dmm.json, adopt DMM mods
src/assets.rs                     Deadlock fonts + hero portraits from game VPK
presets/perf-max.cfg  presets/balanced.cfg
ui/theme.slint  ui/app.slint  ui/store.slint  ui/library.slint  ui/cfg.slint  ui/share.slint  ui/settings.slint  ui/onboarding.slint
i18n/fr/LC_MESSAGES/cursed-apple-mod.po
tests/fixtures/                   captured GameBanana JSON, sample .dmm.json, sample gameinfo.gi
```

---

### Task 1: Scaffold, window, CI, private repo

**Files:** Create `Cargo.toml`, `build.rs`, `src/main.rs`, `ui/theme.slint`, `ui/app.slint`, `LICENSE` (MIT, "Cursed Apple Mod contributors"), `README.md`, `.gitignore` (`target/`), `.github/workflows/ci.yml`.

**Interfaces:**
- Produces: `ui/theme.slint` exports `global Theme` with colour, spacing and font tokens used by every later screen; `ui/app.slint` exports `AppWindow` with a left nav of 5 pages (`Store`, `Library`, `Cfg`, `Share`, `Settings`) and `in-out property <int> page`.

- [ ] **Step 1:** `cargo init --name cursed-apple-mod`, add deps from the Tech Stack line; `[profile.release] opt-level = "s", lto = true, codegen-units = 1, strip = true, panic = "abort"`.
- [ ] **Step 2:** `build.rs`: `slint_build::compile_with_config("ui/app.slint", CompilerConfiguration::new().with_bundled_translations("i18n"))`. Slint renderer: enable features `backend-winit`, `renderer-femtovg`, `renderer-software`, `compat-1-2`; default to femtovg, `SLINT_BACKEND=winit-software` documented in README as low-RAM fallback.
- [ ] **Step 3:** Theme tokens (Deadlock DA, flat): background `#14130f`, panel `#1d1b16`, ink `#e9e1cc` (parchment), muted `#9a907a`, accent `#c8a35a` (brass), accent-2 `#5f7d6b` (patina green), danger `#b5523b`; hairline borders 1px, square corners (radius 0–2px), no shadows. Font: system serif/sans until Task 16 (no bundled font).
- [ ] **Step 4:** Run `cargo run --release`; expected: window titled "Cursed Apple Mod" with the 5-page nav. Measure: `ps -o rss= -p $(pgrep cursed-apple)` → record number in README "RAM" table (Linux, idle).
- [ ] **Step 5:** CI: matrix `ubuntu-latest` (apt `libfontconfig1-dev libxkbcommon-dev`) + `windows-latest`; `cargo test --locked` then `cargo build --release`; on tag `v*` upload `cursed-apple-mod-linux-x86_64` and `cursed-apple-mod-windows-x86_64.exe` to a GitHub release.
- [ ] **Step 6:** `gh repo create melioooooo/cursed-apple-mod --private --source . --push`; check CI green with `gh run watch`.
- [ ] **Step 7:** Commit `chore: scaffold Slint app, CI`.

### Task 2: Game detection (`src/game.rs`)

**Interfaces:**
- Produces:
  - `pub struct GamePaths { pub root: PathBuf }` (`…/steamapps/common/Deadlock`), methods `citadel() -> PathBuf` (`root/game/citadel`), `addons()`, `gameinfo()`, `cfg_dir()`, `pak01() -> PathBuf` (`citadel/pak01_dir.vpk`).
  - `pub fn steam_roots() -> Vec<PathBuf>`: Linux `~/.steam/steam`, `~/.local/share/Steam`, `~/.var/app/com.valvesoftware.Steam/.local/share/Steam`; Windows `HKCU\Software\Valve\Steam\SteamPath` (crate `winreg`, `[target.'cfg(windows)'.dependencies]`) then `%ProgramFiles(x86)%\Steam`.
  - `pub fn libraries_from_vdf(text: &str) -> Vec<PathBuf>`: every `"path" "<value>"` with `\\` unescaped.
  - `pub fn find_game(roots: &[PathBuf]) -> Option<GamePaths>`: first library where `steamapps/common/Deadlock/game/citadel/gameinfo.gi` exists.
  - `pub fn validate(root: &Path) -> Option<GamePaths>` for a manual path (accepts `Deadlock/` or `Deadlock/game/citadel/`).

- [ ] **Step 1: Failing tests**
```rust
#[test] fn parses_windows_escaped_paths() {
    let v = "\"libraryfolders\"\n{\n\"0\"\n{\n\"path\"\t\t\"D:\\\\SteamLibrary\"\n}\n}";
    assert_eq!(libraries_from_vdf(v), vec![PathBuf::from("D:\\SteamLibrary")]);
}
#[test] fn finds_game_in_second_library() { /* tempdir with 2 libraries, gameinfo.gi only in 2nd → Some(root of 2nd) */ }
#[test] fn flatpak_root_listed() { /* cfg(unix): steam_roots() contains a path ending ".var/app/com.valvesoftware.Steam/.local/share/Steam" */ }
#[test] fn validate_accepts_citadel_dir() { /* validate(tmp/Deadlock/game/citadel) == validate(tmp/Deadlock) */ }
```
- [ ] **Step 2:** `cargo test game::` → FAIL. **Step 3:** implement. **Step 4:** PASS. **Step 5:** commit `feat: detect Deadlock install`.

### Task 3: gameinfo mount (`src/gameinfo.rs`)

**Interfaces:**
- Consumes: `GamePaths`.
- Produces: `pub const MARK: &str = "// cursed-apple-mod";` `pub fn ensure_addons(text: &str) -> Option<String>` (None = already mounted: any uncommented line whose role is `Game` and value `citadel/addons`, which covers DMM's block); `pub fn apply(game: &GamePaths) -> io::Result<bool>` (true = file changed).
- Inserted line goes as the **first** entry inside `SearchPaths { … }`, indent copied from the next entry: `{indent}Game\t\tcitadel/addons {MARK}`.

- [ ] **Step 1: Failing tests** using `tests/fixtures/gameinfo.gi` (copy the real file's `FileSystem` section from a local install; it is a config file, short, but keep only `SearchPaths` structure, not Valve comments).
```rust
#[test] fn reapplies_on_vanilla_file() { let out = ensure_addons(VANILLA).unwrap(); assert!(out.contains("Game\t\tcitadel/addons // cursed-apple-mod")); assert!(ensure_addons(&out).is_none()); }
#[test] fn dmm_block_counts_as_mounted() { assert!(ensure_addons(&VANILLA.replace("SearchPaths\n\t\t{", "SearchPaths\n\t\t{\n\t\t\tGame\t\tcitadel/addons // dmm-search-path")).is_none()); }
#[test] fn mount_precedes_game_citadel() { /* index of our line < index of first "Game\t\t\t\tcitadel" */ }
#[test] fn backup_written_once() { /* apply twice on temp copy → .cursed-backup equals original vanilla */ }
```
- [ ] Steps 2–5: fail, implement, pass, commit `feat: mount addons in gameinfo.gi`.

### Task 4: VPK reader (`src/vpk.rs`)

**Interfaces:**
- Produces: `pub struct VpkEntry { pub path: String, crc: u32, preload: Vec<u8>, archive: u16, offset: u32, len: u32 }`; `pub fn read_dir(path: &Path) -> io::Result<(Vec<VpkEntry>, u64 /* data_start */)>`; `pub fn read_file(dir: &Path, data_start: u64, e: &VpkEntry) -> io::Result<Vec<u8>>`; `pub fn list_paths(path: &Path) -> io::Result<Vec<String>>`.
- Format: signature `0x55AA1234`, version 1 (header 12 B) or 2 (header 28 B); tree = ext → dir → name (NUL strings, empty string ends a level; dir `" "` means root); entry = crc u32, preload u16, archive u16, offset u32, len u32, terminator `0xFFFF`, then preload bytes. `archive == 0x7FFF` → data in the dir file at `data_start + offset`; else `pak01_{archive:03}.vpk` next to the dir file.

- [ ] **Step 1: Failing tests** with a test-only writer `fn build_vpk(files: &[(&str, &[u8])]) -> Vec<u8>` (v2, all data in-file):
```rust
#[test] fn lists_paths() { assert_eq!(sorted(list_paths(tmp_vpk(&[("models/heroes/haze/haze.vmdl_c", b"x"), ("sounds/a.vsnd_c", b"y")]))), vec!["models/heroes/haze/haze.vmdl_c", "sounds/a.vsnd_c"]); }
#[test] fn reads_file_bytes() { /* read_file returns b"y" */ }
#[test] fn rejects_non_vpk() { assert!(read_dir(tmp_file(b"PK\x03\x04")).is_err()); }
```
- [ ] Steps 2–5, commit `feat: VPK directory reader`.
- [ ] **Step 6 (manual):** `cargo test vpk::real -- --ignored` runs `list_paths(game.pak01())` against the local install and prints the count and any `panorama/fonts/` entries; expected: thousands of paths, ≥1 `.ttf`/`.otf`.

### Task 5: Classification (`src/classify.rs`)

**Interfaces:**
- Produces: `#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)] #[serde(rename_all = "lowercase")] pub enum Kind { Skin, Audio, Ui, Qol, Map, Other }`; `pub fn kind_from_category(name: &str) -> Option<Kind>`; `pub fn kind_from_paths(paths: &[String]) -> Kind`; `pub fn hero_from_paths(paths: &[String]) -> Option<String>`.
- Paths rule (majority of files): `models/`, `materials/` → Skin; `sounds/`, `soundevents/` → Audio; `panorama/` → Ui; `maps/` → Map; else Other. Hero = folder after `models/heroes/` or `models/heroes_staging/`, only when Kind is Skin.
- Category rule: fetch the live list once (`Mod/Categories?_idGameRow=20948&_sSort=a_to_z&_bShowEmpty=true`), save to `tests/fixtures/categories.json`, map every root category name to a Kind in a `match` (case-insensitive); unknown → None.

- [ ] **Step 1: Failing tests**: `skin_with_hero` (haze paths → Skin, Some("haze")), `audio_majority`, `panorama_is_ui`, `every_fixture_category_mapped` (each root name in fixture gives Some, except ones listed in a deliberate `UNMAPPED` const).
- [ ] Steps 2–5, commit `feat: classify mods by type and hero`.

### Task 6: Library and slot sync (`src/library.rs`, `src/config.rs`)

**Interfaces:**
- Consumes: `GamePaths`, `Kind`, `vpk::list_paths`.
- Produces:
  - `pub enum Source { GameBanana { mod_id: u64, file_ids: Vec<u64>, version: i64 }, Local }` (serde tagged).
  - `pub struct InstalledVpk { pub stored: PathBuf /* in data/store */, pub files: Vec<String> }`
  - `pub struct InstalledMod { pub id: String /* "gb-<id>" | "local-<n>" */, pub name: String, pub kind: Kind, pub hero: Option<String>, pub source: Source, pub vpks: Vec<InstalledVpk>, pub enabled: bool, pub order: u32 }`
  - `pub struct Library { pub mods: Vec<InstalledMod>, slots: BTreeMap<u8, PathBuf> /* pak NN → stored file */, data: PathBuf }`
  - `Library::load(data: &Path) -> io::Result<Self>`, `save(&self)`, `add(&mut self, name, kind, hero, source, vpk_files: Vec<PathBuf>) -> io::Result<String>` (moves files into `data/store/<id>/`, computes `files` with `list_paths`, `order = max+1`), `set_enabled(&mut self, id, on, game) -> io::Result<()>`, `set_kind(&mut self, id, Kind)`, `remove(&mut self, id, game)`, `sync(&mut self, game) -> io::Result<()>`, `conflicts(&self) -> Vec<Conflict>`.
  - `pub struct Conflict { pub path: String, pub winner: String, pub losers: Vec<String> }`
  - `config.rs`: `pub struct Settings { pub game_path: Option<PathBuf>, pub lang: Option<String>, pub cfg: crate::cfg::CfgState }` with `load(data)`, `save(data)`.
- `sync` algorithm: delete every `addons/pakNN_dir.vpk` listed in `slots`; walk enabled mods by `order`, each VPK takes the lowest NN in 1..=99 whose file does not exist; place by `fs::hard_link`, falling back to `fs::copy`; record in `slots`; save; then `gameinfo::apply`.
- `set_enabled(on=true)` on a Skin with `hero` disables other enabled Skins of that hero.
- Conflict winner = the mod in the lower NN slot. *(Verify in game: install two HUD mods touching one file and check which shows; flip the rule if wrong and note it in README.)*

- [ ] **Step 1: Failing tests** (tempdirs for data and fake game):
```rust
#[test] fn enable_places_pak_files() { /* add 1 mod, enable, sync → addons/pak01_dir.vpk exists, same bytes */ }
#[test] fn disable_removes_only_ours() { /* disable → pak01 gone, store copy kept */ }
#[test] fn sync_skips_foreign_slots() { /* pre-existing addons/pak01_dir.vpk not ours → our mod lands in pak02, foreign bytes untouched after enable+disable */ }
#[test] fn one_skin_per_hero() { /* two haze skins, enable A then B → A disabled; audio mod stays enabled */ }
#[test] fn conflicts_reported() { /* two enabled mods share "panorama/x.vxml_c" → 1 Conflict, winner = earlier order */ }
#[test] fn survives_reload() { /* save, load → same mods and slots */ }
```
- [ ] Steps 2–5, commit `feat: mod library with slot sync and conflicts`.

### Task 7: Archives (`src/archive.rs`)

**Interfaces:**
- Produces: `pub fn extract_vpks(archive: &Path, out_dir: &Path) -> Result<Vec<PathBuf>, ArchiveError>`; `pub enum ArchiveError { NoVpk, Unsupported, Unsafe(String), Io(io::Error) }` with `Display`.
- Detect by magic: `PK\x03\x04` zip, `7z\xBC\xAF\x27\x1C` 7z, `Rar!\x1A\x07` rar, `\x34\x12\xAA\x55` raw VPK (copied as-is). Keep only `*.vpk` entries, at any depth, written flat to `out_dir` by basename (dedupe `name (2).vpk`). Stream to disk, never hold a whole VPK in memory. Reject names with `..` or absolute paths (`Unsafe`).

- [ ] **Step 1: Failing tests**: `zip_flat` (zip with `a.vpk` → 1 file), `nested_vpk_found` (`Mod/Variant B/pak01_dir.vpk`), `no_vpk_is_error` (zip with only `readme.txt` → `NoVpk`), `zip_slip_rejected` (entry `../evil.vpk` → `Unsafe`, nothing outside `out_dir`), `raw_vpk_passthrough`, `seven_z_flat` (build 7z with `sevenz-rust2` in test). RAR: `#[ignore]` test against a fixture `.rar` you create locally with `rar` if available; do not commit third-party archives.
- [ ] Steps 2–5, commit `feat: extract VPKs from zip/7z/rar`.

### Task 8: GameBanana client + thumbnails (`src/gamebanana.rs`, `src/images.rs`)

**Interfaces:**
- Produces:
  - `pub struct ModSummary { pub id: u64, pub name: String, pub thumb: Option<String>, pub category: String, pub downloads: u64, pub updated: i64 }`
  - `pub struct GbFile { pub id: u64, pub name: String, pub size: u64, pub url: String, pub md5: String, pub added: i64 }`
  - `pub struct ModProfile { pub summary: ModSummary, pub text: String /* HTML stripped to plain text */, pub images: Vec<String>, pub files: Vec<GbFile> }`
  - `pub enum Sort { Popular, Latest, Updated }`
  - `pub fn list(page: u32, sort: Sort, category: Option<u64>) -> Result<Vec<ModSummary>>` → `Mod/Index?_nPerpage=20&_aFilters[Generic_Game]=20948&_nPage={page}&_sSort=…`
  - `pub fn search(query: &str, page: u32) -> Result<Vec<ModSummary>>` → `Util/Search/Results?_sModelName=Mod&_idGameRow=20948&_sSearchString=…&_nPage=` (verify live; adjust and keep the fixture).
  - `pub fn profile(id: u64) -> Result<ModProfile>` → `Mod/{id}/ProfilePage`.
  - `pub fn categories() -> Result<Vec<(u64, String)>>`.
  - `pub fn download(file: &GbFile, dest: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<()>`: write to `dest.with_extension("part")`, check MD5 (`md-5`), rename only on match.
  - Pure parsers `parse_list(&str)`, `parse_profile(&str)`, `parse_categories(&str)` tested against `tests/fixtures/gb_*.json` captured once with `curl`.
  - `images.rs`: `pub fn thumb(url: &str, cache: &Path) -> Result<slint::SharedPixelBuffer<slint::Rgba8Pixel>>`: disk cache by URL hash, decode with `image`, resize to max 320 px wide before converting. Page models are replaced on page change so decoded images are freed (no global in-memory cache).
- One shared `ureq::Agent` with User-Agent `cursed-apple-mod/<version>` (no personal info), 15 s timeout.

- [ ] **Step 1: Failing tests**: `parses_list_fixture` (≥1 summary, ids > 0, names non-empty), `parses_profile_files` (files have url, md5 len 32), `download_bad_md5_leaves_nothing` (serve bytes from a `std::net::TcpListener` thread, wrong md5 → Err, neither `dest` nor `.part` exists), `thumb_is_bounded` (decode a 2000 px PNG fixture made in test → width ≤ 320).
- [ ] Steps 2–5, commit `feat: GameBanana client and thumbnail cache`.

### Task 9: Cfg and presets (`src/cfg.rs`, `presets/`)

**Interfaces:**
- Produces: `pub const BEGIN: &str = "// >>> cursed-apple-mod (managed) >>>";` `pub const END: &str = "// <<< cursed-apple-mod <<<";` `#[derive(Serialize, Deserialize, Default, Clone)] pub struct CfgState { pub preset: Option<String>, pub custom: Vec<String> }`; `pub fn presets() -> &'static [(&'static str, &'static str)]` (id, file text via `include_str!`); `pub fn render(state: &CfgState) -> Vec<String>`; `pub fn apply_block(existing: &str, lines: &[String]) -> String`; `pub fn write(game: &GamePaths, state: &CfgState) -> io::Result<()>` (target `cfg_dir()/autoexec.cfg`).
- Presets `perf-max` and `balanced`: only convars confirmed in Deadlock; each file starts with `// source: <url>` lines (≥2 public guides). No `sv_cheats`, no `-` launch options inside cfg. Check whether Deadlock runs `autoexec.cfg` without `+exec autoexec`; if it does not, the Cfg screen shows the launch option to paste in Steam with a copy button.

- [ ] **Step 1: Failing tests**: `keeps_user_lines` (block inserted, user lines before/after unchanged), `replaces_block` (second apply has exactly one BEGIN), `empty_removes_block`, `presets_are_clean` (every non-comment line matches `^[a-z0-9_]+( .+)?$` and none contains `sv_cheats`).
- [ ] Steps 2–5, commit `feat: managed autoexec block and FPS presets`.

### Task 10: Share file (`src/share.rs`)

**Interfaces:**
- Consumes: `Library`, `CfgState`, `Kind`.
- Produces:
  - `#[derive(Serialize, Deserialize)] pub struct ShareFile { pub format: String /* "cursed-apple-mod" */, pub version: u32 /* 1 */, pub mods: Vec<SharedMod>, pub cfg: CfgState }`
  - `pub struct SharedMod { pub gb_mod_id: u64, pub file_ids: Vec<u64>, pub name: String, pub kind: Kind, pub hero: Option<String>, pub enabled: bool, pub order: u32 }`
  - `pub fn export(lib: &Library, cfg: &CfgState) -> (String, usize /* local mods skipped */)` (pretty JSON).
  - `pub fn parse(text: &str) -> Result<ShareFile, String>` (wrong `format` or `version > 1` → Err with a readable message).
  - `pub struct ImportPlan { pub download: Vec<SharedMod>, pub already: Vec<(String /* lib id */, SharedMod)> }` and `pub fn plan(share: &ShareFile, lib: &Library) -> ImportPlan` (match on `gb_mod_id`). Empty `file_ids` (adopted from DMM) = take the newest file; if the mod has several VPK-bearing files, the UI asks.
- Extension `.cursed`.

- [ ] **Step 1: Failing tests**: `roundtrip` (export → parse → same mods/cfg), `local_mods_counted_not_exported`, `rejects_future_version`, `plan_splits_known_and_missing`.
- [ ] Steps 2–5, commit `feat: portable .cursed share file`.

### Task 11: DMM takeover (`src/dmm.rs`)

**Interfaces:**
- Consumes: `Library::add`, `Library::sync`, `GamePaths`.
- Produces: `pub struct DmmMod { pub key: String, pub enabled: bool, pub order: u32, pub vpks: Vec<PathBuf> /* absolute, current or disabled */ }`; `pub fn read(addons: &Path) -> Option<Vec<DmmMod>>` (parses `addons/.dmm.json`: top `version`, `mods` map keyed by mod id, entry keys `enabled`, `order`, `currentVpks`, `disabledVpks`); `pub fn adopt(lib: &mut Library, game: &GamePaths, mods: Vec<DmmMod>, names: &dyn Fn(u64) -> Option<(String, String /* category */)>) -> io::Result<usize>`.
- Numeric key → `Source::GameBanana { mod_id, file_ids: vec![], version: 0 }`, name/category from `names` (GameBanana profile; offline → `"Mod <id>"`), kind from category else paths. Other keys (`local-…`, `snd-…`) → `Source::Local`. VPK files are **moved** from `addons/` into our store, then `sync` re-places enabled ones. `.dmm.json` is renamed `.dmm.json.cursed-adopted` (not deleted). The onboarding screen tells the user to close DMM first.

- [ ] **Step 1: Failing tests** with `tests/fixtures/dmm.json` (hand-written in DMM's shape, 1 enabled GB mod, 1 disabled local): `reads_manifest`, `adopt_moves_and_reenables` (after adopt: enabled one is in `addons/pakNN_dir.vpk`, disabled one is only in store, manifest renamed), `adopt_offline_names`.
- [ ] Steps 2–5, commit `feat: take over Deadlock Mod Manager installs`.

### Task 12: Library, Cfg, Settings screens

**Files:** `ui/library.slint`, `ui/cfg.slint`, `ui/settings.slint`, `src/main.rs`.

**Interfaces:**
- Consumes: Tasks 2, 3, 5, 6, 9, `config.rs`.
- Produces: Slint structs `ModRow { id: string, name: string, kind: string, hero: string, enabled: bool, conflict: string }`; callbacks `toggle(string)`, `remove(string)`, `set-kind(string, string)`, `apply-cfg()`, `pick-game-folder()` (no file-dialog crate: a path text field plus a "Detect again" button).
- Library grouped: Skins by hero, then Audio, UI, QoL, Maps, Other; each row: name, type, toggle, menu (change type, uninstall); conflict line under the row in `danger` colour naming the winner.
- Cfg: preset radio list, custom lines editor (TextEdit), Apply button, launch-option hint if needed (Task 9).
- Settings: game path (detected / manual), language (System / English / Français) via `slint::select_bundled_translation`.

- [ ] **Step 1:** Implement; every user action goes through the module functions then refreshes the model from `Library`.
- [ ] **Step 2 (verify):** with a fake game dir (`CURSED_GAME_DIR` env override read in `main.rs`), add a local VPK, toggle on/off, check `addons/` contents with `ls`; screenshot each screen; check against Global Constraints look rules.
- [ ] **Step 3:** commit `feat: library, cfg and settings screens`.

### Task 13: Store screen and install flow

**Files:** `ui/store.slint`, `src/main.rs`.

**Interfaces:**
- Consumes: Task 7, 8, 6, 5.
- Produces: `StoreCard { id: int, name: string, thumb: image, category: string, downloads: int, installed: bool }`; callbacks `load-page(int)`, `search(string)`, `filter-kind(string)`, `open(int)`, `install(int, [int] /* file ids */)`; `DownloadRow { name: string, done: float, error: string }`.
- Grid of 20 cards per page, prev/next; detail view with images, text, files list with checkboxes (none pre-checked when >1). Install = download → `extract_vpks` into a temp dir → `Library::add` with kind (category, else paths) and hero → `set_enabled(true)` → `sync`. Errors shown in the download row, nothing added.
- Library shows "Update available" for GameBanana mods whose newest file `added` > stored `version`, checked once at launch on a background thread (not periodic).

- [ ] **Step 1:** Implement. **Step 2 (verify):** install one real skin, one audio mod, one UI mod from GameBanana; launch Deadlock and confirm they show in game; record RSS after 5 min of paging → README.
- [ ] **Step 3:** commit `feat: GameBanana store and one-click install`.

### Task 14: Share screen and onboarding

**Files:** `ui/share.slint`, `ui/onboarding.slint`, `src/main.rs`.

- Share: "Export" writes `<name>.cursed` (text field for path, default `~/Downloads` / `dirs::download_dir()`), shows the skipped-local-mods count; "Import" takes a path, shows the `ImportPlan` summary, then downloads/toggles with the same pipeline as Task 13 and writes the cfg.
- Onboarding (first launch, no settings file): detect game (Task 2) or ask for path; if `dmm::read` finds mods, offer takeover with the "close DMM first" note; run `gameinfo::apply`.

- [x] **Step 1:** Implement. **Step 2 (verify):** export from the dev machine, wipe app data + `addons/`, import → same mods enabled, same cfg block. **Step 3:** commit `feat: share import/export and onboarding`.

### Task 15: French translation

- [x] **Step 1:** `slint-tr-extractor -o i18n/cursed-apple-mod.pot ui/*.slint`; write `i18n/fr/LC_MESSAGES/cursed-apple-mod.po` (all strings; keep game terms — hero names, "Soul", item names — in English).
- [x] **Step 2 (verify):** `LANG=fr_FR.UTF-8 cargo run` → UI in French; switch to English in settings without restart. **Step 3:** commit `feat: French translation`.

### Task 16: Deadlock font and hero portraits (`src/assets.rs`)

**Interfaces:**
- Consumes: `vpk::read_dir`, `vpk::read_file`, `GamePaths::pak01`.
- Produces: `pub fn fonts(game: &GamePaths) -> Vec<(String, Vec<u8>)>` (`panorama/fonts/*.ttf|otf`); `pub fn register_fonts(game)` registers them with Slint at startup (check the Slint 1.19 API for runtime font registration; if none, write them to `cache/fonts/` and point fontconfig/`FONTCONFIG_FILE` on Linux and `AddFontResourceExW` on Windows, process-private); `pub fn portrait(game, hero: &str) -> Option<slint::Image>`: find the hero card image under `panorama/images/heroes/`; decode only if the `.vtex_c` data block is embedded PNG/JPEG (search for the PNG/JPEG signature); otherwise None and the UI shows the hero name.
- Theme picks the Deadlock heading and body families by name; if absent, falls back to the system serif with no error.

- [x] **Step 1: Failing tests**: `fonts_from_vpk` (test VPK with `panorama/fonts/x.ttf` → 1 entry), `portrait_png_embedded` (bytes with junk + PNG signature + tiny PNG → Some), `portrait_unknown_none`.
- [x] **Step 2:** implement; **Step 3 (verify):** screenshot with the real font and portraits; commit `feat: Deadlock font and portraits from the game files`.
  - Reality check: the fonts are plain files under `game/citadel/panorama/fonts/`, not in the VPKs; `font_files` + `register_fonts` cover them. Portraits are read from `pak01_dir.vpk`, matched on `panorama/images/heroes/` and the hero slug, and only decoded when the `.vtex_c` embeds a PNG/JPEG. Real portraits still need a home-PC screenshot.

### Task 17: Measure, package, release

- [x] **Step 1:** RSS table in README: idle, after 5 min store, after an import; Linux (femtovg and software renderer) and Windows; DMM figure for comparison measured the same way. *(Linux software: 33/26 idle, 33/26 after 5 min store, 34/27 after import; femtovg 109/86. Windows and the DMM figure are not measured yet.)*
- [x] **Step 2:** README (EN + FR short): what it does, install, where files go, how to undo (restore `gameinfo.gi.cursed-backup`, delete app data), licence note on `unrar`.
- [ ] **Step 3:** tag `v0.1.0`, confirm CI release assets download and run on Fedora/CachyOS and Windows; commit `docs: README and RAM numbers`. *(Tag not created yet: waiting for the user's go-ahead, since it publishes release binaries. CI assets and tests on Fedora/CachyOS and Windows are still to do.)*
