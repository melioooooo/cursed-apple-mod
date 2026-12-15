# Reprise du travail (état au 2026-12-15)

À lire en premier dans une conversation neuve, avec la spec et les deux plans
cités plus bas.

## Où on en est

- Branche **`feat/ui-revamp`**, partie de `feat/one-click` (PR #3, encore ouverte,
  pas fusionnée dans `master`). Tout `feat/one-click` est donc dedans.
- **DA « La planque » : faite** (plan `docs/superpowers/plans/2026-12-15-da-planque.md`,
  D1 à D6 commités) : jetons et formes inclinées, barre latérale repliable avec
  Jouer, accueil, Mes mods en choix du héros, fiche de mod sur fond flouté,
  boutique « Le comptoir ».
- **Plan de refonte** (`docs/superpowers/plans/2026-12-15-ui-ux-revamp.md`) :
  **Tâches 1 à 6 faites et commitées** sur `feat/ui-revamp` :
  - 1 : règle de mise à jour (`store::update_need`) ;
  - 2 : profils dans `Library` (`Profile`, migration « Principal », `save`) ;
  - 3 : corbeille 7 jours (`data/trash/<id>/entry.json`, `trash`, `restore`,
    `purge_trash` au démarrage) ;
  - 4 : mise à jour en un clic (file `VecDeque`, `update_one`, `update_all`,
    lignes de téléchargement, `updates-auto` / `updates-choose`) ;
  - 5 : Jouer + menu des profils dans la barre latérale (créer, renommer,
    supprimer avec confirmation, basculer) et wordmark entier ;
  - 6 : Mes mods (recherche `matches`, « Ajouter depuis mon PC » via
    `pick_file`, corbeille avec panneau « Restaurer », message « supprimé »
    avec action « Annuler », notices codées `notice-code`/`notice-arg` +
    traductions `profile-on`, `removed`, `restored`, `updated`, `shared`,
    `imported`).
  Vérifs réelles Tâche 6 dans `/tmp/opencode/task6-test` : recherche, retrait,
  « Annuler », panneau Corbeille, restauration, conflit « déjà installé »
  (entrée gardée), annulation de la fenêtre fichier sans message.
  - **Reste Tâches 7 à 11** (1 à 2 h) : partage en deux boutons + import vers
    un nouveau profil, boutique/FPS/Réglages sans jargon, raccourcis clavier,
    « Quoi de neuf », animations + mesure RAM + `README.md` et
    `docs/STATUS.md`. Leurs écrans suivent la DA (spec, section « Direction
    artistique »).
- **Release v0.2.0 : préparée, pas publiée.** Le commit `chore: v0.2.0` est sur
  la branche ; il manque : fusionner PR #3 puis `feat/ui-revamp` dans `master`,
  taguer `v0.2.0`, pousser le tag (la CI construit Linux + Windows et publie la
  release sur le tag).

## À vérifier avant la release

Pas d'install de Deadlock sur la machine de dev : jamais vu en vrai les
portraits de héros (grille de Mes mods, carte du héros, choix du héros en
boutique), les polices du jeu, ni le flou derrière la fiche. À tester sur une
machine avec le jeu.

## Reprise Tâches 7 à 11

Suivre le plan `2026-12-15-ui-ux-revamp.md` tâche par tâche (un commit par
tâche, `cargo test` + `cargo clippy --all-targets` propres, traductions `.po`).
Repères utiles :
- `CURSED_INPUT` : coordonnées **logiques** (1200×800 pour `CURSED_SIZE=1200x800`)
  alors que la capture sort en 1440×960 (échelle 1,2) ; repérer les positions
  dans la vraie image (pixels ÷ 1,2), pas à l'œil sur l'aperçu.
- `CURSED_INPUT` accepte un vrai newline dans `t:...` pour valider un
  `TextInput` (`$'...;5:t:\nX'`).
- Tâche 7 : `local::pick_file` devient `pick_file_with(&["vpk","zip","7z","rar"])`
  et ajouter `save_file` ; `import_share` doit créer un profil
  `unique_name(import_profile_name(path))` via `create_profile_with` ; barre de
  progression + annulation (`AtomicBool`).
- Tâche 10 : `Settings.last_seen`, `should_show`, `notes`.
- Tâche 11 : animations, RAM RSS ≤ ~50 Mo, `README.md`, `docs/STATUS.md`, puis
  mettre à jour ce handoff.

## Règles du projet

- Rust 2024 + Slint 1.19, **rendu logiciel** (RAM ≤ ~50 Mo au repos) : pas de
  rotation (formes inclinées = `Path`, composant `Tilt`), images préparées en
  Rust à la taille exacte (le rendu les agrandit sans lissage).
- Slint écrit les nombres avec la virgule de la langue : ne jamais construire
  un `commands` de `Path` en concaténant des nombres, utiliser `MoveTo`/`LineTo`.
- Le `max-width` d'un layout est le plus petit de ses lignes : une ligne de
  boutons à largeur fixe doit finir par `Rectangle { horizontal-stretch: 1; }`.
- Chaque texte `@tr` a sa traduction ajoutée à la main dans
  `i18n/fr/LC_MESSAGES/cursed-apple-mod.po` (contexte vide).
- Boutons : marge ≥ 10 px vertical, ≥ 18 px horizontal, ≥ 8 px entre voisins ;
  animations 120–360 ms, `ease-out`, jamais en boucle au repos.
- `cargo test` et `cargo clippy --all-targets` propres à chaque commit. Le repo
  n'est pas propre sous `cargo fmt` : ne formater que ses propres lignes.
- Pas de nouvelle dépendance.

## Vérifier l'interface sans le jeu

L'appli sait se capturer seule (variables d'environnement lues dans `main.rs`) :
`CURSED_PAGE` (0 accueil … 5 réglages), `CURSED_SNAPSHOT=<png>`,
`CURSED_WAIT=<s>`, `CURSED_INPUT="1.5:c:x,y;3:s:x,y,-900"` (clic / défilement
en coordonnées logiques = pixels de la capture ÷ échelle), `CURSED_GAME_DIR`,
`CURSED_BIG`. Avec un faux dossier de jeu et des XDG séparés pour ne rien
toucher de réel :

```sh
O=/tmp/fake   # contient Deadlock/game/citadel/{gameinfo.gi,addons/}
env XDG_DATA_HOME=$O/share XDG_CACHE_HOME=$O/cache XDG_CONFIG_HOME=$O/config \
  CURSED_GAME_DIR=$O/Deadlock CURSED_PAGE=1 CURSED_SNAPSHOT=/tmp/shot.png \
  LANG=fr_FR.UTF-8 LANGUAGE=fr cargo run
```

## Liens

- Maquette validée (Design artifact) :
  https://claude.ai/artifact/14WCRt7zBdefQywjDP2jnu
