# Installeurs et mise à jour depuis l'appli — plan de mise en œuvre

> **Pour les agents :** tâche par tâche, tests d'abord quand c'est possible,
> `cargo test` et `cargo clippy --all-targets` propres avant chaque commit.
> Un commit par tâche avec le message exact indiqué.

**But :** installer l'appli avec un seul fichier par plateforme (Linux `.run`,
Windows `.exe`) et la mettre à jour depuis la fenêtre avec vérification
SHA-256.

**Spec :** `docs/superpowers/specs/2026-12-17-installer-and-update-design.md`.

## Contraintes globales

- Pas de nouvelle dépendance Rust. Rust 2024 + Slint 1.19, rendu logiciel.
- Chaque texte `@tr` ajouté a sa traduction dans
  `i18n/fr/LC_MESSAGES/cursed-apple-mod.po`.
- Ne pas formater tout le repo (`cargo fmt` n'est pas propre) : seulement ses
  propres lignes.
- Ne jamais pousser, fusionner, taguer ni publier sans demander.

---

### Tâche 1 : `--version` sans fenêtre

**Fichier :** `src/main.rs`.

- Lire `std::env::args().nth(1)` avant l'initialisation de Slint et la
  revendication d'instance unique : `--version` / `-V` affiche
  `cursed-apple-mod {version}` sur la sortie standard et rend `Ok(())` ;
  `--help` / `-h` affiche une aide courte (nom, version, `--version`, liens
  `cursed-apple-mod:`).
- Test unitaire de la fonction de formatage.
- Vérifier : `cargo run -- --version` puis `cargo test` et clippy.
- Commit `feat: --version flag`.

### Tâche 2 : SHA-256 et téléchargement vérifié (`src/update.rs`)

- `Sha256` pur (mise à jour par blocs, `finalize`), testé sur les vecteurs
  NIST (`""`, `"abc"`, message long) et sur un flux en plusieurs `update`.
- `parse_release(text, current) -> Option<Offer>` : choisit l'asset brut de
  la plateforme et `SHA256SUMS` ; renvoie `None` si la version n'est pas plus
  récente ou si ce n'est pas une release à trois nombres.
- `parse_sums(text)` : lignes `<hex>  <nom>` (ou ` *<nom>`).
- `download(offer, dest, progress)` : agent sans timeout global (30 s sans
  données), `SHA256SUMS` puis asset en flux vers `dest.part`, vérification,
  renommage ; supprime le partiel sur toute erreur. Testé avec un petit
  serveur HTTP local (succès, hash faux, `SHA256SUMS` absent).
- `install(downloaded, exe, pid)` :
  - Linux : `chmod 755`, `rename` sur `exe`, `sh -c` détaché qui attend la
    mort de `pid` (`kill -0`) puis `exec "$exe"`. Partie remplacement testée
    sur fichiers temporaires.
  - Windows : écrit un `.ps1` dans le dossier temp, lance PowerShell caché
    (`CREATE_NO_WINDOW`) : attend `pid`, `Move-Item -Force`, `Start-Process`.
    (Pas testable localement : vérifié par compilation CI.)
- `latest()` lit `/releases/latest` (base surchargeable par
  `CURSED_UPDATE_API` pour les essais locaux), `notes()` inchangé.
- Adapter `main.rs` (`newer()` → `latest()`) sans changer l'interface.
- Commit `feat: verify and download app updates with SHA-256`.

### Tâche 3 : installeur Linux `.run`

**Fichiers :** `packaging/installer-linux.sh`, `packaging/make-linux-installer.sh`,
`packaging/cursed-apple-mod-uninstall.sh`.

- L'installeur extrait le `tar.gz` embarqué (après `__CURSED_PAYLOAD__`) dans
  un dossier temporaire, puis :
  - copie atomique du binaire dans `${CURSED_BIN_DIR:-$HOME/.local/bin}/cursed-apple-mod` (755) ;
  - icône dans `${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps/` ;
  - entrée `.desktop` avec `Exec=` pointant sur le chemin absolu (guillemets
    de la spec Desktop Entry) ;
  - désinstalleur `cursed-apple-mod-uninstall` ;
  - `xdg-mime default … x-scheme-handler/cursed-apple-mod` et
    `update-desktop-database` s'ils existent ;
  - affiche le résumé, puis lance l'appli détachée sauf `--no-launch`.
- Désinstalleur : retire binaire, `.desktop`, icône et lui-même ; laisse les
  données et le jeu intacts ; `--purge` retire en plus
  `${XDG_DATA_HOME}/cursed-apple-mod` et `${XDG_CACHE_HOME}/cursed-apple-mod`.
- Test local (sur l'hôte) avec un `HOME` temporaire : installation, entrée
  `.desktop`, `--version` du binaire installé, désinstallation, `--purge`,
  chemins avec espace.
- Commit `feat: Linux installer`.

### Tâche 4 : installeur Windows Inno Setup

**Fichiers :** `packaging/cursed-apple-mod.ico` (généré depuis l'icône SVG,
tailles 16–256), `packaging/cursed-apple-mod.iss`.

- Inno Setup 6 : `PrivilegesRequired=lowest`, `DefaultDirName={autopf}\Cursed Apple's Mods`,
  `ArchitecturesAllowed=x64compatible`, `WizardStyle=modern`, langues
  anglais + français, icône, raccourci menu Démarrer, raccourci bureau en
  option, clé de désinstallation, lien `cursed-apple-mod:` (HKCU), lancement
  à la fin (sauf silencieux), aucune donnée supprimée à la désinstallation.
- `AppVersion`, `AppBinary`, `OutputDir`, `IconFile` passés par `/D`.
- Commit `feat: Windows installer`.

### Tâche 5 : CI — construction des installeurs, tests, release

**Fichier :** `.github/workflows/ci.yml`.

- Job Linux : `make-linux-installer.sh` puis installation de test dans
  `$RUNNER_TEMP` avec `--no-launch`, vérification de `--version`, de l'entrée
  `.desktop` et du désinstalleur ; artefacts binaire brut + `.run`.
- Job Windows : `ISCC.exe` avec les `/D`, installation silencieuse
  `/VERYSILENT /CURRENTUSER /DIR=...`, vérification de l'exécutable et de
  `--version` (sortie redirigée), désinstallation silencieuse ; artefacts
  binaire brut + installeur.
- Job `release` (tags `v*`, `needs: build`) : télécharge tous les artefacts
  dans `dist/`, écrit `SHA256SUMS` (`sha256sum`), publie la release avec
  `softprops/action-gh-release@v2` et `dist/*`. Les jobs de build ne publient
  plus.
- Commit `ci: build installers and publish checksums`.

### Tâche 6 : mise à jour depuis la fenêtre

**Fichiers :** `src/main.rs`, `ui/app.slint`, `ui/sidebar.slint`,
`i18n/fr/LC_MESSAGES/cursed-apple-mod.po`.

- `App` : `update_offer: Option<update::Offer>`, `updating: bool`.
- `check_app_update` : `update::latest()`, remplit `update-version`,
  `update-url`, garde l'offre. Callback `start-update` → `start_update`.
- `start_update` : état 1, téléchargement en thread dans
  `<exe>.new` (progression envoyée à Slint au plus ~10 fois/s : pourcentage
  dans `update-progress`), puis sur le thread UI : état 2, `update::install`,
  log, `slint::quit_event_loop()`. Erreur → état 0, `NoticeAction::OpenUpdatePage`
  et message d'erreur (code Slint `update-failed` + arg).
- `NoticeAction` : `notice-action` devient un entier (0 rien, 1 Annuler,
  2 Ouvrir la page) ; `notice-action == 2` ouvre `update-url`.
- Barre latérale : encart « Passer à la version {} » / « Téléchargement… {} % »
  / « Redémarrage… » avec barre de progression de 3 px (animation linéaire
  200 ms) ; clic seulement à l'état 0 ; survol éclaircit le fond. Supprimer
  l'ancien callback `open-update`.
- Traductions FR : « Passer à la version {} », « Téléchargement… {} % »,
  « Redémarrage… », « Échec de la mise à jour : {} », « Ouvrir la page ».
- Vérifications : `cargo test`, clippy ; capture debug avec un faux serveur
  local (`CURSED_UPDATE_API`) montrant l'encart ; essai réel de bout en bout
  sur une copie du binaire dans `/tmp` avec le faux serveur (téléchargement,
  remplacement, relance, hash vérifié) et essai d'échec (hash faux → message
  + état revenu à 0).
- Commit `feat: update the app from inside the window`.

### Tâche 7 : documentation et passation

**Fichiers :** `README.md`, `docs/STATUS.md`, `docs/superpowers/handoff.md`.

- README (EN + FR) : installer Windows / Linux, mise à jour depuis l'appli,
  désinstallation (Linux `cursed-apple-mod-uninstall`, Windows Applications),
  binaires bruts toujours joints.
- STATUS : état au 2026-12-17, tâches faites, ce qui reste à vérifier
  (installeur Windows sur une vraie machine, release v0.3.0 à publier).
- Handoff : reprendre au bon endroit, prochaine étape = pousser et sortir
  v0.3.0 (après accord), puis vérifier la mise à jour réelle v0.3.0 → v0.3.1.
- Commit `docs: installers, in-app update, handoff`.
