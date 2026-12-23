# Cursed Apple's Mods

A light mod manager for **Deadlock**, on Windows and Linux. Native (Rust + Slint), no embedded browser, about 40 MB of RAM in a window (32–39 MB RSS measured on Linux for Home, My mods and Store, about 50 with the Store full screen). **Early version.**

**[Download the latest release](https://github.com/melioooooo/cursed-apple-mod/releases/latest)** · [En français](#en-français)

- **Home** — says whether you are ready to play, checks your mods, repairs what broke, starts the game.
- **My mods** — large cards, search, one switch per mod, one skin per hero, updates with one button, add a `.vpk` or archive from your disk.
- **Store** — browse GameBanana skins, interfaces and sounds (with preview), install in one click.
- **FPS** — five levels of our own plus community configs, each explained before you apply it.
- **Share** — save your setup to a small `.cursed` file, or load a friend's and get it as a new profile.
- **My games** — keeps the matches whose details you open in Deadlock: score, souls over time, purchases, and up to three things that stand out from your own average. Read from Steam's download cache, never from the game's memory; stays on your PC, with only your own numbers. Or choose *With deadlock-api.com* to get your past games from that community site.
- **Profiles** — keep several setups (enabled mods and their order) and switch from the sidebar.
- **Window** — remembers its size and place, and comes back on screen when a display changes.
- **Trash** — removed mods stay 7 days and can be restored.

English and French.

## Install

| System | Installer | Raw binary |
|--------|-----------|------------|
| Windows | `cursed-apple-mod-setup-windows-x86_64.exe` | `cursed-apple-mod-windows-x86_64.exe` |
| Linux | `cursed-apple-mod-installer-linux-x86_64.run` | `cursed-apple-mod-linux-x86_64` |

**Quit Deadlock Mod Manager before the first launch.** The app can take over its mods; after that, do not use both on the same game.

- **Windows:** run `cursed-apple-mod-setup-windows-x86_64.exe`. It installs for your user only (no admin rights), adds Start Menu and optional desktop shortcuts, registers `cursed-apple-mod:` links and appears in *Settings → Apps* for uninstalling. Your mods and settings are kept if you uninstall or update. The app is not signed, so SmartScreen warns you: click *More info*, then *Run anyway*. This version has been built and tested automatically on Windows but not yet used there by a person: report what looks wrong.
- **Linux:** make the installer executable and run it:

      chmod +x cursed-apple-mod-installer-linux-x86_64.run
      ./cursed-apple-mod-installer-linux-x86_64.run

  It installs for your user only (no root): the app in `~/.local/bin/cursed-apple-mod`, a menu entry, the icon, the `cursed-apple-mod:` link handler and the uninstaller `cursed-apple-mod-uninstall` (`--purge` also deletes the app's data and cache; mods already active in Deadlock are never touched). `--no-launch` skips starting the app at the end. Runs on any x86_64 distro with glibc 2.35 or newer (Debian 12, Ubuntu 22.04, Fedora, Arch/CachyOS, SteamOS…), X11 or Wayland. Steam can be native, Flatpak or Snap. Listening to sound previews needs `ffplay`, `mpv` or `pw-play`; the file picker uses `kdialog` or `zenity`.

  The raw `cursed-apple-mod-linux-x86_64` still works: make it executable and run it; it adds its menu entry on first launch.

## Updates

Once a newer release is out, the bottom of the sidebar shows **Get version X**. One click downloads the new binary in the app's folder with a progress bar, checks its SHA-256 against the release's `SHA256SUMS` file, replaces the app and restarts it. If anything fails (offline, checksum mismatch, read-only folder), the old version stays and the message offers to open the release page. After the restart, *What's new* shows the release notes.

Versions up to v0.2.3 only showed a link to GitHub: install the first version with the new installer once by hand; from then on updates happen in the window.

## Profiles, trash, sharing

- **Profiles.** A profile is the list of mods you have on and their order, not a copy of the files. Pick one from *Profile: …* at the bottom of the sidebar, or create, rename or delete one there. Switching applies that profile and updates the game folder; it is refused while Deadlock is running. There is always at least one profile (`Principal`, made from your current mods the first time). A newly installed mod starts off in the other profiles.
- **Trash.** Removing a mod moves it to the trash instead of deleting it. Use **Undo** in the message that follows, or open *Trash* in My mods to restore it (it goes back on in the profiles where it was on). The trash keeps mods for 7 days, then clears them on the next launch.
- **Faulty mod.** Deadlock crashes or looks broken with your mods? *A mod causes a problem?* in My mods (or the button on Home after a quick crash) looks for the one behind it: at each try the app loads some of your mods and starts the game, you say whether the problem came back, and a last try checks the answer. Your on/off choices do not change meanwhile.
- **Try a mod alone.** *Try it alone* on a mod's sheet starts Deadlock with that mod only, even one that is off. The others come back when you close the game.
- **Several mods, same files.** *Choose which mod wins* in My mods lists the files that several active mods change; pick the mod to take them from, by folder or file by file. The app gathers your picks in one more `pakNN`, loaded first. *Put first* still gives a mod all of its files.
- **After a Deadlock update.** Home names the mods that replace a file Valve just changed. *They work* hides the message until those files change again. The app compares checksums, so it can only tell for mods it saw before the update.
- **Playing from Steam.** A game update unplugs mods until the app runs. *Settings → Playing from Steam* gives a line for Deadlock's launch options: Steam then runs `cursed-apple-mod --before-game`, which plugs the mods and FPS settings back in without a window, then starts the game. On Windows, take the line out before you uninstall the app.
- **Free up space.** Lists the mods that no profile uses, biggest first, and can empty the trash at once.
- **Share.** *Share → Send my config* saves the mods that are on in your current profile and your FPS setting to a small `.cursed` file (local mods from your PC are not included). *Load a friend's config* picks a `.cursed` file, downloads its mods with progress and a cancel button, and adds it as a new profile named `Config de <file name>`; your existing profiles are untouched and you can switch back at any time.
- **What's new.** After an app update, the first launch shows that version's release notes once (not on a first install, and nothing if offline).

## Keyboard shortcuts

| Key | Action |
|-----|--------|
| `Ctrl+1` … `Ctrl+6` | Home, My mods, Store, FPS, Share, Settings |
| `Ctrl+F` | Focus the search field in Store or My mods |
| `Esc` | Close, in order: What's new, profile menu / confirmation, trash panel, mod sheet |

There is no shortcut for Play.

## Window

At the next launch the app opens at the size and place you left it. If that screen is gone or smaller, the window is moved or shrunk to fit the screens that exist now; it never goes below 860 × 480. Windows and X11 remember the place too; under Wayland the compositor places windows, so only the size is restored.

## 1-click install from GameBanana

The app opens `cursed-apple-mod:` links: it registers itself for them on its first launch (Linux: the menu entry; Windows: your user's registry). A link of GameBanana's 1-click shape, `cursed-apple-mod:https://gamebanana.com/mmdl/<file>,Mod,<mod>`, opens the mod in the Store and installs that file, in the window already open if there is one. GameBanana shows the button once the app is registered as a Deadlock mod manager there.

## What it touches

- `game/citadel/addons/pakNN_dir.vpk` — your enabled mods. Files the app did not place are left alone.
- `game/citadel/gameinfo.gi` — mod loading and your FPS settings, with a copy kept as `gameinfo.gi.cursed-backup`. After taking over from Deadlock Mod Manager, its compatibility pack is switched off there.
- Its own data: `~/.local/share/cursed-apple-mod/` and `~/.cache/cursed-apple-mod/` on Linux, `%APPDATA%\cursed-apple-mod\` and `%LOCALAPPDATA%\cursed-apple-mod\` on Windows. Removed mods wait in `trash/` inside the data folder for 7 days. On the first launch with Deadlock installed, the app imports the hero portraits and the game fonts into `assets/` in its data folder, so they keep working on later launches even before the game folder is checked.

It only talks to GameBanana, to deadlock-api.com if you turn it on in My games (it gets your Steam account number, to list your games), and to GitHub: once per launch to see whether a newer version is out and which Deadlock build was last checked (`compat.json`), after an update to read its release notes, and when you click **Get version X** to download the update and its checksums. No account, no telemetry. What the app did and the errors it met go to `cursed-apple-mod.log` in its cache folder (*Settings → Open the log*), kept under ~1 MB; attach it to a bug report.

**Undo everything:** disable your mods in the app, then in Steam use *Verify integrity of game files* to get a clean `gameinfo.gi`, and uninstall the app (Linux: `cursed-apple-mod-uninstall`; Windows: *Settings → Apps*). Uninstalling keeps your mods and settings; delete the app's two folders yourself, or run `cursed-apple-mod-uninstall --purge` on Linux, to remove them too.

**Security:** see [SECURITY.md](SECURITY.md) to report a vulnerability privately. The binaries are not code-signed, and app updates trust the SHA-256 checksums published with the same GitHub release.

## After a Deadlock update

For the maintainer. The app reads `compat.json` on master (the last Deadlock build someone checked) and warns players whose installed build is newer. Play a match with mods on the new build (*Settings* shows the build number), then edit `tested_build` in `compat.json` on GitHub. No release needed.

## Build

    cargo run --release

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.100.1 with rustfmt and clippy). Linux needs the fontconfig and xkbcommon development packages (Fedora: `fontconfig-devel libxkbcommon-devel`; Debian/Ubuntu: `libfontconfig1-dev libxkbcommon-dev`; Arch: `fontconfig libxkbcommon`). The default renderer is software to keep memory low; `SLINT_BACKEND=winit-femtovg` opts into GPU rendering.

CI runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo audit` on Linux, then builds and tests the Windows and Linux installers. The release installers are built by the CI: `packaging/make-linux-installer.sh <binary> <version> <output.run>` makes the Linux installer, and Inno Setup 6 with `packaging/cursed-apple-mod.iss` makes the Windows one (see `.github/workflows/ci.yml`). The app icon comes from `packaging/cursed-apple-mod.svg` (identical to `ui/brand/icon.png`, the in-window icon); `packaging/make-windows-icon.sh` rebuilds `packaging/cursed-apple-mod-icon.obj` from the `.ico`, which `build.rs` links into the Windows binary so Explorer, shortcuts and the taskbar show it too.

## Licences

The app is MIT (see `LICENSE`). It statically links the UnRAR source to read RAR archives:

> UnRAR source code may be used in any software to handle RAR archives without limitations free of charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR compression algorithm, which is proprietary. Distribution of modified UnRAR source code in separate form or as a part of other software is permitted, provided that full text of this paragraph, starting from "UnRAR source code" words, is included in license, or in documentation if license is not available, and in source code comments of resulting package.

Deadlock, its fonts and its hero art belong to Valve. The app reads them from the player's own install, copies them into its own data folder for its own use, and never ships them. Community FPS configs come from [OptimizationLock](https://github.com/Sqooky/OptimizationLock) (GPL-3.0), downloaded from GameBanana when you ask. Not affiliated with Valve or GameBanana.

## En français

Un gestionnaire de mods léger pour **Deadlock**, sous Windows et Linux. Environ 40 Mo de RAM en fenêtre (33 à 39 Mo RSS mesurés sous Linux pour l'Accueil, Mes mods et la Boutique). **Encore jeune : signale les bugs dans les issues GitHub.**

**[Télécharger la dernière version](https://github.com/melioooooo/cursed-apple-mod/releases/latest)**

**Quitte Deadlock Mod Manager avant le premier lancement.** L'appli peut reprendre ses mods ; ensuite, n'utilise pas les deux sur le même jeu.

- **Windows** : lance `cursed-apple-mod-setup-windows-x86_64.exe`. Il installe pour ton compte uniquement (pas besoin d'administrateur), ajoute les raccourcis menu Démarrer et bureau (en option), enregistre le lien `cursed-apple-mod:` et se désinstalle depuis *Paramètres → Applications*. Tes mods et réglages sont conservés si tu désinstalles ou mets à jour. L'appli n'est pas signée, SmartScreen prévient : clique sur *Informations complémentaires*, puis *Exécuter quand même*. Cette version n'a pas encore été utilisée par quelqu'un sous Windows : signale ce qui cloche.
- **Linux** : rends l'installeur exécutable et lance-le : `chmod +x cursed-apple-mod-installer-linux-x86_64.run` puis `./cursed-apple-mod-installer-linux-x86_64.run`. Il installe pour ton compte uniquement (sans root) : l'appli dans `~/.local/bin/cursed-apple-mod`, l'entrée du menu, l'icône, le lien `cursed-apple-mod:` et le désinstalleur `cursed-apple-mod-uninstall` (`--purge` efface aussi les données et le cache de l'appli ; les mods actifs dans Deadlock ne sont jamais touchés). `--no-launch` évite de lancer l'appli à la fin. L'écoute des sons demande `ffplay`, `mpv` ou `pw-play` ; le sélecteur de fichier utilise `kdialog` ou `zenity`. Le binaire brut `cursed-apple-mod-linux-x86_64` fonctionne toujours.

**Mises à jour** : quand une version plus récente sort, le bas de la barre latérale affiche « Passer à la version X ». Un clic télécharge le nouveau binaire (avec la progression), vérifie son empreinte SHA-256 avec le fichier `SHA256SUMS` de la release, remplace l'appli et la relance. En cas d'échec (hors ligne, empreinte fausse, dossier non inscriptible), l'ancienne version reste et le message propose d'ouvrir la page de la release. Les versions jusqu'à la v0.2.3 ne savaient qu'afficher un lien : installe une première fois une version avec le nouvel installeur, les suivantes se mettent à jour depuis la fenêtre.

**Profils** : un profil retient les mods activés et leur ordre, sans dupliquer les fichiers. Choisis-le en bas de la barre latérale (*Profil : …*) ; tu peux aussi en créer, le renommer ou le supprimer. Changer de profil est refusé pendant que Deadlock tourne. Il y a toujours au moins un profil (« Principal », créé depuis tes mods actuels à la première ouverture).

**Corbeille** : un mod supprimé part à la corbeille, pas à la poubelle. « Annuler » dans le message le remet, ou ouvre *Corbeille* dans Mes mods pour le restaurer (dans les profils où il était actif). La corbeille garde les mods 7 jours.

**Mod fautif** : Deadlock plante ou s'affiche mal avec tes mods ? « Un mod pose problème ? » dans Mes mods (ou le bouton de l'Accueil après un plantage rapide) cherche lequel : à chaque essai, l'app charge une partie de tes mods et lance le jeu, tu dis si le problème est revenu, et un dernier essai vérifie la réponse. Tes mods allumés ou éteints ne changent pas pendant ce temps.

**Partage** : *Partage → Envoyer ma config* enregistre tes mods GameBanana activés et ton réglage FPS dans un petit fichier `.cursed` (les mods locaux ne sont pas inclus). *Charger la config d'un pote* télécharge les mods avec une barre de progression et un bouton annuler, puis l'ajoute comme nouveau profil « Config de <nom du fichier> » et bascule dessus ; tes profils restent intacts.

**Raccourcis clavier** : `Ctrl+1`…`Ctrl+6` pour Accueil, Mes mods, Boutique, FPS, Partage, Réglages ; `Ctrl+F` pour aller à la recherche (Boutique, Mes mods) ; `Échap` ferme « Quoi de neuf », le menu des profils ou une confirmation, la corbeille, puis la fiche d'un mod. Aucun raccourci pour Jouer.

**Quoi de neuf** : après une mise à jour de l'appli, le premier lancement affiche une fois les notes de version (rien au tout premier lancement ni hors ligne).

**Images et polices** : au premier lancement avec Deadlock installé, l'appli importe automatiquement les portraits des héros et les polices du jeu dans son dossier de données (`assets/`) ; rien n'est livré avec l'appli.

**Fenêtre** : l'appli se rouvre à la taille et à la place où tu l'as laissée. Si l'écran a disparu ou rétréci, la fenêtre est remise dedans (minimum 860 × 480). Sous Wayland, c'est le compositeur qui place les fenêtres : seule la taille est restaurée.

**Sécurité** : voir [SECURITY.md](SECURITY.md) pour signaler une faille en privé. Les binaires ne sont pas signés et la mise à jour de l'appli fait confiance aux empreintes SHA-256 publiées avec la même release GitHub.

**Tout annuler :** désactive tes mods dans l'appli, lance *Vérifier l'intégrité des fichiers du jeu* dans Steam, puis désinstalle l'appli (Linux : `cursed-apple-mod-uninstall` ; Windows : *Paramètres → Applications*). La désinstallation garde tes mods et tes réglages ; supprime toi-même les deux dossiers de l'appli (voir plus haut), ou lance `cursed-apple-mod-uninstall --purge` sous Linux, pour les effacer aussi.
