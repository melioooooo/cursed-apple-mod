# Cursed Apple's Mods

A light mod manager for **Deadlock**, on Windows and Linux. Native (Rust + Slint), no embedded browser, about 40 MB of RAM in a window. **Early version.**

**[Download the latest release](https://github.com/melioooooo/cursed-apple-mod/releases/latest)** · [En français](#en-français)

- **Home** — says whether you are ready to play, checks your mods, repairs what broke, starts the game.
- **My mods** — large cards, one switch per mod, one skin per hero, updates, add a `.vpk` or archive from your disk.
- **Store** — browse GameBanana skins, interfaces and sounds (with preview), install in one click.
- **FPS** — five levels of our own plus community configs, each explained before you apply it.
- **Share** — one small `.cursed` file; a friend imports it and gets the same mods and settings.

English and French.

## Install

| System | File |
|--------|------|
| Windows | `cursed-apple-mod-windows-x86_64.exe` |
| Linux | `cursed-apple-mod-linux-x86_64` |

**Quit Deadlock Mod Manager before the first launch.** The app can take over its mods; after that, do not use both on the same game.

- **Windows:** the app is not signed, so SmartScreen warns you. Click *More info*, then *Run anyway*. This version has been built and tested automatically on Windows but not yet used there by a person: report what looks wrong.
- **Linux:** make it executable, then run it:

      chmod +x cursed-apple-mod-linux-x86_64
      ./cursed-apple-mod-linux-x86_64

  Runs on any x86_64 distro with glibc 2.35 or newer (Debian 12, Ubuntu 22.04, Fedora, Arch/CachyOS, SteamOS…), X11 or Wayland. Steam can be native, Flatpak or Snap. Listening to sound previews needs `ffplay`, `mpv` or `pw-play`; the file picker uses `kdialog` or `zenity`. After the first launch the app appears in your applications menu; if you move the binary, launch it once from its new place to update the entry.

## 1-click install from GameBanana

The app opens `cursed-apple-mod:` links: it registers itself for them on its first launch (Linux: the menu entry; Windows: your user's registry). A link of GameBanana's 1-click shape, `cursed-apple-mod:https://gamebanana.com/mmdl/<file>,Mod,<mod>`, opens the mod in the Store and installs that file, in the window already open if there is one. GameBanana shows the button once the app is registered as a Deadlock mod manager there.

## What it touches

- `game/citadel/addons/pakNN_dir.vpk` — your enabled mods. Files the app did not place are left alone.
- `game/citadel/gameinfo.gi` — mod loading and your FPS settings, with a copy kept as `gameinfo.gi.cursed-backup`. After taking over from Deadlock Mod Manager, its compatibility pack is switched off there.
- Its own data: `~/.local/share/cursed-apple-mod/` and `~/.cache/cursed-apple-mod/` on Linux, `%APPDATA%\cursed-apple-mod\` and `%LOCALAPPDATA%\cursed-apple-mod\` on Windows.

It only talks to GameBanana, and to GitHub once per launch to see whether a newer version is out. No account, no telemetry. What the app did and the errors it met go to `cursed-apple-mod.log` in its cache folder (*Settings → Open the log*), kept under ~1 MB; attach it to a bug report.

**Undo everything:** uninstall your mods in the app, then in Steam use *Verify integrity of game files* to get a clean `gameinfo.gi`, and delete the app's two folders. On Linux, also delete `~/.local/share/applications/cursed-apple-mod.desktop` and `~/.local/share/icons/hicolor/scalable/apps/cursed-apple-mod.svg`.

## Build

    cargo run --release

Linux needs the fontconfig and xkbcommon development packages (Fedora: `fontconfig-devel libxkbcommon-devel`; Debian/Ubuntu: `libfontconfig1-dev libxkbcommon-dev`; Arch: `fontconfig libxkbcommon`).

## Licences

The app is MIT (see `LICENSE`). It statically links the UnRAR source to read RAR archives:

> UnRAR source code may be used in any software to handle RAR archives without limitations free of charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR compression algorithm, which is proprietary. Distribution of modified UnRAR source code in separate form or as a part of other software is permitted, provided that full text of this paragraph, starting from "UnRAR source code" words, is included in license, or in documentation if license is not available, and in source code comments of resulting package.

Deadlock, its fonts and its hero art belong to Valve. The app reads them from the player's own install and never ships them. Community FPS configs come from [OptimizationLock](https://github.com/Sqooky/OptimizationLock) (GPL-3.0), downloaded from GameBanana when you ask. Not affiliated with Valve or GameBanana.

## En français

Un gestionnaire de mods léger pour **Deadlock**, sous Windows et Linux. Environ 40 Mo de RAM en fenêtre. **Première version.**

**[Télécharger la dernière version](https://github.com/melioooooo/cursed-apple-mod/releases/latest)**

**Quitte Deadlock Mod Manager avant le premier lancement.** L'appli peut reprendre ses mods ; ensuite, n'utilise pas les deux sur le même jeu.

- **Windows** (`.exe`) : l'appli n'est pas signée, SmartScreen prévient. Clique sur *Informations complémentaires*, puis *Exécuter quand même*. Cette version n'a pas encore été utilisée par quelqu'un sous Windows : signale ce qui cloche.
- **Linux** : `chmod +x cursed-apple-mod-linux-x86_64` puis `./cursed-apple-mod-linux-x86_64`. L'écoute des sons demande `ffplay`, `mpv` ou `pw-play`.

**Tout annuler :** désinstalle les mods dans l'appli, lance *Vérifier l'intégrité des fichiers du jeu* dans Steam, puis supprime les deux dossiers de l'appli (voir plus haut).
