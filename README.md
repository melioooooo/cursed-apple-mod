# Cursed Apple's Mods

A light mod manager for **Deadlock**, on Windows and Linux. Native (Rust + Slint), no embedded browser, under 40 MB of RAM in a window (about 39 MB RSS measured on Linux). **Early version.**

**[Download the latest release](https://github.com/melioooooo/cursed-apple-mod/releases/latest)** · [En français](#en-français)

- **Home** — says whether you are ready to play, checks your mods, repairs what broke, starts the game.
- **My mods** — large cards, search, one switch per mod, one skin per hero, updates with one button, add a `.vpk` or archive from your disk.
- **Store** — browse GameBanana skins, interfaces and sounds (with preview), install in one click.
- **FPS** — five levels of our own plus community configs, each explained before you apply it.
- **Share** — save your setup to a small `.cursed` file, or load a friend's and get it as a new profile.
- **Profiles** — keep several setups (enabled mods and their order) and switch from the sidebar.
- **Trash** — removed mods stay 7 days and can be restored.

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

## Profiles, trash, sharing

- **Profiles.** A profile is the list of mods you have on and their order, not a copy of the files. Pick one from *Profile: …* at the bottom of the sidebar, or create, rename or delete one there. Switching applies that profile and updates the game folder; it is refused while Deadlock is running. There is always at least one profile (`Principal`, made from your current mods the first time). A newly installed mod starts off in the other profiles.
- **Trash.** Removing a mod moves it to the trash instead of deleting it. Use **Undo** in the message that follows, or open *Trash* in My mods to restore it (it goes back on in the profiles where it was on). The trash keeps mods for 7 days, then clears them on the next launch.
- **Share.** *Share → Send my config* saves your current profile and FPS setting to a small `.cursed` file (local mods from your PC are not included). *Load a friend's config* picks a `.cursed` file, downloads its mods with progress and a cancel button, and adds it as a new profile named `Config de <file name>`; your existing profiles are untouched and you can switch back at any time.
- **What's new.** After an app update, the first launch shows that version's release notes once (not on a first install, and nothing if offline).

## Keyboard shortcuts

| Key | Action |
|-----|--------|
| `Ctrl+1` … `Ctrl+6` | Home, My mods, Store, FPS, Share, Settings |
| `Ctrl+F` | Focus the search field in Store or My mods |
| `Esc` | Close, in order: What's new, profile menu / confirmation, trash panel, mod sheet |

There is no shortcut for Play.

## 1-click install from GameBanana

The app opens `cursed-apple-mod:` links: it registers itself for them on its first launch (Linux: the menu entry; Windows: your user's registry). A link of GameBanana's 1-click shape, `cursed-apple-mod:https://gamebanana.com/mmdl/<file>,Mod,<mod>`, opens the mod in the Store and installs that file, in the window already open if there is one. GameBanana shows the button once the app is registered as a Deadlock mod manager there.

## What it touches

- `game/citadel/addons/pakNN_dir.vpk` — your enabled mods. Files the app did not place are left alone.
- `game/citadel/gameinfo.gi` — mod loading and your FPS settings, with a copy kept as `gameinfo.gi.cursed-backup`. After taking over from Deadlock Mod Manager, its compatibility pack is switched off there.
- Its own data: `~/.local/share/cursed-apple-mod/` and `~/.cache/cursed-apple-mod/` on Linux, `%APPDATA%\cursed-apple-mod\` and `%LOCALAPPDATA%\cursed-apple-mod\` on Windows. Removed mods wait in `trash/` inside the data folder for 7 days. On the first launch with Deadlock installed, the app imports the hero portraits and the game fonts into `assets/` in its data folder, so they keep working on later launches even before the game folder is checked.

It only talks to GameBanana, to GitHub once per launch to see whether a newer version is out and, after an update, to read its release notes. No account, no telemetry. What the app did and the errors it met go to `cursed-apple-mod.log` in its cache folder (*Settings → Open the log*), kept under ~1 MB; attach it to a bug report.

**Undo everything:** uninstall your mods in the app, then in Steam use *Verify integrity of game files* to get a clean `gameinfo.gi`, and delete the app's two folders. On Linux, also delete `~/.local/share/applications/cursed-apple-mod.desktop` and `~/.local/share/icons/hicolor/scalable/apps/cursed-apple-mod.svg`.

## Build

    cargo run --release

Linux needs the fontconfig and xkbcommon development packages (Fedora: `fontconfig-devel libxkbcommon-devel`; Debian/Ubuntu: `libfontconfig1-dev libxkbcommon-dev`; Arch: `fontconfig libxkbcommon`). The default renderer is software to keep memory low; `SLINT_BACKEND=winit-femtovg` opts into GPU rendering.

## Licences

The app is MIT (see `LICENSE`). It statically links the UnRAR source to read RAR archives:

> UnRAR source code may be used in any software to handle RAR archives without limitations free of charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR compression algorithm, which is proprietary. Distribution of modified UnRAR source code in separate form or as a part of other software is permitted, provided that full text of this paragraph, starting from "UnRAR source code" words, is included in license, or in documentation if license is not available, and in source code comments of resulting package.

Deadlock, its fonts and its hero art belong to Valve. The app reads them from the player's own install, copies them into its own data folder for its own use, and never ships them. Community FPS configs come from [OptimizationLock](https://github.com/Sqooky/OptimizationLock) (GPL-3.0), downloaded from GameBanana when you ask. Not affiliated with Valve or GameBanana.

## En français

Un gestionnaire de mods léger pour **Deadlock**, sous Windows et Linux. Environ 40 Mo de RAM en fenêtre (à peu près 39 Mo RSS mesurés sous Linux). **Première version.**

**[Télécharger la dernière version](https://github.com/melioooooo/cursed-apple-mod/releases/latest)**

**Quitte Deadlock Mod Manager avant le premier lancement.** L'appli peut reprendre ses mods ; ensuite, n'utilise pas les deux sur le même jeu.

- **Windows** (`.exe`) : l'appli n'est pas signée, SmartScreen prévient. Clique sur *Informations complémentaires*, puis *Exécuter quand même*. Cette version n'a pas encore été utilisée par quelqu'un sous Windows : signale ce qui cloche.
- **Linux** : `chmod +x cursed-apple-mod-linux-x86_64` puis `./cursed-apple-mod-linux-x86_64`. L'écoute des sons demande `ffplay`, `mpv` ou `pw-play` ; le sélecteur de fichier utilise `kdialog` ou `zenity`.

**Profils** : un profil retient les mods activés et leur ordre, sans dupliquer les fichiers. Choisis-le en bas de la barre latérale (*Profil : …*) ; tu peux aussi en créer, le renommer ou le supprimer. Changer de profil est refusé pendant que Deadlock tourne. Il y a toujours au moins un profil (« Principal », créé depuis tes mods actuels à la première ouverture).

**Corbeille** : un mod supprimé part à la corbeille, pas à la poubelle. « Annuler » dans le message le remet, ou ouvre *Corbeille* dans Mes mods pour le restaurer (dans les profils où il était actif). La corbeille garde les mods 7 jours.

**Partage** : *Partage → Envoyer ma config* enregistre tes mods GameBanana et ton réglage FPS dans un petit fichier `.cursed` (les mods locaux ne sont pas inclus). *Charger la config d'un pote* télécharge les mods avec une barre de progression et un bouton annuler, puis l'ajoute comme nouveau profil « Config de <nom du fichier> » et bascule dessus ; tes profils restent intacts.

**Raccourcis clavier** : `Ctrl+1`…`Ctrl+6` pour Accueil, Mes mods, Boutique, FPS, Partage, Réglages ; `Ctrl+F` pour aller à la recherche (Boutique, Mes mods) ; `Échap` ferme « Quoi de neuf », le menu des profils ou une confirmation, la corbeille, puis la fiche d'un mod. Aucun raccourci pour Jouer.

**Quoi de neuf** : après une mise à jour de l'appli, le premier lancement affiche une fois les notes de version (rien au tout premier lancement ni hors ligne).

**Images et polices** : au premier lancement avec Deadlock installé, l'appli importe automatiquement les portraits des héros et les polices du jeu dans son dossier de données (`assets/`) ; rien n'est livré avec l'appli.

**Tout annuler :** désinstalle les mods dans l'appli, lance *Vérifier l'intégrité des fichiers du jeu* dans Steam, puis supprime les deux dossiers de l'appli (voir plus haut), y compris `trash/` dans le dossier de données.
