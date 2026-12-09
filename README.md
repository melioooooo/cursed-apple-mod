# Cursed Apple's Mods

Native mod manager for **Deadlock**. 100% Rust + Slint, one binary per platform, no WebView. MIT licensed. Never ships Valve files.

- **Store** — browse and search GameBanana, install a mod with one click (VPK, ZIP, 7z and RAR archives).
- **Library** — every installed mod in one list, grouped by hero for skins, with enable switches, ordering, conflicts and updates.
- **Cfg** — FPS presets written straight into `gameinfo.gi` (no launch options), plus custom convars.
- **Share** — a portable `.cursed` file with your mods and FPS settings; a friend imports it and the app re-downloads the same mods.
- **Settings** — Deadlock folder, language (English / French), data and cache paths.

## Install

Download the asset for your platform from the [releases](../../releases) page and run it.

| Platform | Asset |
|----------|-------|
| Linux x86_64 | `cursed-apple-mod-linux-x86_64` |
| Windows x86_64 | `cursed-apple-mod-windows-x86_64.exe` |

Nothing to install: the binary is self-contained. On first launch it looks for Deadlock through Steam, asks for the folder if that fails, and offers to take over mods already installed by Deadlock Mod Manager (quit DMM first).

## Build

    cargo run --release

Linux needs fontconfig and xkbcommon dev packages (Fedora: `fontconfig-devel libxkbcommon-devel wayland-devel`; Debian/Ubuntu: `libfontconfig1-dev libxkbcommon-dev`).

The default renderer is software (low RAM). GPU option: `SLINT_BACKEND=winit-femtovg ./cursed-apple-mod` (any `SLINT_BACKEND` value overrides the default).

## Where files go

| What | Linux | Windows |
|------|-------|---------|
| Settings, library, mod store | `~/.local/share/cursed-apple-mod/` | `%APPDATA%\cursed-apple-mod\` |
| Cache (API replies, thumbnails) | `~/.cache/cursed-apple-mod/` | `%LOCALAPPDATA%\cursed-apple-mod\` |

In the Deadlock folder, the app only touches two places:

- `game/citadel/addons/pakNN_dir.vpk` — mods are copied into the lowest free slots (`pak01`…`pak99`). Only slots the app placed are removed again.
- `game/citadel/gameinfo.gi` — the `ConVars` block is rewritten at every launch. The first write keeps a copy at `gameinfo.gi.cursed-backup`.

Two mods that touch the same file conflict; the mod in the lower `pakNN` slot wins. For skins, one skin per hero is active (the lower slot wins). Disable a mod in the Library to hand the file back to the other one.

Local mods (your own VPKs) stay on your disk and are never included in a share file.

## Undo everything

1. In the Library, uninstall your mods (or disable them) — the app removes only the `pakNN` files it placed.
2. To restore the game file, replace `game/citadel/gameinfo.gi` with `game/citadel/gameinfo.gi.cursed-backup`.
3. To forget the app entirely, delete its data folder (see the table above) and its cache folder.

The app never edits a VPK, never ships a Valve file, and never writes outside the folders above.

## RAM (release build)

| Platform | Renderer | State | RSS | PSS |
|----------|----------|-------|-----|-----|
| Linux | software (default) | idle, Library | 33 MB | 26 MB |
| Linux | software (default) | Store open, 5 min | 33 MB | 26 MB |
| Linux | software (default) | after a 0.5 MB import | 34 MB | 27 MB |
| Linux | femtovg (`SLINT_BACKEND=winit-femtovg`) | idle, Library | 109 MB | 86 MB |
| Windows | software (default) | idle | not measured | — |

Target: under ~50 MB. Measured via `/proc/<pid>/smaps_rollup` on Fedora (X11, desktop session), 4–5 s after launch; the import line peaks at 35 MB. Store thumbnails are decoded on demand and held in a small cache, so browsing does not grow memory without bound. The GPU renderer is much heavier here (drivers included), which is why software is the default. The DMM comparison was not measured (DMM is not installed on the test machine).

## Licences

The app is MIT (see `LICENSE`). It statically links the UnRAR source to read RAR archives:

> UnRAR source code may be used in any software to handle RAR archives without limitations free of charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR compression algorithm, which is proprietary. Distribution of modified UnRAR source code in separate form or as a part of other software is permitted, provided that full text of this paragraph, starting from "UnRAR source code" words, is included in license, or in documentation if license is not available, and in source code comments of resulting package.

Deadlock, its fonts and its hero art belong to Valve. The app reads them from the player's own install at runtime and never bundles them.

---

## En français

Gestionnaire de mods natif pour **Deadlock**. 100 % Rust + Slint, un binaire par plateforme, pas de WebView. Licence MIT. Ne fournit aucun fichier Valve.

- **Boutique** : parcourir et chercher sur GameBanana, installer en un clic (VPK, ZIP, 7z, RAR).
- **Bibliothèque** : tous les mods installés, groupés par héros pour les skins, avec activation, ordre, conflits et mises à jour.
- **Cfg** : crans FPS écrits dans `gameinfo.gi` (aucune option de lancement), plus des convars perso.
- **Partage** : un fichier `.cursed` portable avec tes mods et tes réglages FPS ; ton ami l'importe et l'appli retélécharge les mêmes mods.
- **Réglages** : dossier Deadlock, langue (français / anglais), chemins des données et du cache.

Au premier lancement, l'appli trouve Deadlock via Steam, demande le dossier si besoin, et propose de reprendre les mods déjà installés par Deadlock Mod Manager (quitte DMM d'abord).

Fichiers de l'appli : `~/.local/share/cursed-apple-mod/` (réglages, bibliothèque, mods) et `~/.cache/cursed-apple-mod/` (cache) sous Linux ; `%APPDATA%\cursed-apple-mod\` et `%LOCALAPPDATA%\cursed-apple-mod\` sous Windows. Dans le jeu, seuls `game/citadel/addons/pakNN_dir.vpk` et le bloc `ConVars` de `game/citadel/gameinfo.gi` sont touchés ; une copie `gameinfo.gi.cursed-backup` est gardée au premier passage. En cas de conflit, le mod du slot `pakNN` le plus bas gagne.

Pour tout annuler : désinstaller les mods depuis la Bibliothèque, restaurer `gameinfo.gi.cursed-backup`, puis supprimer les dossiers de données et de cache. L'appli ne modifie jamais un VPK et ne fournit aucun fichier Valve ; les polices et les portraits sont lus dans l'installation du joueur.

Licence MIT (`LICENSE`), avec le code source UnRAR lié statiquement pour les archives RAR (voir la clause ci-dessus).
