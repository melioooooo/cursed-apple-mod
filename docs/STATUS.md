# Cursed Apple Mod — où on en est

Mis à jour le 2026-12-09. Branche de travail : `v1`.

## Le projet en bref

Un gestionnaire de mods Deadlock en Rust + Slint, sans navigateur embarqué, pour remplacer Deadlock Mod Manager (trop gourmand en RAM). Windows + Linux.

- Boutique GameBanana, installation en un clic
- Bibliothèque pour tous les types de mods (skins, audio, UI, QoL, cartes), conflits signalés, un skin actif par héros
- Cfg d'optimisation FPS (préréglages + éditeur d'autoexec)
- Export portable `.cursed` (quelques Ko) : sur un autre PC, l'appli retélécharge tout et remet le même état
- Reprise automatique des mods déjà installés par DMM
- Look Deadlock : police et portraits lus dans les fichiers du jeu installé (rien de Valve dans le dépôt)
- Interface FR + EN, licence MIT, dépôt privé

Documents complets :
- Design : [`docs/superpowers/specs/2026-12-08-cursed-apple-mod-design.md`](superpowers/specs/2026-12-08-cursed-apple-mod-design.md)
- Plan (17 étapes) : [`docs/superpowers/plans/2026-12-08-cursed-apple-mod-v1.md`](superpowers/plans/2026-12-08-cursed-apple-mod-v1.md)

## Avancement : ~75 %

| # | Étape | État |
|---|---|---|
| 1 | Squelette, fenêtre Slint, CI | ✅ fait (`4e6ed3b`) — relecture pas encore faite |
| 2 | Détection du jeu (Steam, Flatpak, plusieurs bibliothèques) | ✅ fait — 8 tests, `cargo clippy` propre |
| 3 | `gameinfo.gi` : activer le dossier addons (+ sauvegarde) | ✅ fait — 10 tests, sauvegarde `.cursed-backup` unique |
| 4 | Lecteur VPK | ✅ fait — 8 tests + 1 test réel `#[ignore]` |
| 5 | Type de mod + héros | ✅ fait — 11 tests, fixture catégories réel |
| 6 | Bibliothèque, placement des `pakNN_dir.vpk`, conflits | ✅ fait — 7 tests |
| 7 | Archives zip / 7z / rar | ✅ fait — 8 tests + 1 `#[ignore]` rar |
| 8 | API GameBanana + miniatures | ✅ fait — 9 tests, fixtures réelles |
| 9 | Cfg FPS + réglages | ✅ fait — 11 tests, presets sourcés |
| 10 | Fichier de partage `.cursed` | ✅ fait — 5 tests |
| 11 | Reprise des mods DMM | ✅ fait — 6 tests, manifeste renommé |
| 12 | Écrans Bibliothèque, Cfg, Réglages | 🟡 UI fonctionnelle faite — **passe direction artistique Deadlock à faire** |
| 13 | Écran Boutique + installation | prochaine étape |
| 14 | Écran Partage + premier lancement | à faire |
| 15 | Traduction française | à faire |
| 16 | Police et portraits Deadlock | à faire |
| 17 | Mesures RAM, README, release v0.1.0 | à faire |

## Mesures actuelles (fenêtre vide, 4 s après lancement, Fedora)

| Rendu | RSS | PSS |
|---|---|---|
| Logiciel (par défaut) | ~24 Mo | ~14 Mo |
| GPU femtovg (`SLINT_BACKEND=winit-femtovg`) | ~74 Mo | ~36 Mo |

## Décisions prises en cours de route

- **Rendu logiciel par défaut** : il tient l'objectif de moins de 50 Mo ; le GPU reste dispo via `SLINT_BACKEND`. À revoir si le défilement de la boutique est trop saccadé.
- `i18n/fr/...po` créé vide dès l'étape 1 pour que la compilation passe.
- Chaque étape n'ajoute que les crates dont elle a besoin.
- `config.rs` (réglages) passe de l'étape 6 à l'étape 9 (il dépend des cfg).
- Étape 2 : `find_game` accepte des racines Steam **ou** des bibliothèques, et lit lui-même `steamapps/libraryfolders.vdf` (formes moderne `"path"` et ancienne `"1"`). `steam_roots()` renvoie les chemins candidats sans tester leur existence (Flatpak compris) ; `validate()` remonte jusqu'à 3 niveaux pour accepter `Deadlock/`, `Deadlock/game/` ou `game/citadel/`. Un `discover()` pratique est exposé pour les écrans.
- Étape 3 : le montage est inséré en **première** entrée de `SearchPaths`, avec l'indentation de l'entrée suivante, fins de ligne CRLF préservées. Une ligne `Game citadel/addons` non commentée (DMM ou ajout manuel) compte comme déjà montée ; une ligne commentée non. Fichier sans `SearchPaths` laissé intact (retour `false`). Fixture synthétique versionnée dans `tests/fixtures/gameinfo.gi`, à comparer au vrai fichier à la maison.
- Étape 4 : lecteur VPK v1 (en-tête 12 o) et v2 (28 o), précharges recollées aux données, archives externes `pak01_NNN.vpk` déduites du nom du `_dir`, refus si l'arbre dépasse la taille du fichier. Un écrivain VPK v2 de test (`build_vpk`) fabrique les fixtures ; le test contre le vrai `pak01_dir.vpk` est `#[ignore]` (`cargo test vpk::tests::real -- --ignored`) et liste aussi `panorama/fonts/` pour l'étape 16.
- Étape 5 : les 8 catégories racines GameBanana sont mappées (`Skins`/`Model Replacement`/`Animations` → Skin, `HUD` → UI, `Maps` → Map, `Gameplay Modifications`/`Quality of Life/Fixes` → QoL, `Other/Misc` → Other) ; aucune catégorie Audio n'existe, l'audio vient donc des chemins. Type par majorité de fichiers, égalité tranchée dans l'ordre Skin > Audio > UI > Map > Other. Héros uniquement si la majorité est Skin, via `models/heroes/` ou `models/heroes_staging/`. Fixture `tests/fixtures/categories.json` capturé sur l'API réelle.
- Deadlock n'est pas installé sur le PC du travail : les vérifications dans le vrai jeu (étapes 4, 13, 14, 16, 17) se font à la maison, sous forme de tests `#[ignore]` et d'une checklist.
- `gameinfo.gi` de test synthétique pour l'étape 3 ; à comparer avec le vrai fichier à la maison.
- Étape 9 : `autoexec.cfg` n'est jamais remplacé, seul le bloc entre `// >>> cursed-apple-mod (managed) >>>` et `// <<< cursed-apple-mod <<<` est géré ; les lignes de l'utilisateur restent intactes. `LAUNCH_OPTION = "+exec autoexec"` est affiché sur l'écran Cfg car Deadlock ne lit pas autoexec sans lui.
- Étape 10 : fichier `.cursed` JSON `{format, version: 1, mods, cfg}`, seuls les mods GameBanana sont exportés (les mods locaux sont comptés puis ignorés) ; `plan` retrouve les mods déjà installés par `gb_mod_id`.
- Étape 11 : manifeste DMM repris depuis son propre format, fichiers survivants déplacés dans notre store, `.dmm.json` renommé `.dmm.json.cursed-adopted` (jamais supprimé), reprise idempotente.
- Étape 12 : `src/config.rs` persiste `settings.json` (dossier du jeu, langue, dernier cfg appliqué) dans le dossier de données ; `CURSED_GAME_DIR` sert de dossier de jeu factice pour les essais. Écrans branchés sur `Library`/`CfgState`, actions testées en pilotant les callbacks ; miniatures et VPK factices pour les captures.
- **Look actuel = coquille fonctionnelle, pas la DA finale.** L'utilisateur a demandé une vraie patte Deadlock : à faire avant/avec l'étape 16, en s'appuyant sur les polices Valve Occult/Pulp lues dans le VPK du joueur (jamais versionnées). Piste : art déco 1920-40, vert-noir, laiton, filets doubles, losanges, libellés en petites capitales, aucune carte arrondie ni glow.

## Compiler

```
git clone https://github.com/melioooooo/cursed-apple-mod && cd cursed-apple-mod && git switch v1
cargo run --release
```

Prérequis Linux : Rust + fontconfig en paquet dev (`sudo dnf install fontconfig-devel` sur Fedora, `fontconfig` sur CachyOS/Arch).
Si `pkg-config` vient de Homebrew, `.cargo/config.toml` ajoute déjà les chemins système de Fedora.

## Reprendre

Étape 1 relue (scaffold conforme). Étapes 2 à 11 faites (toute la logique métier hors UI). Étape 12 livrée en version fonctionnelle, en attente de la passe visuelle Deadlock.

Prochaine action : **passe direction artistique Deadlock** sur les trois écrans (thème, ornements, hiérarchie, typographie de secours), puis étape 13 (Boutique + installation). Les vraies polices et les portraits arrivent à l'étape 16, lus dans l'installation du joueur. Méthode : un agent développeur par étape + un relecteur, push sur `v1` après chaque étape validée.
