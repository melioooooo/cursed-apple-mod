# Installeurs et mise à jour depuis l'appli — design

Date : 2026-12-17. Branche : `master` (départ : `af8a0e7`, v0.2.3 publiée).

## Intention

Aujourd'hui une release ne contient que deux binaires bruts : pour installer
l'appli il faut rendre le fichier exécutable, le poser quelque part, et chaque
nouvelle version demande de retélécharger et remplacer le fichier à la main.
Le but est qu'un joueur installe l'appli en lançant un seul fichier, et que les
mises à jour suivantes se fassent toutes seules depuis la fenêtre.

## Objectifs

1. **Installeur Linux** : un seul fichier
   `cursed-apple-mod-installer-linux-x86_64.run`, exécutable sans root.
   Il installe le binaire dans `~/.local/bin/cursed-apple-mod`, l'entrée du
   menu, l'icône, le gestionnaire de liens `cursed-apple-mod:` et un
   désinstalleur `~/.local/bin/cursed-apple-mod-uninstall`. Il lance l'appli
   à la fin (sauf `--no-launch`).
2. **Installeur Windows** : un seul fichier
   `cursed-apple-mod-setup-windows-x86_64.exe` (Inno Setup, installation par
   utilisateur dans `%LOCALAPPDATA%\Programs\Cursed Apple's Mods`, sans admin),
   raccourcis menu Démarrer et bureau (optionnel), entrée dans « Applications
   et fonctionnalités », désinstalleur, lien `cursed-apple-mod:` dans le
   registre. Les données du joueur (mods, réglages) ne sont pas supprimées à
   la désinstallation.
3. **Mise à jour depuis l'appli** : quand une release plus récente existe, la
   barre latérale propose « Passer à la version X ». Le clic télécharge le
   binaire brut de la release (avec barre de progression dans la barre
   latérale), vérifie son SHA-256 avec le fichier `SHA256SUMS` joint à la
   release, remplace le binaire courant et relance l'appli. Au redémarrage,
   « Quoi de neuf » lit les notes de la nouvelle version (mécanisme déjà là
   via `settings.last_seen`).
4. **Release complète** : la CI attache à chaque tag `v*` les deux binaires
   bruts (utilisés par la mise à jour), les deux installeurs et `SHA256SUMS`.

## Non-objectifs

- Pas de `.deb`, `.rpm` ni AppImage à cette étape (l'installeur `.run` couvre
  toutes les distributions x86_64, sans root, et reste remplaçable par la
  mise à jour intégrée).
- Pas de signature de code Windows ni de notarisation : SmartScreen prévient
  toujours.
- Pas de nouvelle dépendance Rust : SHA-256 est implémenté dans `src/update.rs`
  avec les vecteurs de test NIST.
- Pas de mise à jour des mods, des configs FPS ni de Steam : on ne remplace
  que le binaire de l'appli.

## Architecture

- **`src/update.rs`** :
  - `latest() -> Option<Offer>` lit `/releases/latest` et choisit l'asset brut
    de la plateforme (`cursed-apple-mod-linux-x86_64` ou
    `cursed-apple-mod-windows-x86_64.exe`), l'URL de `SHA256SUMS` et la page de
    la release. Les fonctions de lecture (`parse_release`, `parse_sums`) et
    `sha256` sont pures et testées.
  - `download(offer, dest, progress)` télécharge `SHA256SUMS`, lit le hash de
    l'asset, écrit l'asset en flux dans `dest.part` en hachant au passage,
    vérifie le hash, puis renomme en `dest`. En cas d'erreur, aucun fichier
    partiel n'est laissé.
  - `install(downloaded, exe, pid)` : sous Linux, permissions 755 puis
    `rename` atomique par-dessus l'exécutable courant (autorisé même pendant
    qu'il tourne), puis un `sh` détaché attend la fin du processus et relance
    le binaire. Sous Windows, un script PowerShell détaché attend la fin du
    processus, remplace l'exécutable (verrouillé tant que l'appli tourne) et
    le relance. `current_exe()` est la seule cible.
- **`src/main.rs`** :
  - `--version` / `-V` affiche `cursed-apple-mod <version>` et quitte sans
    ouvrir de fenêtre (utile aux tests d'installeur en CI).
  - `check_app_update` garde le `Offer` dans `App` et remplit `update-version`,
    `update-url`.
  - `start_update(ui, app)` : un seul téléchargement à la fois ; état Slint
    `update-state` (0 proposé, 1 téléchargement, 2 redémarrage) et
    `update-progress` (0–100). Le téléchargement se fait dans le dossier du
    binaire courant (`<exe>.new`). En cas d'échec, l'état revient à 0 et la
    barre de message affiche l'erreur avec l'action « Ouvrir la page »
    (`NoticeAction::OpenUpdatePage`).
- **Slint** : la barre latérale remplace le lien « Version X est sortie ↗ »
  par un encart cliquable « Passer à la version X » avec barre de progression
  fine (animation linéaire, 200 ms) ; textes FR dans le `.po`.
- **Empaquetage** :
  - `packaging/make-linux-installer.sh <binaire> <version> <sortie>` construit
    le `.run` : en-tête `sh` avec `@VERSION@` remplacé + `tar.gz` du binaire,
    de l'entrée `.desktop`, de l'icône et du désinstalleur, après la ligne
    marqueur `__CURSED_PAYLOAD__`.
  - `packaging/cursed-apple-mod.iss` : script Inno Setup, version et chemins
    passés par `/D` depuis la CI ; icône `packaging/cursed-apple-mod.ico`.
  - `packaging/cursed-apple-mod-uninstall.sh` : désinstalleur Linux,
    `--purge` retire aussi les dossiers de données et de cache.
- **CI (`.github/workflows/ci.yml`)** : chaque job construit son binaire brut,
  son installeur, teste l'installation silencieuse, puis envoie les deux en
  artefacts. Un job `release` séparé (tags `v*`) rassemble les artefacts,
  écrit `SHA256SUMS` et publie la release.

## Contraintes globales

- RAM au repos inchangée (≤ ~50 Mo RSS) : le téléchargement est en flux
  (64 Ko), pas de fichier chargé en mémoire.
- Aucune nouvelle dépendance Rust ; `cargo test` et `cargo clippy --all-targets`
  propres à chaque commit.
- `settings.json` / `library.json` existants inchangés ; un utilisateur de
  v0.2.3 ou avant garde ses données en installant la v0.3.0.
- Tout nouveau texte visible a sa traduction française dans le `.po`.
- Ne jamais pousser, taguer ni publier sans demander.

## Limites connues

- Les versions ≤ v0.2.3 ne savent pas se mettre à jour seules : il faut
  installer la v0.3.0 une fois à la main ; les versions suivantes se mettront
  à jour depuis l'appli.
- Si l'appli tourne depuis un dossier non inscriptible (ex. `/usr/bin`),
  la mise à jour automatique échoue proprement et propose la page de la
  release.
- Windows n'est vérifié qu'en CI (installation silencieuse et `--version`) ;
  il reste à l'essayer à la main sur une machine Windows.
