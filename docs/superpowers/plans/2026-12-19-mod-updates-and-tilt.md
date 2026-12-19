# Mod Update Prompt and Tilted Cards Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task.

**Goal:** Tell the player at launch which mods need an update, with one button to update them; make Play and the sidebar tabs move like Deadlock's tilted cards.

**Architecture:** Rust keeps the update state in `app.store.updates` and fills a list model shown by a new Slint panel. Tilted labels are SVG text images made in Rust behind a Slint global callback; one Slint `Timer` in the sidebar steps the poses.

**Tech Stack:** Rust 2024, Slint 1.19.1 (software renderer), gettext `.po` bundled translations.

**Spec:** docs/superpowers/specs/2026-12-19-mod-updates-and-tilt-design.md

## Global Constraints

- No new crate. No version bump, tag, push or release.
- Every `@tr` text in English with a French entry in `i18n/fr/LC_MESSAGES/cursed-apple-mod.po` (a test checks it). French: "mods", "Boutique", tutoiement-free short sentences like the existing entries.
- Only the hovered Play or sidebar tab is animated; nothing moves at rest. The page background does not change.
- Flat look: no rounded corners, glow, blur, pulsing dot. Colours from `Theme`.
- Builds: one cargo at a time, `nice -n 19 cargo ... -j 3` (4 cores, 7 GB RAM).
- Never touch the real game or the real app data: run the app only with temporary `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `XDG_CONFIG_HOME` and `CURSED_GAME_DIR` set to a fake game folder.
- Before each commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` all clean.
- Commit messages end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Review Focus

- Launch offline: a notice, no panel, no crash (Task 1).
- A mod deleted from GameBanana: the other mods are still checked, no notice (Task 1).
- The player removes or updates a listed mod before clicking: its row goes; an empty list closes the panel (Task 1).
- A translated label with `&` or `<` in it: the SVG stays valid (Task 2).
- Short window (860x480) and folded sidebar: no label or card cut off or over a neighbour's text (Task 2).

---

### Task 1: Launch update prompt

**Files:**
- Create: `ui/updates.slint`
- Modify: `src/store.rs` (`check_updates`), `src/main.rs` (where `updates_auto` is computed), `ui/app.slint`, `i18n/fr/LC_MESSAGES/cursed-apple-mod.po`
- Test: `src/store.rs` tests module

**Interfaces:**
- Consumes: `gamebanana::profile(id: u64) -> GbResult<ModProfile>`, `update_need`, existing window callbacks `update-all()`, `update-mod(string)` (library mod id; opens the page for a `Choose` mod), `root.say(code, arg)`, `ActionButton`, `SmoothFlick`.
- Produces: Slint `export struct UpdateRow { id: string, name: string, choose: bool }`, `export component UpdatePrompt` with `rows`, `busy` (game running) and callbacks `update-all`, `choose(string)`, `later`; window properties `update-rows: [UpdateRow]`, `updates-open: bool`.

- [ ] **Step 1: Failing test** for a pure function
  `fn check_mods(mods: &[(u64, Vec<u64>)], profile: impl Fn(u64) -> Option<ModProfile> + Sync) -> (HashMap<u64, (ModProfile, UpdateNeed)>, usize)`; the `usize` counts the mods whose profile could not be read. Assert: with mods 1 (installed file gone, one file on the page), 2 (installed file gone, two files) and 3 (profile `None`), the map has 1 as `Auto` and 2 as `Choose`, and failed is 1; with every profile `None`, the map is empty and failed equals `mods.len()`; with no mods, `(empty, 0)`.
- [ ] **Step 2:** Run it, see it fail to compile.
- [ ] **Step 3: Implement** with at most 4 `std::thread::scope` workers (a list of 50 mods must not take 15 s). Mods with no file ids are left out before any request. `check_updates` uses it, then on the UI thread: store `updates`, refresh the library, and
  - map not empty: `set_updates_open(true)`;
  - every checked mod failed (and at least one was checked): notice code `updates-unchecked`, error style, only if no notice is showing. Text: "Could not check your mods for updates. Are you online?";
  - some failed: one `log::line` with the count.
- [ ] **Step 4:** Where `updates_auto` / `updates_choose` are computed, also fill `update-rows` (automatic ones first, then by name). When the list is empty, set `updates-open` to false.
- [ ] **Step 5: Panel** in `ui/updates.slint`, built like the trash panel of `ui/app.slint` (dark veil, `Theme.char` box, `min(460px, root.width - 80px)` wide, scrolling list at most 300px and never taller than the window allows). Title "Updates for your mods"; a line "{n} mod has a new version." | "{n} mods have a new version."; rows of 46px with the name elided, and for `choose` rows an `ActionButton` "Choose"; then "Later" and the primary "Update all". "Update all" is shown only when at least one row is automatic, and inactive while the game runs, with the line "Close Deadlock to update your mods." A click on the veil does nothing (no accidental dismissal).
- [ ] **Step 6: Wire** in `ui/app.slint`: shown when `updates-open && !first-run && whats-new == "" && !detail-open`. "Update all" closes it and calls `update-all()`; "Choose" closes it and calls `update-mod(id)`; "Later" closes it. Escape closes it, after "What's new" in the existing order. Give focus back with `keys.focus()` as the other panels do. Make sure automatic updates really start from any page (the download dock must appear).
- [ ] **Step 7:** French entries. Full checks. Then run the debug app against a temporary profile whose `library.json` holds two real GameBanana Deadlock mods with a wrong file id (one page with a single file, one with several), capture with `CURSED_SNAPSHOT` at 1200x680 and 860x480 and LOOK at both pictures. Put the picture paths in the report.
- [ ] **Step 8: Commit** `feat: say at launch which mods need an update`.

### Task 2: Deadlock-style tilted Play and tabs

**Files:**
- Create: `src/label.rs`
- Modify: `src/main.rs` (module, callback), `ui/widgets.slint`, `ui/sidebar.slint`, `ui/app.slint` (export the global)
- Test: `src/label.rs`

**Interfaces:**
- Produces: `pub fn svg(text: &str, size: f32, angle: f32, width: f32, height: f32) -> String`; Slint `export global Labels { pure callback tilted(string, length, float, length, length) -> image; }` set in Rust with a small cache keyed by its arguments; Slint component `TiltLabel`.

- [ ] **Step 1: Failing tests** for `svg`: the result holds `width`/`height` as given, `rotate(-3` for angle -3.0, and `font-family="Reaver`; text `A & <B>` comes out as `A &amp; &lt;B&gt;`; numbers use a dot whatever the locale.
- [ ] **Step 2:** Run, see them fail.
- [ ] **Step 3: Implement** `svg`: white `<text>`, weight 900, font-family `Reaver, sans-serif`, vertically centred, rotated around the centre of the box. Load with `slint::Image::load_from_svg_data`; on an error fall back to an empty image and one log line. Slint colours it with `colorize`. Check that the text really uses the fonts registered in `assets::load_fonts` (Slint resolves SVG text through its shared collection), and that a label made before the fonts were loaded is not kept in the cache: clear it when fonts are loaded.
> **Change from the user (2026-12-19), wins over anything below:** the pose steps run ONLY on the element under the pointer (Play or one tab). At rest, Play and the active tab hold one still tilted pose and idle tabs are flat; the timer is stopped when nothing is hovered.

- [ ] **Step 4: Poses.** In `Sidebar`, one `Timer` of 550ms steps `pose` through 0..3 (`running` only when the game does not run). Angles, in degrees: tabs `[-3, 1.6, -1.8, 2.6]`, Play `[-4, 2, -2.6, 3.2]`. NO `animate` on angle, position or label: hard cuts, as measured on the game. A tab gets its first pose at once when it becomes active or hovered; tabs use `pose + index` so that two of them never move in step.
- [ ] **Step 5: Cards.** Active and hovered tabs, and Play while `can-play`, draw `Tilt` plus the rotated label at the same angle; the icon stays upright and shifts in y to follow the slope. Drop the old hover slide of the row and the "straight on hover" angle of Play; keep the colour changes and icon press effect. Idle tabs stay flat and plain. Keep the card inside its row and the label inside the card, badge readable, at full and `tight` heights, sidebar open and folded (a folded sidebar shows no label). The text must stay available to screen readers (`accessible-label`).
- [ ] **Step 6:** Full checks. Then capture the debug app (temporary profile, fake game folder so that Play is active) at 1200x680, 860x480 and 1200x480: several moments apart by 550ms, so that at least three poses show, plus a hovered tab if the capture aids allow it. LOOK at the pictures: text centred on the card, same angle, nothing cut. Put the paths in the report. Measure idle CPU over 20 s with the animation running and report it.
- [ ] **Step 7: Commit** `feat: Play and the sidebar tabs move like Deadlock's cards`.

### Task 3: Warn when Deadlock is newer than the last tested build

**Files:**
- Create: `compat.json`, `src/compat.rs`
- Modify: `src/config.rs` (Settings), `src/health.rs`, `src/main.rs`, `ui/app.slint`, `ui/home.slint`, `ui/settings.slint`, `i18n/fr/LC_MESSAGES/cursed-apple-mod.po`, `README.md`
- Test: `src/compat.rs`, `src/config.rs`

**Interfaces:**
- Consumes: `game::steam_state(&GamePaths) -> Option<_>` (`build: String`), `gamebanana::agent()`, the existing `play(bool)` and `play-vanilla` callbacks.
- Produces: `compat::parse(text: &str) -> Option<u64>`; `compat::untested(installed: &str, tested: Option<u64>) -> bool`; `compat::fetch() -> Option<u64>`; `Settings.tested_build: Option<u64>` and `Settings.warned_build: Option<String>`, both `#[serde(default)]`; `health::Code::GameUntested`, id `game-untested`, not blocking.

- [ ] **Step 1: Failing tests.** `parse("{\"tested_build\": 27334807}")` is `Some(27334807)`; an HTML page, an empty text and `{}` give `None`; unknown extra fields are accepted. `untested("27334808", Some(27334807))` is true; equal or older is false; `None` tested is false; an installed build that is not a number is false. An old `settings.json` without the new fields still loads.
- [ ] **Step 2:** Run, see them fail.
- [ ] **Step 3: Implement** `src/compat.rs`. `fetch` reads `https://raw.githubusercontent.com/melioooooo/cursed-apple-mod/master/compat.json` (env `CURSED_COMPAT_URL` overrides it, for tests), off the UI thread, at launch and in the existing 6-hourly app update check. A value read is saved in `Settings.tested_build`; a failure keeps the saved one, with one log line.
- [ ] **Step 4: Home.** `game-untested` is listed with the other warnings whenever the installed build is untested; refresh the Home checks when a fetched value changes the answer. Text: "Deadlock was updated and this version of the app has not been checked with it yet. Mods may cause problems: we advise playing without mods until the next release." Keep the existing `game-updated` notice.
- [ ] **Step 5: Play.** When Play is pressed with at least one mod on, read the installed build again (Steam may have updated since launch). Untested and different from `warned_build`: open a panel (same look as the other panels) instead of starting. Title "Deadlock was just updated", the text above, buttons "Play without mods" (primary, same path as `play-vanilla`) and "Play with my mods" (same path as Play). Both save `warned_build`; Escape closes it without starting or saving. Every way of starting the game with mods goes through this check, including "Play anyway".
- [ ] **Step 6: Settings** shows the installed build next to the version ("Deadlock build {}"), so the user knows the number to put in `compat.json`. README: a short "After a Deadlock update" note for the maintainer: play a match with mods, then edit `compat.json` on master.
- [ ] **Step 7:** `compat.json` starts at `{"tested_build": 27334807}`, the build already used in the tests; the user confirms the real one before release. French entries. Full checks. Captures with a fake game folder whose `appmanifest_1422450.acf` has a higher build and a local `CURSED_COMPAT_URL`: Home warning, Play panel at 1200x680 and 860x480. LOOK at them. NEVER press a button that starts Steam.
- [ ] **Step 8: Commit** `feat: warn when Deadlock is newer than the last tested build`.

### Task 4: One tilted title block on every page

**Files:**
- Modify: `ui/widgets.slint` (`TornTag`, `PageTitle`), `ui/home.slint`, `ui/library.slint`, `ui/store.slint`; check `ui/cfg.slint`, `ui/share.slint`, `ui/settings.slint`
- Test: captures

**Interfaces:**
- Consumes: `Tilt`, and `TiltLabel` from Task 2.
- Produces: `export component TitleTag` (`text`, `font-size`, `paint`, `ink`) replacing `TornTag`, which is deleted with every use.

- [ ] **Step 1:** `TitleTag`: a `Tilt` with four straight edges and the label turned at the same angle, one still angle of -2.5 degrees (as the old tag), cream with black text by default. No torn edge, no timer, no hover, no `animate`. Text stays available to screen readers.
- [ ] **Step 2:** Use it for the title of all six pages: Home (its state, 46px), My mods ("All my mods", or the hero's name when the game's own name art is missing; the name art itself stays), Store ("The counter" with its subtitle, in `Theme.char` with cream text since it sits on cream paper; its square border goes), FPS, Share, Settings. Same size on all pages except Home.
- [ ] **Step 3:** The title must shrink or elide rather than leave the page: longest French and English titles at 860x480 and 1200x680, sidebar open.
- [ ] **Step 4:** Full checks. Capture all six pages at 1200x680 in French, plus My mods, Store and Home at 860x480. LOOK at them: straight edges, text and block at the same angle, text centred, nothing cut or overlapping. Paths in the report.
- [ ] **Step 5: Commit** `feat: the same tilted title block on every page`.

### Task 5: A living Home page

**Files:**
- Create: `src/news.rs`, `ui/news.slint`
- Modify: `src/main.rs`, `src/store.rs` (only to reuse its card and thumbnail code), `ui/home.slint`, `ui/app.slint`, `i18n/fr/LC_MESSAGES/cursed-apple-mod.po`
- Test: `src/news.rs`

**Interfaces:**
- Consumes: `TitleTag` (Task 4), `Snap`/`PicTile`, `gamebanana::agent()`, `gamebanana::list(1, Sort::Latest, None, false)`, `images::decode_bounded`/`thumb`, `update::notes`, `open_url`, `store::open(ui, app, mod_id)`, `config::write_atomic`.
- Produces: `news::Item { title: String, url: String, date: i64, image: Option<String>, excerpt: String }` (serde); `news::parse(text: &str) -> Vec<Item>`; `news::fetch() -> Option<Vec<Item>>`; `news::load(cache: &Path)` / `news::save(cache: &Path, items: &[Item])`.

- [ ] **Step 1: Failing tests** for `parse`, on a short fixture shaped like the real answer (`appnews.newsitems[]` with `title`, `url`, `date`, `feedname`, `contents`): only `feedname == "steam_community_announcements"` is kept, newest first, three at most; `[img]{STEAM_CLAN_LOC_IMAGE}/45164767/a.png[/img]` gives the image `https://clan.fastly.steamstatic.com/images/45164767/a.png` (`{STEAM_CLAN_IMAGE}` too); the excerpt has no BBCode tag, placeholder or line break and is at most 160 characters, cut on a character boundary; items whose `url` is not `https://` on `steamstore-a.akamaihd.net`, `store.steampowered.com` or `steamcommunity.com` are dropped; HTML, empty text or missing fields give an empty list, never a panic. `save` then `load` returns the same items; a damaged cache file loads as empty.
- [ ] **Step 2:** Run, see them fail.
- [ ] **Step 3: Implement** `src/news.rs`. Address: `https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1422450&count=5&feeds=steam_community_announcements` (env `CURSED_NEWS_URL` overrides it). Off the UI thread, once per launch and with the 6-hourly check. Show the cached news first, then the fresh ones. A failure keeps the cache, with one log line. The picture (they can be 2.4 MB PNGs) is read with a size cap, decoded bounded to its display size, and the full-size buffer freed at once.
- [ ] **Step 4: Page.** `ui/news.slint` holds the news blocks; `ui/home.slint` the order given in the spec. Section headings look like today's "Your loadout". The two news columns stack when the page is narrower than 760px; the page scrolls (it already does). Dates as day/month in the player's language order ("30/11" in French, "11/30" in English). "Just released" loads its thumbnails only when Home is shown, and frees them when the player leaves. Blocks without content take no room: no loading text and no jumping spinner.
- [ ] **Step 5: App notes.** Notes of the installed version: first three lines in the column, "Read all" opens the existing panel. Offline or no release yet for this version: the block is hidden. Opening it this way must not change `last_seen`.
- [ ] **Step 6:** French: "Du neuf dans Deadlock", "Du neuf dans l'appli", "Tout lire", "Ton loadout" (keep the existing entry if there is one), "Fraîchement sortis", "Voir la Boutique". Full checks.
- [ ] **Step 7:** Capture Home at 1200x680, 860x480 and 1920x1040 in French: with active mods, with none, offline with a cache, offline without a cache; and scrolled to the bottom. LOOK at them. Measure RSS on Home 20 s after launch with a release build, before and after, nothing else running; over 50 MB, report it.
- [ ] **Step 8: Commit** `feat: Home shows Deadlock news, app notes and new mods`.

> **Tasks 6 to 13** fix the audit of 2026-12-19, kept out of git at `.superpowers/AUDIT-2026-12-19.md` (ids C1, A1... below). Read the named entries, confirm each against today's code before changing anything, and report any that no longer holds. Order: 2, 4, 5, 3, then 6 to 13.

### Task 6: Placing mods in the game safely and only when needed (C1, C2, C3)

**Files:** `src/library.rs`, `src/gameinfo.rs`, `src/cfg.rs`, `src/config.rs`, `src/game.rs`, `src/health.rs`, `src/main.rs`, `src/store.rs`

**Interfaces:** Produces `config::write_game_file(path: &Path, text: &str, build: Option<&str>) -> io::Result<()>` (temporary file beside it, fsync, rename), used by both writers of `gameinfo.gi`.

- [ ] Failing tests first: a copy that fails at the third mod leaves no truncated or unknown `pakNN`, and the next `sync` repairs everything; a stop between placing and saving leaves nothing orphaned; a `sync` with nothing to change touches no file (same inode and mtime); switching one mod off removes or moves only what must change, and load order stays right; foreign paks are never touched; a failed `gameinfo.gi` write leaves the old file whole.
- [ ] `sync`: record the planned slots before placing, copy to a `.tmp` name then rename, compare with what is already there, clean our own leftovers at launch.
- [ ] `gameinfo.gi`: one writer; the backup is refreshed when the Steam build changes, and only from a file that does not hold our lines.
- [ ] Mod updates check that the game is closed before downloading. One answer of `game::running()` is reused within one action.
- [ ] Copies that take long (another disk) run off the UI thread with a visible state; hard links stay immediate. If this needs a wide rewrite of `App`, do the incremental `sync` only and report it.
- [ ] Commit `fix: place mods safely, and only the ones that changed`.

### Task 7: Never lose a mod (C5, C6, C7, C8, C9)

**Files:** `src/library.rs`, `src/dmm.rs`, `src/main.rs`, `ui/app.slint`, `.po`

- [ ] Failing tests first: add A, remove A, add B, then restoring A works and removing B keeps A in the trash; an error while removing, adding, restoring or adopting leaves either the old state or the new one, never a half; an interrupted update (`store/<id>.old`) is recovered at launch.
- [ ] `local-N` ids skip the ones in the trash; a trash entry is never overwritten.
- [ ] Unreadable `library.json` with a readable `.bak`: a panel offers "Restore my last list" or "Start empty"; without one, the list is rebuilt from `store/`, and our old paks leave `addons/`.
- [ ] Sweep at launch: `cache/downloads`, `cache/import`, `.new`, `.part`, `.tmp`, only ours, never while a download runs.
- [ ] Commit `fix: removed, restored and interrupted mods are never lost`.

### Task 8: Ask before applying what comes from someone else

The full text is kept with the audit, out of git, until it is done. In short: a shared file or a link shows what it contains, and nothing is applied before the player agrees.

### Task 9: First launch, offline and wording (A3, A4, A6, A7, A8, A10, C10, C12, C13)

- [ ] "Browse" beside the game folder in onboarding and Settings (kdialog or zenity `--directory`, PowerShell folder dialog), with the usual Steam path as a hint.
- [ ] Offline: the sheet of an installed mod shows its name, picture and controls from the library, and "GameBanana cannot be reached" instead of the raw error; the Store shows one clear message, not the "nothing on the counter" one. The offline notice leaves by itself after a few seconds.
- [ ] System errors shown to the player get a sentence in their language; the raw detail goes to the log.
- [ ] FPS levels translated; the button says "Apply", and "Applied" once done; "12 active" with real plurals; tooltips on icon-only filters; jargon replaced by plain words.
- [ ] App updater: only GitHub hosts, `CURSED_UPDATE_API` in debug builds only, a failed Windows update is reported at the next launch. Windows opens links without `cmd`. The zenity filter follows its documented syntax.
- [ ] Commit `fix: clearer first launch, offline pages and messages`.

### Task 10: One design system (audit section 2)

**Files:** all of `ui/`, `docs/DESIGN.md` (new, one page)

- [ ] `Theme`: the spacing scale, text scale, three durations, one easing, one scrim and the tilt angles of audit 2.6; every literal outside it moves to the nearest step. Page titles follow Task 4.
- [ ] Merge: one `Chip`, one `Message`, one `Panel`, one `Modal` (scrim, Escape), used everywhere the audit lists. Delete `Glass`, `TileCard`, the ten aliases and every unused token.
- [ ] States written once for buttons, chips and switches: hover, pressed, disabled, focus.
- [ ] FPS, Share, Settings and onboarding move to the tilted look; no rounded card, bounce or pulse is left. The failing contrasts of audit 2.5 reach 4.5:1.
- [ ] Captures of every page, panel and onboarding step before and after; LOOK at them. Commit `refactor: one design system for the whole app`.

### Task 11: Responsive everywhere (A1, A2)

**Files:** all of `ui/`, `tools/shots.sh` (new)

- [ ] `tools/shots.sh`: builds test profiles (0, 3 and 60 mods over 7 types, long names) and captures every page, panel, sheet and onboarding step at 860x480, 910x512, 1200x680, 1366x768, 1600x900, 1920x1040 and 2560x1400, French and English, sidebar open and folded. Temporary profiles, fake game folder.
- [ ] My mods: drop the type count row (the filters below say the same, with the counts moved into them); filters wrap; search, "Add from my PC" and every switch stay inside at all sizes; at 910x512 at least three mods show; hero names never overlap.
- [ ] Every page: no element wider than its page, no bar covering content (FPS bar, notices, download dock), scrolling wherever content is taller. Short windows spend their height on content, not on headings.
- [ ] Large windows: more columns and larger pictures up to a sensible line length, no lone column in an empty page.
- [ ] Mod sheet: with many files, "Type of mod" keeps its height and everything can be scrolled to. Sidebar: Play and "No mods" whole at 860x480.
- [ ] Resizing a running window through these sizes leaves nothing stale. LOOK at the captures, list them all in the report. Commit `feat: every page adapts to its window`.

### Task 12: Keyboard and screen reader (A5)

- [ ] Tab and Shift+Tab reach every control in reading order, Enter and Space press it, arrows move inside lists and grids, the focus ring shows for the keyboard only. Panels keep the focus inside and give it back.
- [ ] Role, name and state on every control. "Reduce motion" in Settings: cards hold one pose, fades are off.
- [ ] Commit `feat: the whole app works from the keyboard`.

### Task 13: Upkeep (audit 3.3 and batch 8)

- [ ] Window size and place remembered, and brought back on screen when the display changed.
- [ ] `src/main.rs` `wire()` split into one function per page and `src/store.rs` into page, sheet and downloads: code moved, not changed.
- [ ] `SECURITY.md`, `rust-toolchain.toml`, a `cargo audit` CI job. README, `docs/STATUS.md` and the handoff updated, including the user's checklist for real Windows and the real game.
- [ ] RSS measured on a release build against v0.3.2, Home, My mods and Store.
- [ ] Commit `chore: upkeep after the audit`.
