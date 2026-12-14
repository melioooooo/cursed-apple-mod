# Cursed Apple's Mods — où on en est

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

## Avancement : ~99 %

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
| 12 | Écrans Bibliothèque, Cfg, Réglages | ✅ fait, passe visuelle Deadlock faite (2026-12-09) |
| 13 | Écran Boutique + installation | ✅ fait — test réseau `#[ignore]` d'une vraie install (`store::tests::installs_a_real_mod`) ; à confirmer en jeu |
| 14 | Écran Partage + premier lancement | ✅ fait — export → wipe → import vérifié, reprise DMM dans l'onboarding (2026-12-09) |
| 15 | Traduction française | ✅ fait — 68 chaînes `.slint` traduites, bascule à chaud (2026-12-09) |
| 16 | Police et portraits Deadlock | ✅ polices + portraits faits (`src/assets.rs`), vérifiés sur le vrai jeu (2026-12-10) |
| 17 | Mesures RAM, README, release v0.1.0 | 🟡 mesures + README EN/FR faits (2026-12-09) ; tag `v0.1.0` **pas encore créé** (en attente de ton feu vert) ; assets CI à confirmer sur Fedora/CachyOS et Windows |

## Mesures actuelles (binaire release, 4–5 s après lancement, Fedora X11)

| Rendu | État | RSS | PSS |
|---|---|---|---|
| Logiciel (par défaut) | Bibliothèque au repos | ~33 Mo | ~26 Mo |
| Logiciel (par défaut) | Boutique ouverte 5 min | ~33 Mo | ~26 Mo |
| Logiciel (par défaut) | après un import de 0,5 Mo | ~34 Mo (pic 35) | ~27 Mo |
| GPU femtovg (`SLINT_BACKEND=winit-femtovg`) | Bibliothèque au repos | ~109 Mo | ~86 Mo |

Le rendu GPU a été remesuré et inclut les pilotes : il dépasse largement la cible, d'où le rendu logiciel par défaut. La comparaison avec DMM n'a pas été faite (DMM n'est pas installé sur le PC de travail) ; Windows reste à mesurer.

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

## Session du 2026-12-09 (PC maison, Deadlock installé)

- Tests réels passés : `vpk::tests::real` (158 721 fichiers dans `pak01`), nouveau `gameinfo::tests::real` (montage OK sur le vrai `gameinfo.gi`, indenté en espaces, déjà monté par DMM).
- **Les polices ne sont pas dans les VPK** : fichiers `.ttf/.otf` en clair dans `game/citadel/panorama/fonts/`. On charge Reaver (titres, texte) et VALVE Pulp (libellés, petites capitales) au lancement via `slint::fontique_012` (feature `unstable-fontique-012`). Retail Demo écartée : glyphes manquants (`-`, `:`).
- Boutique : l'API de liste ne donne pas le nombre de téléchargements → les cartes affichent les likes ; la fiche affiche les téléchargements (profil). Filtre héros = sous-catégories de Skins (`Mod/Categories?_idCategoryRow=33295`).
- Héros d'un mod installé : chemins du VPK d'abord (noms internes), sinon sous-catégorie GameBanana.
- Mise à jour signalée seulement si la version stockée est connue (> 0) : les mods repris de DMM (version 0) ne sont pas comparés.
- Conflits : les fichiers à la racine du VPK (README.txt…) sont ignorés.
- DA : vert-noir, laiton, filets doubles, losanges, coins carrés, aucune ombre ni glow. `CURSED_PAGE=<n>` ouvre directement un écran (captures).
- Nom affiché : **Cursed Apple's Mods** (le nom technique `cursed-apple-mod` ne change pas : binaire, dossier de données, format `.cursed`).
- **Cfg refait** (inspiré de l'écran Performance de DMM, sans reprendre son code) : slider à 6 crans (Off, Pretty, Balanced, Lean, Sweaty, Potato), cumulatifs, définis dans `src/cfg.rs` (`TIERS`). Chaque convar est vérifiée sur le dump de Valve (SchemaExplorer, build 6899) : présente, pas `gameinfo_cannot_override`, pas `cheat`, rien qui cache du gameplay.
- **Les convars vont maintenant dans le bloc `ConVars` de `gameinfo.gi`**, plus dans `autoexec.cfg` : plus d'option de lancement Steam. Nos lignes sont entre deux marqueurs ; une ligne existante qu'on écrase (Valve ou DMM) est commentée `// cursed-apple-mod-orig:` et remise quand on désactive. Réécrit à chaque lancement (survit aux mises à jour). L'ancien bloc `autoexec.cfg` est retiré automatiquement.
- Lignes perso : `nom valeur`, écrites après le cran.
- Pas encore vérifié **en jeu** que les crans changent bien les FPS.
- RAM : ~34–36 Mo RSS avec la boutique et 20 miniatures (rendu logiciel).
- **Partage et premier lancement** : l'écran Partage écrit le `.cursed` (chemin par défaut = dossier Téléchargements), affiche le nombre de mods locaux laissés de côté, puis importe : plan `download` / `already`, téléchargement + extraction + MD5 par le même pipeline que la boutique, ordre et activation restaurés, cfg réécrite. Vérifié sur le PC de travail : export d'un skin réel → suppression de `library.json`, du store et des paks → import → même mod activé (`pak01_dir.vpk`), même bloc `ConVars`. Un fichier dont l'upload a changé retombe sur les fichiers actuels du profil au lieu d'échouer.
- **Onboarding** au premier lancement (aucun `settings.json`) : détection Steam, champ de dossier, montage de `gameinfo.gi`, et reprise DMM proposée avec le rappel « quitte DMM d'abord ». Vérifié : mod DMM (skin réel) repris, activé, manifeste renommé `.dmm.json.cursed-adopted`, slot conservé. L'overlay se ferme sur « start » et enregistre les réglages.
- Aides debug (`#[cfg(debug_assertions)]`) : `CURSED_PAGE=<n>`, `CURSED_EXPORT=<fichier>`, `CURSED_IMPORT=<fichier>`, `CURSED_TAKEOVER=1`. Elles ont servi aux captures et aux essais sans cliquer.
- Piège corrigé : `fetch_and_extract` laisse les VPK dans son dossier de travail ; l'import doit les déplacer vers le store **avant** de supprimer ce dossier (sinon `os error 2`).
- **Traduction** : 68 chaînes `@tr` des écrans traduites dans `i18n/fr/LC_MESSAGES/cursed-apple-mod.po` ; les termes de jeu (Skin, Audio, UI, QoL, noms de héros, noms de fichiers) restent en anglais. Deux pièges Slint : le contexte de traduction par défaut est le nom du composant (donc `.po` avec `msgctxt`), réglé par `with_default_translation_context(None)` dans `build.rs` ; et `select_bundled_translation` doit être appelé **après** la création de la première fenêtre, sinon il ne fait rien. Les notifications écrites en Rust restent en anglais pour l'instant.
- **Portraits** : `assets::portrait` ouvre `pak01_dir.vpk`, cherche les chemins `panorama/images/heroes/` qui portent le nom du héros (préférence `_card`, `portrait`, dossier du héros), puis ne décode que si le `.vtex_c` contient une signature PNG ou JPEG. L'image est affichée à côté du titre de section « SKINS · HÉROS », mise en cache pour la session. Si l'art n'est pas embarqué, le titre reste seul. Tests sur VPK synthétique ; les vrais noms de cartes Deadlock restent à confirmer sur le PC maison.
- **README et release** : README en anglais puis résumé français (fonctionnalités, installation, chemins de données, annulation, licences). Note UnRAR ajoutée car le binaire la lie statiquement. Le tag `v0.1.0` déclenche le workflow qui attache les binaires Linux et Windows à la release ; les assets restent à lancer sur Fedora/CachyOS et Windows.

## Refonte accueil et verre (2026-12-10)

Fait (design : `superpowers/specs/2026-12-10-home-glass-play-design.md`). RAM ~48 Mo (accueil et boutique, marge faible) :
- Page **Accueil** : état en une phrase, bouton Jouer (via Steam), problèmes avec Réparer / Jouer quand même, raccourcis, héros habillés.
- **Contrôles** (`src/health.rs`) : VPK abîmé, addons désynchronisé, montage absent, pack DMM actif, réglages FPS effacés ; avertissements DMM ouvert, conflits, mods plus vieux que le jeu. Réparer ne supprime rien.
- **Verre simulé** (`ui/glass.slint`, fond `familiar_bg` du jeu flouté une fois), animations, fenêtre redimensionnable.
- Captures sans écran : build debug avec `CURSED_SNAPSHOT=<png>` (`CURSED_BIG=1` pour 1500×900). Pages : 0 Accueil … 5 Réglages.

Retours du 2026-12-10 traités : texte du champ de recherche centré ; clics qui traversaient la fiche d'un mod ; images en grand ; défilement continu (miniatures gardées autour de l'écran seulement, +8 Mo après un long défilement, mesuré en debug) ; onglet **Audio** (rubrique « Sounds » de GameBanana, ids décalés de `SOUND_BASE`). Debug : `CURSED_INPUT` simule clics, molette et frappe avant la capture.

Brand et logo : explorés dans une session à part (livrables dans `~/Documents/cursed-apple-brand/`).

Ajouté ensuite (2026-12-10) :
- **Mettre à jour** un mod (page du mod, anciens fichiers gardés jusqu'à ce que les nouveaux soient en place).
- **Ajouter depuis le disque** (`src/local.rs`) : chemin collé ou « Parcourir » (kdialog / zenity / PowerShell). Pas de glisser-déposer : winit ne le fait pas sous Wayland.
- **Configs FPS communautaires** (OptimizationLock, GameBanana 656341, GPL-3.0, téléchargées au clic) : seules les convars qui diffèrent du jeu, jamais `sv_cheats` ; détail de chaque cran affichable.
- **Écouter** un son avant de l'installer (lecteur du système : ffplay, mpv, pw-play…).
- **RAM** : `mallopt` rend la mémoire libérée → ~37 Mo au repos (48 avant).

Reste : notifications écrites en Rust encore en anglais ; Windows jamais essayé (dont dialogue de fichier et lecture audio) ; crans et configs FPS à juger en jeu.

## Marque (2026-12-10)

Sources : `~/Documents/cursed-apple-brand` sur le PC maison (guide, `APPLIQUER.md`). Appliqué : fond « ville suspendue » (`ui/brand/city.jpg`, remplace l'art du jeu), symbole + wordmark en barre latérale et au premier lancement, icône de fenêtre, `packaging/` (fichier `.desktop` + SVG pour l'icône sous Linux/Wayland). La maquette `tiles/app.png` n'est **pas** à reprendre.

Pas appliqué (proposé par la marque, à décider) : polices Purple Purse / Faustina, coins droits, couleurs Spectre / Braise. Icône `.exe` Windows (`.ico`) à faire.

## Retours du 2026-12-10 (après-midi), traités

- Défilement bloqué en plein écran dans la Boutique : le chargement de la suite ne partait pas si la page apparaissait déjà trop courte (`changed` ne se déclenche pas) → `Timer`.
- Logo et fond pixelisés : le rendu logiciel redimensionne sans lissage → fond et logo recalculés à la taille exacte (`assets::backdrop(w, h)`, `assets::logo`), fond assombri. Plein écran : 48 → 62 images/s.
- **Mes mods** : grandes cartes illustrées (image GameBanana gardée dans `InstalledMod.image`), filtres par type.
- **FPS** : nos niveaux et les cinq configs sur une même ligne ; panneau qui explique ce qui change par famille et signale ce qui touche à la visibilité (`cfg::explain`).
- **Accueil** : « ton équipement » et « nouveau sur GameBanana » (mods avec avertissement de contenu exclus).
- **Écouter** était muet (extrait enregistré en `.img`) → extension gardée.
- RAM : ~41-43 Mo en fenêtre, **~56-61 Mo en plein écran 1080p** (au-dessus de l'objectif).

Plus tard (demandé) : résumé des dernières parties du compte Steam. Piste à vérifier : identifiant lu dans les fichiers locaux de Steam + API publique `deadlock-api`, sans connexion.

## Compiler

```
git clone https://github.com/melioooooo/cursed-apple-mod && cd cursed-apple-mod && git switch v1
cargo run --release
```

Prérequis Linux : Rust + fontconfig en paquet dev (`sudo dnf install fontconfig-devel` sur Fedora, `fontconfig` sur CachyOS/Arch).
Si `pkg-config` vient de Homebrew, `.cargo/config.toml` ajoute déjà les chemins système de Fedora.

## Reprendre

Étapes 1 à 16 faites, étape 17 faite sauf le tag de release. Le tag `v0.1.0` n'est **pas** créé : il déclenche la publication des binaires, donc on attend ton accord. Les assets CI restent à tester sur Fedora/CachyOS et Windows.

**Fenêtre blanche (vue le 2026-12-09 sur le PC de travail)** : pas reproduite le 2026-12-10 sur le PC maison (20 lancements en français : Bibliothèque, Boutique, premier lancement, Wayland et X11, 16 skins). Cause inconnue, rien corrigé. Hypothèse non vérifiée : session verrouillée.

**Corrigés au PC maison (2026-12-10)** :
- Portraits : les cartes sont des textures BGRA non compressées `panorama/images/heroes/<code>_card_psd.vtex_c`, avec des noms de code (`bull` = Abrams) ; table dans `src/assets.rs` (`card_name`), les 44 héros testés sur le vrai jeu (`assets::tests::real`).
- RAM : 37 Mo avec 16 héros (77 avant) : seules les entrées des cartes sont gardées, miniatures 60×84.
- Titres de section alignés à gauche, fenêtre de premier lancement centrée.

**Un nom par héros (2026-12-10)** : `classify::canonical_hero` ramène noms de code, dossiers de modèles (`hornet_v3`, `geist`, `heroes_wip/`) et noms GameBanana à un seul nom, à l'ajout et au chargement d'une bibliothèque existante. Deux skins d'un même héros déjà actifs le restent jusqu'au prochain clic. Dossiers non reconnus (`gen_man`, `butcher`, `wraith_magician`…) : on retombe sur la catégorie GameBanana.

**Pack de compatibilité de DMM (2026-12-10)** : DMM monte `citadel/dmm_localization_default` **avant** `addons`, avec des copies réparées (réparation « taggedSounds ») des modèles principaux de certains mods. Après la reprise, ces copies masquaient les nouveaux skins (vu en jeu avec Vyper). L'appli commente maintenant cette ligne quand la reprise est faite (fichiers laissés sur place). Reste à voir : les skins qui avaient besoin de cette réparation (Rem, Mina) peuvent perdre des sons ; une réparation équivalente serait à faire.

**Bug ouvert** : « Minecraft Skeleton Talon » repris de DMM n'a pas de héros (la majorité de ses fichiers sont des particules).

Vérifications restantes à la maison, dans le vrai jeu : polices/portraits réels, crans FPS en jeu, comparaison du `gameinfo.gi` réel, passage de l'interface en français sur une session déverrouillée, et test des binaires de release. Méthode : un agent développeur par étape + un relecteur, push sur `v1` après chaque étape validée.

**v0.1.1 (2026-12-10) : plantage au lancement sur un `gameinfo.gi` d'origine.** Le bloc `SearchPaths` de Valve n'a ni `Mod` ni `Write` : la v0.1.0 n'ajoutait que `Game citadel/addons`, le moteur prenait ce dossier pour son dossier principal. La v0.1.1 écrit le même bloc que DMM et répare le fichier à l'ouverture. Pas encore confirmé en jeu (ni chez le pote touché après la mise à jour de Noël).

**v0.1.2 (2026-12-14) : « Jouer sans mods ».** Retire nos `pakNN` du dossier `addons` (mods gardés actifs dans la bibliothèque) puis lance le jeu. « Jouer avec mes mods » et l'ouverture de l'appli les remettent. Sert après une mise à jour qui casse un mod. « Trouver un skin » retiré de l'accueil (doublon de Boutique).
